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

mod fields;
pub use fields::{
    Argument, ArgumentBytes, ArgumentView, FormError, FormLimits, Header, OwnedArgument, Request,
    parse_form,
};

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
impl<'s, 'r> Transaction<'s, 'r> {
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
        self.ruleset
            .rules
            .iter()
            .find(|rule| self.request.method() == rule.method.as_bytes())
            .map_or(Outcome::Continue, |rule| Outcome::Deny {
                status: rule.status,
                rule_id: rule.id,
            })
    }
}
