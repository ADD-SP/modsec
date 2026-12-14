//! A synchronous, safe-Rust ModSecurity rule engine prototype.
//!
//! The first slice supports `SecRuleEngine On` and one-line `SecRule`
//! directives using `REQUEST_METHOD`, `@streq`, `id`, `phase:1`, `deny`, and
//! `status`. Unsupported syntax is rejected rather than ignored.

use std::{error::Error, fmt};

mod sources;
pub use sources::SourceError;
pub mod lexer;

peg::parser! {
    grammar sec_lang<'tok, 'src>() for [&'tok lexer::Lexeme<'src>] {
        rule is(t: lexer::Token) = [l if l.token == t]
        rule word() -> &'src str = [l if l.token == lexer::Token::Word] { l.text }
        rule number() -> &'src str = [l if l.token == lexer::Token::Number] { l.text }
        rule quoted() -> &'src str = [l if l.token == lexer::Token::Quoted] { l.text }
        rule eol() = is(lexer::Token::Newline)*
        pub rule engine() = is(lexer::Token::SecRuleEngine) is(lexer::Token::Word) eol()
        pub rule include_line() -> &'src str = is(lexer::Token::Include) p:word() eol() { p }
        pub rule rule_line() -> (&'src str, &'src str, &'src str) =
            is(lexer::Token::SecRule) v:word() op:quoted() actions:quoted() eol() { (v, op, actions) }
    }
}

/// Errors returned while loading the currently supported SecLang subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    line: usize,
    message: String,
}
impl LoadError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
    /// One-based source line associated with the error.
    pub fn line(&self) -> usize {
        self.line
    }
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}
impl Error for LoadError {}

/// Request method and URI bytes borrowed for the transaction's lifetime.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    method: &'a [u8],
    uri: &'a [u8],
}
impl<'a> Request<'a> {
    /// Construct a request from its UTF-8 method; URI defaults to empty.
    pub fn new(method: &'a str) -> Self {
        Self::with_uri(method.as_bytes(), b"")
    }

    /// Construct a request borrowing method and URI as bytes.
    pub fn with_uri(method: &'a [u8], uri: &'a [u8]) -> Self {
        Self { method, uri }
    }

    /// Return the borrowed request URI bytes.
    pub fn uri(&self) -> &'a [u8] {
        self.uri
    }
}

/// A decision made at request-header phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// No supported rule denied this request at the request-header phase.
    Continue,
    /// A matching `deny` rule stopped processing with this status and rule ID.
    Deny { status: u16, rule_id: u32 },
}

#[derive(Debug, Clone)]
struct Rule {
    method: String,
    id: u32,
    status: u16,
}
/// Immutable, shareable compiled ruleset.
#[derive(Debug, Clone)]
pub struct RuleSet {
    enabled: bool,
    rules: Vec<Rule>,
}
impl RuleSet {
    /// Create an independent transaction borrowing the request.
    ///
    /// ```
    /// use modsec::{Engine, Outcome, Request};
    /// let rules = Engine.load("SecRuleEngine On\n")?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// assert_eq!(tx.process_request_headers(), Outcome::Continue);
    /// # Ok::<(), modsec::LoadError>(())
    /// ```
    pub fn transaction<'r>(&self, request: Request<'r>) -> Transaction<'_, 'r> {
        Transaction {
            ruleset: self,
            request,
            processed: false,
        }
    }
}

/// Stateless loader for supported SecLang rules.
///
/// ```
/// use modsec::Engine;
/// let rules = Engine.load("SecRuleEngine On\n")?;
/// # let _ = rules;
/// # Ok::<(), modsec::LoadError>(())
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct Engine;
impl Engine {
    /// Load supported directives; any unknown directive or option is an error.
    pub fn load(&self, source: &str) -> Result<RuleSet, LoadError> {
        let tokens = lexer::lex(source).map_err(|e| {
            LoadError::new(
                source[..e.span.start]
                    .bytes()
                    .filter(|b| *b == b'\n')
                    .count()
                    + 1,
                "invalid token",
            )
        })?;
        let mut enabled = false;
        let mut rules = Vec::new();
        let mut start = 0;
        for end in 0..=tokens.len() {
            if end != tokens.len() && tokens[end].token != lexer::Token::Newline {
                continue;
            }
            let line_tokens = &tokens[start..end];
            let line = line_tokens.first().map_or(1, |t| {
                source[..t.span.start]
                    .bytes()
                    .filter(|b| *b == b'\n')
                    .count()
                    + 1
            });
            start = end + 1;
            if line_tokens.is_empty() {
                continue;
            }
            let borrowed: Vec<_> = line_tokens.iter().collect();
            if sec_lang::engine(&borrowed).is_ok() {
                if line_tokens.get(1).map(|t| t.text) != Some("On") {
                    return Err(LoadError::new(line, "only `SecRuleEngine On` is supported"));
                }
                enabled = true;
                continue;
            }
            let (variable, operator, actions) = sec_lang::rule_line(&borrowed)
                .map_err(|_| LoadError::new(line, "invalid or unsupported directive syntax"))?;
            if variable != "REQUEST_METHOD" {
                return Err(LoadError::new(line, "unsupported variable"));
            }
            let operator = operator
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| LoadError::new(line, "invalid operator"))?;
            let method = operator
                .strip_prefix("@streq ")
                .ok_or_else(|| LoadError::new(line, "unsupported operator"))?;
            let actions = actions
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| LoadError::new(line, "invalid actions"))?;
            rules.push(parse_actions(method, actions, line)?);
        }
        if !enabled {
            return Err(LoadError::new(1, "missing `SecRuleEngine On`"));
        }
        Ok(RuleSet { enabled, rules })
    }

    /// Load a local rule file, expanding `Include` directives in place.
    /// Include paths are resolved relative to the file containing the directive.
    pub fn load_file(&self, path: impl AsRef<std::path::Path>) -> Result<RuleSet, SourceError> {
        let lines = sources::load(path.as_ref())?;
        let source = lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        self.load(&source).map_err(|error| {
            let source_line = lines.get(error.line.saturating_sub(1));
            match source_line {
                Some(line) => SourceError::RuleAt {
                    path: line.path.clone(),
                    source: LoadError::new(line.line, error.message),
                },
                None => SourceError::Rule(error),
            }
        })
    }
}
fn parse_actions(method: &str, actions: &str, line: usize) -> Result<Rule, LoadError> {
    let mut id = None;
    let mut deny = false;
    let mut status = None;
    let mut phase = None;
    for action in actions.split(',').map(str::trim) {
        if let Some(value) = action.strip_prefix("id:") {
            id = Some(
                value
                    .parse()
                    .map_err(|_| LoadError::new(line, "invalid id"))?,
            );
        } else if let Some(value) = action.strip_prefix("status:") {
            status = Some(
                value
                    .parse()
                    .map_err(|_| LoadError::new(line, "invalid status"))?,
            );
        } else if let Some(value) = action.strip_prefix("phase:") {
            phase = Some(
                value
                    .parse::<u8>()
                    .map_err(|_| LoadError::new(line, "invalid phase"))?,
            );
        } else if action == "deny" {
            deny = true;
        } else {
            return Err(LoadError::new(
                line,
                format!("unsupported action `{action}`"),
            ));
        }
    }
    if phase != Some(1) || !deny {
        return Err(LoadError::new(line, "rule requires phase:1 and deny"));
    }
    Ok(Rule {
        method: method.to_owned(),
        id: id.ok_or_else(|| LoadError::new(line, "missing id"))?,
        status: status.unwrap_or(403),
    })
}

/// Per-request state; immutable rules are shared, request data remains borrowed.
///
/// Use [`RuleSet::transaction`] to construct one; each transaction processes
/// request headers independently and at most once.
pub struct Transaction<'s, 'r> {
    ruleset: &'s RuleSet,
    request: Request<'r>,
    processed: bool,
}
impl Transaction<'_, '_> {
    /// Return the URI bytes borrowed from the request.
    pub fn request_uri(&self) -> &[u8] {
        self.request.uri
    }

    /// Evaluate request-header rules once and return the observable decision.
    pub fn process_request_headers(&mut self) -> Outcome {
        if self.processed {
            return Outcome::Continue;
        }
        self.processed = true;
        if !self.ruleset.enabled {
            return Outcome::Continue;
        }
        self.ruleset
            .rules
            .iter()
            .find(|rule| self.request.method == rule.method.as_bytes())
            .map_or(Outcome::Continue, |rule| Outcome::Deny {
                status: rule.status,
                rule_id: rule.id,
            })
    }
}
