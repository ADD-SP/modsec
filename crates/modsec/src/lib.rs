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

use operators::{NumericOperator, StringOperator};
use std::{error::Error, fmt};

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
        pub rule response_body_access() = is(lexer::Token::SecResponseBodyAccess) is(lexer::Token::Word) eol()
        pub rule response_body_mime_types_clear() = is(lexer::Token::SecResponseBodyMimeTypesClear) eol()
        rule mime_words() = [l if l.token == lexer::Token::Word || l.token == lexer::Token::Other] +
        pub rule response_body_mime_type() = is(lexer::Token::SecResponseBodyMimeType) (is(lexer::Token::Quoted) / mime_words()) eol()
        pub rule action_line() -> &'src str = is(lexer::Token::SecAction) a:quoted() eol() { a }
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

/// Condition stored in the immutable executable rule representation.
#[derive(Debug, Clone)]
enum RuleCondition {
    Always,
    Marker {
        name: String,
    },
    /// Apply a supported byte or numeric operator to the request method.
    MethodOperator {
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    /// Compare the scalar TX collection cardinality using a numeric operator.
    TxCount {
        name: String,
        operator: NumericOperator,
        parameter: String,
    },
    /// Apply a byte or numeric operator to a present TX variable value.
    TxValue {
        name: String,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    /// Compare the host-provided response status.
    ResponseStatus {
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    ResponseBody {
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
}
#[derive(Debug, Clone, Copy)]
enum MethodOperator {
    String(StringOperator),
    Numeric(NumericOperator),
}

/// Ordered executable action attached to a compiled rule.
#[derive(Debug, Clone)]
enum RuleAction {
    /// Continue to the next action and rule.
    Pass,
    /// Stop request processing with the configured status.
    Deny {
        status: u16,
    },
    /// Apply a compiled TX setvar expression after a rule matches.
    SetVar {
        expression: Vec<u8>,
    },
    /// Select the request-body processor for this transaction.
    RequestBodyProcessor {
        name: &'static str,
    },
    Skip {
        count: usize,
    },
    SkipAfter {
        marker: String,
    },
}

/// One immutable executable rule, retaining metadata and ordered semantics.
#[derive(Debug, Clone)]
struct Rule {
    condition: RuleCondition,
    actions: Vec<RuleAction>,
    id: u32,
    phase: u8,
    log: bool,
    message: Option<String>,
    logdata: Option<String>,
}
/// Immutable, shareable compiled ruleset.
#[derive(Debug, Clone)]
pub struct RuleSet {
    enabled: bool,
    response_body_access: bool,
    response_body_mime_types: Vec<String>,
    rules: Vec<Rule>,
}
impl RuleSet {
    /// Create an independent transaction borrowing the request.
    ///
    /// ```
    /// use modsec::{Engine, Outcome, Request};
    /// let rules = Engine.load("SecRuleEngine On\n")?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    /// # Ok::<(), modsec::LoadError>(())
    /// ```
    pub fn transaction<'r>(&self, request: Request<'r>) -> Transaction<'_, 'r> {
        let request_body_processor = initial_body_processor(&request);
        Transaction {
            ruleset: self,
            request,
            processed: false,
            processed_body: false,
            processed_response: false,
            processed_logging: false,
            processing_failed: false,
            state: state::TransactionState::default(),
            messages: Vec::new(),
            request_body_processor,
            parsed_form: None,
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
        // Continuations are joined before parsing so every directive follows the
        // same generated SecLang statement grammar, regardless of physical layout.
        let source_map = source_map::SourceMap::new(source);
        let mut statements = Vec::new();
        for logical in source_map.logical_lines() {
            let text = logical.text();
            let line = source_map
                .position(logical.start_byte())
                .map_or(1, |position| position.line);
            if text.trim().is_empty() || text.trim_start().starts_with('#') {
                continue;
            }
            if let Ok(directive) = statement::parse_directive(text) {
                if directive.name == "SecMarker" {
                    statements.push(compile::Statement::Marker {
                        name: directive.body.trim().trim_matches(['"', '\'']).to_owned(),
                        line,
                    });
                    continue;
                }
                if directive.name != "SecRuleEngine" { /* Parse rule and action directives below. */
                } else {
                    let value = directive
                        .body
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_owned();
                    statements.push(compile::Statement::Engine { value, line });
                    continue;
                }
            }
            let response_access_tokens = lexer::lex(text).ok();
            if let Some(tokens) = response_access_tokens
                .as_ref()
                .map(|tokens| tokens.iter().collect::<Vec<_>>())
                && sec_lang::response_body_access(&tokens).is_ok()
            {
                let value = tokens.get(1).map_or("", |token| token.text).to_owned();
                statements.push(compile::Statement::ResponseBodyAccess { value, line });
                continue;
            }
            let mime_type_tokens = lexer::lex(text).ok();
            if let Some(tokens) = mime_type_tokens
                .as_ref()
                .map(|tokens| tokens.iter().collect::<Vec<_>>())
                && sec_lang::response_body_mime_types_clear(&tokens).is_ok()
            {
                statements.push(compile::Statement::ResponseBodyMimeTypesClear);
                continue;
            }
            if let Some(tokens) = mime_type_tokens
                .as_ref()
                .map(|tokens| tokens.iter().collect::<Vec<_>>())
                && sec_lang::response_body_mime_type(&tokens).is_ok()
            {
                let raw = text
                    .strip_prefix("SecResponseBodyMimeType")
                    .unwrap_or("")
                    .trim();
                let value = raw.trim_matches('"').to_owned();
                statements.push(compile::Statement::ResponseBodyMimeType { value, line });
                continue;
            }
            if let Ok(action) = statement::parse_action(text) {
                statements.push(compile::Statement::Action {
                    actions: action.actions.trim_matches('"').to_owned(),
                    line,
                });
                continue;
            }
            let parsed = statement::parse(text)
                .map_err(|_| LoadError::new(line, "invalid or unsupported directive syntax"))?;
            let operator = parsed.operator;
            let operator = operator
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| LoadError::new(line, "invalid operator"))?;
            let actions = parsed
                .actions
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or("");
            statements.push(compile::Statement::Rule {
                variable: parsed.targets.to_owned(),
                operator: operator.to_owned(),
                actions: actions.to_owned(),
                line,
            });
        }

        let (enabled, response_body_access, response_body_mime_types, rules) =
            compile::compile(statements)?;
        Ok(RuleSet {
            enabled,
            response_body_access,
            response_body_mime_types,
            rules,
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
    processed_body: bool,
    processed_response: bool,
    processed_logging: bool,
    processing_failed: bool,
    /// Mutable TX variables owned by this transaction, never shared by rulesets.
    state: state::TransactionState,
    messages: Vec<RuleMessage>,
    request_body_processor: &'static str,
    parsed_form: Option<Vec<OwnedArgument<'r>>>,
}

fn initial_body_processor(request: &Request<'_>) -> &'static str {
    for header in request.headers() {
        if header.name.eq_ignore_ascii_case(b"content-type") {
            let value = header
                .value
                .split(|byte| *byte == b';')
                .next()
                .unwrap_or(b"")
                .trim_ascii();
            if value.eq_ignore_ascii_case(b"application/x-www-form-urlencoded") {
                return "URLENCODED";
            }
        }
    }
    ""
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
    /// Return the effective request-body processor name selected for this transaction.
    ///
    /// The value is initialized from the first `Content-Type` header. This slice
    /// recognizes URL-encoded content when phase two has parsed a present body.
    pub fn request_body_processor(&self) -> &'static str {
        self.request_body_processor
    }
    /// Parsed URL-encoded request-body arguments, available after successful phase two.
    pub fn request_body_arguments(&self) -> Option<&[OwnedArgument<'r>]> {
        self.parsed_form.as_deref()
    }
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

    /// Read a transaction-local TX value as bytes.
    ///
    /// Names may be provided as `TX.name` or `name`, case-insensitively.
    /// The returned slice is borrowed from this transaction.
    pub fn tx_get(&self, name: &str) -> Result<Option<&[u8]>, state::StateError> {
        self.state.get(name)
    }

    /// Set a transaction-local TX value without converting bytes to UTF-8.
    pub fn tx_set(&mut self, name: &str, value: &[u8]) -> Result<(), state::StateError> {
        self.state.set_bytes(name, value)
    }

    /// Evaluate request-header rules once and return the observable decision.
    pub fn process_request_headers(&mut self) -> Result<Outcome, state::StateError> {
        if self.processing_failed {
            return Err(state::StateError::PreviousExecutionFailed);
        }
        if self.processed {
            return Ok(Outcome::Continue);
        }
        self.processed = true;
        if !self.ruleset.enabled {
            return Ok(Outcome::Continue);
        }
        let evaluated = evaluate::phase(
            1,
            self.ruleset.enabled,
            &self.ruleset.rules,
            evaluate::PhaseInputs {
                method: self.request.method(),
                response_status: self.request.response_status(),
                response_body: self.request.response_body(),
                response_body_access: self.ruleset.response_body_access,
                request_body_processor: &mut self.request_body_processor,
            },
            &mut self.state,
        );
        let (outcome, messages) = match evaluated {
            Ok(result) => result,
            Err(error) => {
                self.processing_failed = true;
                return Err(error);
            }
        };
        self.messages.extend(messages);
        Ok(outcome)
    }

    /// Evaluate phase-two rules in source order after the request body is available.
    pub fn process_request_body(&mut self) -> Result<Outcome, state::StateError> {
        if self.processing_failed {
            return Err(state::StateError::PreviousExecutionFailed);
        }
        if self.processed_body {
            return Ok(Outcome::Continue);
        }
        if self.request_body_processor == "URLENCODED"
            && let Some(body) = self.request.request_body()
        {
            self.parsed_form = Some(
                parse_form(
                    body,
                    FormLimits {
                        max_bytes: 1_048_576,
                        max_fields: 10_000,
                    },
                )
                .map_err(|error| {
                    self.processing_failed = true;
                    state::StateError::FormProcessing(error)
                })?,
            );
        }
        self.processed_body = true;
        let evaluated = evaluate::phase(
            2,
            self.ruleset.enabled,
            &self.ruleset.rules,
            evaluate::PhaseInputs {
                method: self.request.method(),
                response_status: self.request.response_status(),
                response_body: self.request.response_body(),
                response_body_access: self.ruleset.response_body_access,
                request_body_processor: &mut self.request_body_processor,
            },
            &mut self.state,
        );
        let (outcome, messages) = match evaluated {
            Ok(result) => result,
            Err(error) => {
                self.processing_failed = true;
                return Err(error);
            }
        };
        self.messages.extend(messages);
        Ok(outcome)
    }

    /// Evaluate response-header phase-three rules exactly once.
    pub fn process_response_headers(&mut self) -> Result<Outcome, state::StateError> {
        self.process_later_phase(3, false)
    }

    /// Evaluate response-body phase-four rules exactly once when access is enabled.
    pub fn process_response_body(&mut self) -> Result<Outcome, state::StateError> {
        self.process_later_phase(4, false)
    }

    /// Evaluate logging phase-five rules exactly once.
    pub fn process_logging(&mut self) -> Result<Outcome, state::StateError> {
        self.process_later_phase(5, true)
    }

    fn process_later_phase(
        &mut self,
        phase: u8,
        logging: bool,
    ) -> Result<Outcome, state::StateError> {
        if self.processing_failed {
            return Err(state::StateError::PreviousExecutionFailed);
        }
        let processed = if logging {
            &mut self.processed_logging
        } else {
            &mut self.processed_response
        };
        if *processed {
            return Ok(Outcome::Continue);
        }
        *processed = true;
        if phase == 4 && self.ruleset.response_body_access && !self.response_mime_type_allowed() {
            return Ok(Outcome::Continue);
        }
        match evaluate::phase(
            phase,
            self.ruleset.enabled,
            &self.ruleset.rules,
            evaluate::PhaseInputs {
                method: self.request.method(),
                response_status: self.request.response_status(),
                response_body: self.request.response_body(),
                response_body_access: self.ruleset.response_body_access,
                request_body_processor: &mut self.request_body_processor,
            },
            &mut self.state,
        ) {
            Ok((outcome, messages)) => {
                self.messages.extend(messages);
                Ok(outcome)
            }
            Err(error) => {
                self.processing_failed = true;
                Err(error)
            }
        }
    }

    fn response_mime_type_allowed(&self) -> bool {
        let Some(value) = self.request.response_headers().and_then(|headers| {
            headers
                .iter()
                .find(|header| header.name.eq_ignore_ascii_case(b"content-type"))
                .map(|header| header.value)
        }) else {
            return true;
        };
        let mime = value
            .split(|byte| *byte == b';')
            .next()
            .unwrap_or_default()
            .trim_ascii();
        self.ruleset
            .response_body_mime_types
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(&String::from_utf8_lossy(mime)))
    }
}
