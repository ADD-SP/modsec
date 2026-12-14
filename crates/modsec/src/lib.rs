//! A synchronous, safe-Rust ModSecurity rule engine prototype.
//!
//! The first slice supports `SecRuleEngine On` and one-line `SecRule`
//! directives using `REQUEST_METHOD`, `@streq`, `id`, `phase:1`, `deny`, and
//! `status`. Unsupported syntax is rejected rather than ignored.
//!
//! # Borrowed HTTP input
//!
//! ```
//! use modsec::{Engine, Header, Request};
//! let rules = Engine.load("SecRuleEngine On").unwrap();
//! let request_headers = [Header { name: b"Host", value: b"example.test" }];
//! let response_headers = [Header { name: b"Content-Type", value: b"application/octet-stream" }];
//! let body = [0xff, 0x00];
//! let request = Request::with_uri(b"POST", b"/upload")
//!     .with_headers(&request_headers)
//!     .with_request_body(&body)
//!     .with_response_headers(&response_headers)
//!     .with_response_body(&body);
//! let transaction = rules.transaction(request);
//! assert_eq!(transaction.request_body(), Some(body.as_slice()));
//! assert_eq!(transaction.response_headers().unwrap()[0].value, b"application/octet-stream");
//! ```

use std::{error::Error, fmt};

mod sources;
pub use sources::SourceError;
mod fields;
pub use fields::{
    Argument, ArgumentBytes, ArgumentView, FormError, FormLimits, Header, OwnedArgument, Request,
    parse_form,
};
pub mod action_list;
mod compile;
mod evaluate;
pub mod lexer;
pub mod operators;
pub mod source_map;
pub mod state;
pub mod statement;
pub mod target_list;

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
    phase: u8,
    disruptive: bool,
    log: bool,
    message: Option<String>,
    logdata: Option<String>,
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
            messages: Vec::new(),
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
        let mut statements = Vec::new();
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
                let value = line_tokens.get(1).map_or("", |t| t.text).to_owned();
                statements.push(compile::Statement::Engine { value, line });
                continue;
            }
            let (variable, operator, actions) = sec_lang::rule_line(&borrowed)
                .map_err(|_| LoadError::new(line, "invalid or unsupported directive syntax"))?;
            let operator = operator
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| LoadError::new(line, "invalid operator"))?;
            let actions = actions
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| LoadError::new(line, "invalid actions"))?;
            statements.push(compile::Statement::Rule {
                variable: variable.to_owned(),
                operator: operator.to_owned(),
                actions: actions.to_owned(),
                line,
            });
        }
        let (enabled, rules) = compile::compile(statements)?;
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

/// Per-request state; immutable rules are shared, request data remains borrowed.
///
/// Use [`RuleSet::transaction`] to construct one; each transaction processes
/// request headers independently and at most once.
pub struct Transaction<'s, 'r> {
    ruleset: &'s RuleSet,
    request: Request<'r>,
    processed: bool,
    messages: Vec<RuleMessage>,
}
/// A rule-associated message recorded by one transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleMessage {
    /// Identifier of the rule that emitted this record.
    pub rule_id: u32,
    /// Optional `msg` action argument.
    pub message: Option<String>,
    /// Optional `logdata` action argument.
    pub logdata: Option<String>,
}
impl<'s, 'r> Transaction<'s, 'r> {
    /// Return the ordered rule-message records produced by this transaction.
    pub fn messages(&self) -> &[RuleMessage] {
        &self.messages
    }

    /// Return the URI bytes borrowed from the request.
    pub fn request_uri(&self) -> &'r [u8] {
        self.request.uri()
    }

    /// Borrow the request method bytes.
    pub fn method(&self) -> &'r [u8] {
        self.request.method()
    }

    /// Borrow the original request-target bytes.
    pub fn uri(&self) -> &'r [u8] {
        self.request.uri()
    }

    /// Borrow request headers in caller order, preserving duplicates.
    pub fn request_headers(&self) -> &'r [Header<'r>] {
        self.request.headers()
    }

    /// Borrow the transaction's request body, if attached.
    pub fn request_body(&self) -> Option<&'r [u8]> {
        self.request.request_body()
    }

    /// Borrow the transaction's response headers, if attached.
    pub fn response_headers(&self) -> Option<&'r [Header<'r>]> {
        self.request.response_headers()
    }

    /// Borrow the transaction's response body, if attached.
    pub fn response_body(&self) -> Option<&'r [u8]> {
        self.request.response_body()
    }

    /// Borrow the request protocol/version bytes, if supplied.
    pub fn protocol(&self) -> Option<&'r [u8]> {
        self.request.protocol()
    }

    /// Response status supplied by the host, if available.
    pub fn response_status(&self) -> Option<u16> {
        self.request.response_status()
    }

    /// Borrow the response protocol/version bytes, if supplied.
    pub fn response_protocol(&self) -> Option<&'r [u8]> {
        self.request.response_protocol()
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
        let (outcome, messages) = evaluate::request_headers(
            self.ruleset.enabled,
            &self.ruleset.rules,
            self.request.method(),
        );
        self.messages.extend(messages);
        outcome
    }
}
