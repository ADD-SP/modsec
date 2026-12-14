//! A synchronous, safe-Rust ModSecurity rule engine prototype.
//!
//! The first slice supports `SecRuleEngine On` and one-line `SecRule`
//! directives using `REQUEST_METHOD`, `@streq`, `id`, `phase:1`, `deny`, and
//! `status`. Unsupported syntax is rejected rather than ignored.

use std::{error::Error, fmt};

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

/// A request's method, borrowed for its transaction's lifetime.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    method: &'a [u8],
    uri: &'a [u8],
    headers: &'a [Header<'a>],
    arguments: &'a [Argument<'a>],
}
impl<'a> Request<'a> {
    /// Construct a request from borrowed method and URI bytes.
    pub fn with_uri(method: &'a [u8], uri: &'a [u8]) -> Self {
        Self {
            method,
            uri,
            headers: &[],
            arguments: &[],
        }
    }

    /// Construct a request from a UTF-8 method with an empty URI.
    pub fn new(method: &'a str) -> Self {
        Self::with_uri(method.as_bytes(), b"")
    }

    /// Attach ordered borrowed headers. Repeated names and values are preserved.
    pub fn with_headers(mut self, headers: &'a [Header<'a>]) -> Self {
        self.headers = headers;
        self
    }

    /// Attach ordered parsed arguments, preserving duplicates and raw bytes.
    pub fn with_arguments(mut self, arguments: &'a [Argument<'a>]) -> Self {
        self.arguments = arguments;
        self
    }

    /// The request method supplied at construction.
    pub fn method(&self) -> &'a [u8] {
        self.method
    }

    /// The original request-target bytes, if supplied.
    pub fn uri(&self) -> &'a [u8] {
        self.uri
    }

    /// Headers in caller-provided order, including duplicates.
    pub fn headers(&self) -> &'a [Header<'a>] {
        self.headers
    }

    /// Parsed arguments in caller-provided order, including duplicates.
    pub fn arguments(&self) -> &'a [Argument<'a>] {
        self.arguments
    }

    /// URI path bytes before the first `?`, or the full URI if absent.
    pub fn uri_path(&self) -> Option<&'a [u8]> {
        Some(
            self.uri
                .split(|byte| *byte == b'?')
                .next()
                .unwrap_or(self.uri),
        )
    }

    /// URI query bytes after the first `?`, without the delimiter.
    pub fn uri_query(&self) -> Option<&'a [u8]> {
        self.uri
            .iter()
            .position(|byte| *byte == b'?')
            .map(|i| &self.uri[i + 1..])
    }
}

/// One borrowed request header. Names and values are byte-preserving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
}

/// One borrowed parsed request argument (query or body source supplied by caller).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Argument<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
}

/// A decision made at request-header phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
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
    pub fn transaction<'r>(&self, request: Request<'r>) -> Transaction<'_, 'r> {
        Transaction {
            ruleset: self,
            request,
            processed: false,
        }
    }
}

/// Stateless loader for supported SecLang rules.
#[derive(Debug, Default, Clone, Copy)]
pub struct Engine;
impl Engine {
    /// Load supported directives; any unknown directive or option is an error.
    pub fn load(&self, source: &str) -> Result<RuleSet, LoadError> {
        let mut enabled = false;
        let mut rules = Vec::new();
        for (index, raw) in source.lines().enumerate() {
            let line = index + 1;
            let text = raw.trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            if text == "SecRuleEngine On" {
                enabled = true;
                continue;
            }
            if text.starts_with("SecRuleEngine ") {
                return Err(LoadError::new(line, "only `SecRuleEngine On` is supported"));
            }
            if !text.starts_with("SecRule ") {
                return Err(LoadError::new(line, "unsupported directive"));
            }
            let rule = parse_rule(text, line)?;
            rules.push(rule);
        }
        if !enabled {
            return Err(LoadError::new(1, "missing `SecRuleEngine On`"));
        }
        Ok(RuleSet { enabled, rules })
    }
}
fn parse_rule(text: &str, line: usize) -> Result<Rule, LoadError> {
    let rest = text
        .strip_prefix("SecRule ")
        .ok_or_else(|| LoadError::new(line, "invalid rule"))?;
    let (variable, rest) = rest
        .split_once(' ')
        .ok_or_else(|| LoadError::new(line, "expected variable"))?;
    if variable != "REQUEST_METHOD" {
        return Err(LoadError::new(line, "unsupported variable"));
    }
    let rest = rest.trim_start();
    if !rest.starts_with('"') {
        return Err(LoadError::new(line, "expected quoted operator"));
    }
    let end = rest[1..]
        .find('"')
        .map(|n| n + 1)
        .ok_or_else(|| LoadError::new(line, "unterminated operator"))?;
    let operator = &rest[1..end];
    let method = operator
        .strip_prefix("@streq ")
        .ok_or_else(|| LoadError::new(line, "unsupported operator"))?;
    let actions = rest[end + 1..].trim();
    let actions = actions
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(|| LoadError::new(line, "expected quoted actions"))?;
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
pub struct Transaction<'s, 'r> {
    ruleset: &'s RuleSet,
    request: Request<'r>,
    processed: bool,
}
impl Transaction<'_, '_> {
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
