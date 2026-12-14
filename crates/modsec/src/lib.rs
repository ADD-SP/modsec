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

mod variables;
pub use variables::{RequestVariables, Value as VariableValue};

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
    request_body: Option<&'a [u8]>,
    response_headers: Option<&'a [Header<'a>]>,
    response_body: Option<&'a [u8]>,
}
impl<'a> Request<'a> {
    /// Construct a request from borrowed method and URI bytes.
    pub fn with_uri(method: &'a [u8], uri: &'a [u8]) -> Self {
        Self {
            method,
            uri,
            headers: &[],
            arguments: &[],
            request_body: None,
            response_headers: None,
            response_body: None,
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

    /// Attach request-body bytes by borrow. `Some(&[])` denotes a present empty body.
    pub fn with_request_body(mut self, body: &'a [u8]) -> Self {
        self.request_body = Some(body);
        self
    }

    /// Attach response headers in caller order, preserving duplicate fields.
    pub fn with_response_headers(mut self, headers: &'a [Header<'a>]) -> Self {
        self.response_headers = Some(headers);
        self
    }

    /// Attach response-body bytes by borrow. No text decoding or copy is performed.
    pub fn with_response_body(mut self, body: &'a [u8]) -> Self {
        self.response_body = Some(body);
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

    /// Request body bytes, or `None` when not supplied.
    pub fn request_body(&self) -> Option<&'a [u8]> {
        self.request_body
    }

    /// Response headers, or `None` when not supplied; order and duplicates are intact.
    pub fn response_headers(&self) -> Option<&'a [Header<'a>]> {
        self.response_headers
    }

    /// Response body bytes, or `None` when not supplied.
    pub fn response_body(&self) -> Option<&'a [u8]> {
        self.response_body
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

/// Selects which sources contribute to a request argument view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentView<'a> {
    /// Arguments parsed from the URI query string.
    Query(&'a [Argument<'a>]),
    /// Arguments parsed from an URL-encoded request body.
    Form(&'a [Argument<'a>]),
    /// Query arguments followed by form arguments.
    Combined {
        query: &'a [Argument<'a>],
        form: &'a [Argument<'a>],
    },
}

/// Parsing limits for an `application/x-www-form-urlencoded` byte sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormLimits {
    /// Maximum input bytes accepted.
    pub max_bytes: usize,
    /// Maximum number of fields accepted.
    pub max_fields: usize,
}

/// Errors from parsing a URL-encoded form body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormError {
    BodyTooLarge,
    TooManyFields,
}
impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BodyTooLarge => f.write_str("form body exceeds byte limit"),
            Self::TooManyFields => f.write_str("form body exceeds field limit"),
        }
    }
}
impl Error for FormError {}

/// Parse form fields without UTF-8 conversion. Unchanged components borrow the input;
/// components requiring percent or plus decoding are stored in the returned owned buffers.
pub fn parse_form(body: &[u8], limits: FormLimits) -> Result<Vec<OwnedArgument<'_>>, FormError> {
    if body.len() > limits.max_bytes {
        return Err(FormError::BodyTooLarge);
    }
    let mut fields = Vec::new();
    if body.is_empty() {
        return Ok(fields);
    }
    for field in body.split(|b| *b == b'&') {
        if fields.len() == limits.max_fields {
            return Err(FormError::TooManyFields);
        }
        let (name, value) = match field.iter().position(|b| *b == b'=') {
            Some(i) => (&field[..i], &field[i + 1..]),
            None => (field, &field[0..0]),
        };
        fields.push(OwnedArgument {
            name: decode_component(name),
            value: decode_component(value),
        });
    }
    Ok(fields)
}

/// An argument component that borrows unchanged bytes and owns decoded bytes when needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgumentBytes<'a> {
    Borrowed(&'a [u8]),
    Decoded(Vec<u8>),
}
impl ArgumentBytes<'_> {
    /// Bytes represented by this component.
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Borrowed(b) => b,
            Self::Decoded(b) => b,
        }
    }
}
/// One form argument with byte-preserving name and value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedArgument<'a> {
    /// Argument name.
    pub name: ArgumentBytes<'a>,
    /// Argument value (empty when `=` is absent).
    pub value: ArgumentBytes<'a>,
}

fn decode_component(input: &[u8]) -> ArgumentBytes<'_> {
    if !input.iter().any(|b| *b == b'%' || *b == b'+') {
        return ArgumentBytes::Borrowed(input);
    }
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < input.len() => match (hex(input[i + 1]), hex(input[i + 2])) {
                (Some(a), Some(b)) => {
                    out.push(a * 16 + b);
                    i += 3;
                }
                _ => {
                    out.push(b'%');
                    i += 1;
                }
            },
            b'%' => {
                out.push(b'%');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    ArgumentBytes::Decoded(out)
}
fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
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
    /// Borrow the transaction's request body, if attached.
    pub fn request_body(&self) -> Option<&[u8]> {
        self.request.request_body()
    }

    /// Borrow the transaction's response headers, if attached.
    pub fn response_headers(&self) -> Option<&[Header<'_>]> {
        self.request.response_headers()
    }

    /// Borrow the transaction's response body, if attached.
    pub fn response_body(&self) -> Option<&[u8]> {
        self.request.response_body()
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
