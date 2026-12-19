//! A synchronous, safe-Rust ModSecurity rule engine prototype.
//!
//! The first slice supports `SecRuleEngine On` and one-line `SecRule`
//! directives using `REQUEST_METHOD`, `@streq`, `id`, `phase:1`, `deny`, and
//! `status`. Unsupported syntax is rejected rather than ignored.
//!
//! # Typed syntax diagnostics
//!
//! A malformed recognized declaration exposes its parser error through
//! `Error::source` and its physical byte location when the source mapping is
//! unambiguous. Offsets and columns count UTF-8 bytes in the original physical
//! source.
//!
//! ```
//! use modsec::Engine;
//! use std::error::Error;
//! let text = "SecRuleEngine On\nSecRuleUpdateTargetById 12";
//! let error = Engine.load(text).unwrap_err();
//! assert!(error.source().is_some());
//! let span = error.diagnostic_range().unwrap();
//! assert_eq!(span.start.line, 2);
//! assert!(span.start.byte <= text.len());
//! ```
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
//!
//! # Stateful phase observation
//!
//! ```
//! use modsec::{Engine, Observer, PhaseEvent, Request};
//! use std::sync::{Arc, Mutex};
//! #[derive(Clone, Debug)]
//! struct Events(Arc<Mutex<Vec<PhaseEvent>>>);
//! impl Observer for Events {
//!     fn on_phase(&self, event: PhaseEvent) { self.0.lock().unwrap().push(event); }
//! }
//! let events = Events(Arc::new(Mutex::new(Vec::new())));
//! let rules = Engine.load("SecRuleEngine On").unwrap().with_phase_observer(events.clone());
//! let borrowed_method = String::from("GET");
//! let mut transaction = rules.transaction(Request::new(&borrowed_method));
//! transaction.process_request_headers().unwrap();
//! assert_eq!(events.0.lock().unwrap().len(), 2);
//! ```
//!
//! # Typed response-header call completions
//!
//! ```
//! use modsec::{Engine, Header, Observer, PhaseCall, PhaseCallObservation, PhaseCallResult, PhaseEvent, Request};
//! use std::sync::{Arc, Mutex};
//! #[derive(Clone, Debug, Default)]
//! struct Calls(Arc<Mutex<Vec<PhaseCallObservation>>>);
//! impl Observer for Calls {
//!     fn on_phase(&self, _: PhaseEvent) {}
//!     fn on_phase_call(&self, call: PhaseCallObservation) { self.0.lock().unwrap().push(call); }
//! }
//! let calls = Calls::default();
//! let rules = Engine.load(concat!("SecRuleEngine On\n", r#"SecRule RESPONSE_CONTENT_TYPE "@streq apple" "id:7201,phase:3,deny,status:403""#)).unwrap()
//!     .with_phase_observer(calls.clone());
//! let apple = [Header { name: b"Content-Type", value: b"apple" }];
//! let pear = [Header { name: b"Content-Type", value: b"pear" }];
//! let mut first = rules.transaction(Request::new("GET").with_response_headers(&apple));
//! let mut second = rules.transaction(Request::new("GET").with_response_headers(&pear));
//! assert!(matches!(first.process_response_headers().unwrap(), modsec::Outcome::Deny { .. }));
//! second.process_response_headers().unwrap();
//! first.process_response_headers().unwrap();
//! let observations = calls.0.lock().unwrap();
//! assert_eq!(observations.iter().map(|e| e.result).collect::<Vec<_>>(),
//!     [PhaseCallResult::Deny, PhaseCallResult::Continue, PhaseCallResult::Continue]);
//! assert_eq!(observations[0].transaction_id, first.observer_transaction_id());
//! assert_ne!(observations[0].transaction_id, observations[1].transaction_id);
//! assert_eq!(observations[2].invocation, 2);
//! assert!(observations.iter().all(|event| event.phase == PhaseCall::ResponseHeaders));
//! ```
//!
//! # Per-rule outcomes
//!
//! ```
//! use modsec::{Engine, Observer, PhaseEvent, Request, RuleEvent};
//! use std::sync::{Arc, Mutex};
//! #[derive(Clone, Debug)]
//! struct Events(Arc<Mutex<Vec<RuleEvent>>>);
//! impl Observer for Events {
//!     fn on_phase(&self, _: PhaseEvent) {}
//!     fn on_rule(&self, event: RuleEvent) { self.0.lock().unwrap().push(event); }
//! }
//! let events = Events(Arc::new(Mutex::new(Vec::new())));
//! let rules = Engine.load(concat!(
//!     "SecRuleEngine On\n",
//!     "SecRule REQUEST_METHOD \"@streq POST\" \"id:7001,phase:1,pass,nolog\"\n",
//!     "SecRule REQUEST_METHOD \"@streq GET\" \"id:7002,phase:1,deny,status:403\"\n",
//! )).unwrap().with_phase_observer(events.clone());
//! let mut transaction = rules.transaction(Request::new("GET"));
//! assert!(matches!(transaction.process_request_headers().unwrap(), modsec::Outcome::Deny { status: 403, rule_id: 7002 }));
//! let outcomes = events.0.lock().unwrap();
//! assert_eq!(outcomes[0], RuleEvent { rule_id: 7001, matched: false, intervention: None });
//! assert_eq!(outcomes[1], RuleEvent { rule_id: 7002, matched: true, intervention: Some(403) });
//! ```
//!
//! # Retained message observation
//!
//! ```
//! use modsec::{Engine, MessageByteMetadata, MessageObservation, Observer, PhaseEvent, Request};
//! use std::sync::{Arc, Mutex};
//! #[derive(Clone, Debug, Default)]
//! struct Messages(Arc<Mutex<Vec<(u64, u8, usize, u64)>>>);
//! impl Observer for Messages {
//!     fn on_phase(&self, _: PhaseEvent) {}
//!     fn on_message_with_metadata(&self, e: MessageObservation<'_>, bytes: MessageByteMetadata<'_>) {
//!         assert_eq!(bytes.message_bytes(), Some(b"fruit".as_slice()));
//!         assert_eq!(bytes.logdata_bytes(), None);
//!         assert_eq!(bytes.tag_bytes(), Some([b"label".to_vec()].as_slice()));
//!         self.0.lock().unwrap().push((e.transaction_id, e.phase, e.occurrence, e.message.rule_id));
//!     }
//! }
//! let events = Messages::default();
//! let rules = Engine.load(concat!("SecRuleEngine On\n", "SecRule REQUEST_METHOD \"@streq GET\" \"id:7101,phase:1,pass,msg:'fruit',tag:'label'\"")).unwrap()
//!     .with_phase_observer(events.clone());
//! let mut tx = rules.transaction(Request::new("GET"));
//! tx.process_request_headers().unwrap();
//! assert_eq!(events.0.lock().unwrap().as_slice(), &[(tx.observer_transaction_id(), 1, 0, 7101)]);
//! ```
//!
//! # Retained message attribution
//!
//! Read `message_contexts()` alongside `messages()` after evaluation. Both
//! slices are transaction-owned and index-aligned; each context's occurrence
//! and transaction token therefore stay bound to its message, even if phases
//! are interleaved with other transactions. Contexts also remain available
//! when a later phase returns an error.
//!
//! ```
//! use modsec::{Engine, Request};
//! let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7102,phase:1,pass,msg:'fruit'\"").unwrap();
//! let mut apple = rules.transaction(Request::new("GET"));
//! let mut pear = rules.transaction(Request::new("GET"));
//! apple.process_request_headers().unwrap();
//! pear.process_request_headers().unwrap();
//! let message = &apple.messages()[0];
//! let context = &apple.message_contexts()[0];
//! assert_eq!(message.rule_id, 7102);
//! assert_eq!(context.transaction_id, apple.observer_transaction_id());
//! assert_ne!(context.transaction_id, pear.observer_transaction_id());
//! assert_eq!((context.phase, context.status), (1, None));
//! ```

use operators::{NumericOperator, StringOperator};

fn map_expanded_source_error(error: LoadError, lines: &[sources::SourceLine]) -> SourceError {
    match lines.get(error.line.saturating_sub(1)) {
        Some(line) => SourceError::RuleAt {
            path: line.path.clone(),
            source: LoadError {
                line: line.line,
                diagnostic_range: physical_diagnostic_range(&error, line),
                parse_cause: error.parse_cause,
                ..error
            },
        },
        None => SourceError::Rule(error),
    }
}
mod audit_message;
pub mod clock;
pub mod concurrent_audit;
mod geo;
mod geo_selector;
pub use geo::{GeoDatabase, GeoError};
mod transformations;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{
    error::Error,
    fmt,
    io::Write,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
};
static NEXT_OBSERVER_TRANSACTION_ID: AtomicU64 = AtomicU64::new(1);

fn parse_unsigned_decimal(value: &str) -> Result<usize, ()> {
    let value = value.trim();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(());
    }
    value.parse().map_err(|_| ())
}

#[cfg(test)]
mod unsigned_body_limit_tests {
    use super::*;

    #[test]
    fn body_limit_values_use_unsigned_decimal_tokens() {
        for directive in [
            "SecRequestBodyLimit",
            "SecResponseBodyLimit",
            "SecRequestBodyNoFilesLimit",
        ] {
            for value in ["3", "03", "0", "18446744073709551615"] {
                assert!(
                    Engine.load(&format!("{directive} {value}\n")).is_ok(),
                    "{directive} {value}"
                );
            }
            for value in ["+3", "-3", "3suffix", "18446744073709551616"] {
                let error = Engine.load(&format!("{directive} {value}\n")).unwrap_err();
                assert_eq!(
                    error.kind(),
                    LoadErrorKind::Configuration,
                    "{directive} {value}"
                );
            }
            let error = Engine.load(&format!("{directive} \n")).unwrap_err();
            assert_eq!(error.kind(), LoadErrorKind::Syntax, "{directive} empty");
        }
    }
}

pub use transformations::{Transformation, apply_transformations};
pub use transformations::{UnicodeMap, UnicodeMapError, apply_transformations_with_map};
/// Decimal identifier attached to a compiled SecRule/SecAction.
///
/// This is `u64` so valid identifiers above the 32-bit range remain distinct
/// throughout loading, evaluation, extensions, and retained observations.
pub type RuleId = u64;

mod collection_order;
mod variables;
pub use variables::{RequestVariables, Value as VariableValue, VariableResolutionError};

/// Error returned when a transaction readback selector is outside its supported scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionReadError {
    UnsupportedSelector(Vec<u8>),
}
impl fmt::Display for TransactionReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSelector(selector) => {
                write!(f, "unsupported transaction selector: {selector:?}")
            }
        }
    }
}
impl Error for TransactionReadError {}
mod sources;
pub use sources::SourceRead;
pub use sources::{IncludeSite, SourceError, SourceFailure};
pub mod cookies;
mod fields;
mod multipart;
mod uploaded_files;
pub use cookies::{Cookie, CookieHeaders, CookieIter};
pub use fields::{
    Argument, ArgumentBytes, ArgumentView, EffectiveUniqueId, EffectiveUniqueIdError, FormError,
    FormLimits, Header, OwnedArgument, Request, ResponseBodyBuilder, UploadMetadata, parse_form,
    parse_query, parse_query_with_separator,
};
pub use uploaded_files::{UploadFileError, UploadFileOperation};
pub mod action_list;
pub mod collections;
mod compile;
pub mod defaults;
mod detector;
mod evaluate;
pub mod lexer;
pub mod operators;
pub mod pcre_match;
pub mod phrase;
pub mod process_clock;
pub mod regex;
pub mod request_body;
pub mod request_body_buffer;
pub use request_body::{BodyAccess, BodyLimitAction, BodyPolicy, XmlArgsMode};
mod request_body_append;
pub use request_body_append::RequestBodyAppend;
pub use request_body_buffer::{RequestBodyBuffer, RequestBodyBufferError, RequestBodySegments};
mod retained_text;
pub mod source_map;
pub mod state;
pub mod statement;
pub mod target_list;
pub mod validation;
pub mod xml;

mod extension;
pub use extension::{
    Action, ActionContext, ActionError, ActionFailure, ActionRegistrationError, ActionRegistry,
    ExtensionContext, Operator, OperatorError, OperatorFailure, OperatorRegistrationError,
    OperatorRegistry,
};
pub use extension::{
    CustomVariableValue, CustomVariableValueRef, RegisteredAssignmentShapeError,
    RegisteredLogdataShapeError, Variable, VariableError, VariableRegistrationError,
    VariableRegistry,
};
pub use extension::{
    Transformation as CustomTransformation, TransformationError, TransformationFailure,
    TransformationRegistrationError, TransformationRegistry,
};
pub use transformations::{
    PreparedTransformation, TransformationResolutionError, apply_prepared, apply_prepared_sequence,
    try_apply_prepared, try_apply_prepared_sequence,
};

peg::parser! {
    grammar sec_lang<'tok, 'src>() for [&'tok lexer::Lexeme<'src>] {
        rule is(t: lexer::Token) = [l if l.token == t]
        rule word() -> &'src str = [l if l.token == lexer::Token::Word] { l.text }
        rule number() -> &'src str = [l if l.token == lexer::Token::Number] { l.text }
        rule quoted() -> &'src str = [l if l.token == lexer::Token::Quoted] { l.text }
        rule path() -> &'src str = [l if l.token == lexer::Token::Path] { l.text }
        rule eol() = is(lexer::Token::Newline)*
        pub rule engine() = is(lexer::Token::SecRuleEngine) is(lexer::Token::Word) eol()
        pub rule include_line() -> &'src str = is(lexer::Token::Include) p:(quoted() / path() / word()) eol() { p }
        pub rule action_line() -> &'src str = is(lexer::Token::SecAction) a:quoted() eol() { a }
        pub rule rule_line() -> (&'src str, &'src str, &'src str) =
            is(lexer::Token::SecRule) v:word() op:quoted() actions:quoted() eol() { (v, op, actions) }
        pub rule rule_remove_by_id_line() = is(lexer::Token::SecRuleRemoveById) number() eol()
    }
}

/// Errors returned while loading the currently supported SecLang subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    line: usize,
    message: String,
    byte_range: Option<validation::ByteRangeError>,
    kind: LoadErrorKind,
    diagnostic_range: Option<Box<source_map::SourceRange>>,
    parse_cause: Option<statement::ParseError>,
    web_app_id_cause: Option<WebAppIdError>,
    detail_cause: Option<Box<LoadDetailCause>>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum LoadDetailCause {
    RuleId(std::num::ParseIntError),
    ActionList(action_list::ParseError),
    Geo(GeoError),
}
/// Typed reason a `SecWebAppId` operand was rejected.
///
/// The associated [`LoadError::diagnostic_range`] identifies the rejected
/// operand in UTF-8 bytes; an unclosed quote is reported at physical EOF.
///
/// ```
/// use modsec::{Engine, WebAppIdError};
/// use std::error::Error;
/// let error = Engine.load("SecWebAppId \"\"").unwrap_err();
/// assert_eq!(error.web_app_id_cause(), Some(WebAppIdError::EmptyQuotedValue));
/// assert_eq!(Error::source(&error).unwrap().downcast_ref::<WebAppIdError>(),
///            Some(&WebAppIdError::EmptyQuotedValue));
/// assert_eq!(error.diagnostic_range().unwrap().start.column, 13);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebAppIdError {
    /// The unquoted value is empty.
    EmptyValue,
    /// A double-quoted operand has no closing quote.
    UnclosedQuote,
    /// A double-quoted operand contains no label bytes.
    EmptyQuotedValue,
    /// Unexpected non-comment text follows a quoted operand.
    TrailingOperand,
}
impl fmt::Display for WebAppIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid SecWebAppId operand: {self:?}")
    }
}
impl Error for WebAppIdError {}
/// Stable category for a rule-loading failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadErrorKind {
    Syntax,
    Unsupported,
    Configuration,
    Filesystem,
}
impl LoadError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
            byte_range: None,
            kind: LoadErrorKind::Syntax,
            diagnostic_range: None,
            parse_cause: None,
            web_app_id_cause: None,
            detail_cause: None,
        }
    }
    fn invalid_rule_id(line: usize, cause: std::num::ParseIntError) -> Self {
        let mut error = Self::new(line, "invalid id");
        error.detail_cause = Some(Box::new(LoadDetailCause::RuleId(cause)));
        error
    }
    fn action_list(line: usize, actions: &str, cause: action_list::ParseError) -> Self {
        let mut message = cause.to_string();
        if let Some(action) = action_list::incomplete_action(actions) {
            use std::fmt::Write;
            // Writing to a String is infallible.
            let _ = write!(message, " for action `{action}`");
        }
        let mut error = Self::new(line, message);
        error.detail_cause = Some(Box::new(LoadDetailCause::ActionList(cause)));
        error
    }
    fn unsupported(line: usize, message: impl Into<String>) -> Self {
        let mut error = Self::new(line, message);
        error.kind = LoadErrorKind::Unsupported;
        error
    }
    fn configuration(line: usize, message: impl Into<String>) -> Self {
        let mut error = Self::new(line, message);
        error.kind = LoadErrorKind::Configuration;
        error
    }
    fn with_byte_range(line: usize, error: validation::ByteRangeError) -> Self {
        Self {
            line,
            message: format!("invalid byte range: {error}"),
            byte_range: Some(error),
            kind: LoadErrorKind::Syntax,
            diagnostic_range: None,
            parse_cause: None,
            web_app_id_cause: None,
            detail_cause: None,
        }
    }
    /// One-based source line associated with the error.
    pub fn line(&self) -> usize {
        self.line
    }
    /// Stable public classification; independent of the human-readable message.
    pub fn kind(&self) -> LoadErrorKind {
        self.kind
    }
    /// Physical source span when the failing parser supplied a trustworthy byte offset.
    ///
    /// Byte offsets and columns count UTF-8 bytes; lines and columns are one-based
    /// and the range end is exclusive. A zero-width range denotes an EOF error.
    pub fn diagnostic_range(&self) -> Option<&source_map::SourceRange> {
        self.diagnostic_range.as_deref()
    }
    /// Underlying integer conversion error for an invalid rule `id` action.
    ///
    /// The human-readable diagnostic remains `invalid id`; callers can
    /// inspect the integer error kind without parsing that message.
    pub fn rule_id_cause(&self) -> Option<&std::num::ParseIntError> {
        match self.detail_cause.as_deref() {
            Some(LoadDetailCause::RuleId(cause)) => Some(cause),
            _ => None,
        }
    }
    /// Underlying action-list syntax error, with a byte offset in the action payload.
    ///
    /// The offset is not a physical source column. The enclosing error retains
    /// its source line; explicit-source loading also retains the caller's label.
    pub fn action_list_cause(&self) -> Option<&action_list::ParseError> {
        match self.detail_cause.as_deref() {
            Some(LoadDetailCause::ActionList(cause)) => Some(cause),
            _ => None,
        }
    }
    /// Typed reason when a `SecWebAppId` operand was rejected.
    pub fn web_app_id_cause(&self) -> Option<WebAppIdError> {
        self.web_app_id_cause
    }
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}
impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.detail_cause
            .as_deref()
            .map(|cause| match cause {
                LoadDetailCause::RuleId(cause) => cause as &(dyn Error + 'static),
                LoadDetailCause::Geo(cause) => cause as &(dyn Error + 'static),
                LoadDetailCause::ActionList(cause) => cause as &(dyn Error + 'static),
            })
            .or_else(|| {
                self.byte_range
                    .as_ref()
                    .map(|e| e as &(dyn Error + 'static))
            })
            .or_else(|| {
                self.parse_cause
                    .as_ref()
                    .map(|e| e as &(dyn Error + 'static))
            })
            .or_else(|| {
                self.web_app_id_cause
                    .as_ref()
                    .map(|e| e as &(dyn Error + 'static))
            })
    }
}

fn physical_diagnostic_range(
    error: &LoadError,
    line: &sources::SourceLine,
) -> Option<Box<source_map::SourceRange>> {
    if error.web_app_id_cause.is_none() {
        return error.diagnostic_range.clone();
    }
    let range = error.diagnostic_range.as_deref()?;
    let start = line
        .bytes
        .start
        .checked_add(range.start.column.checked_sub(1)?)?;
    let end = line
        .bytes
        .start
        .checked_add(range.end.column.checked_sub(1)?)?;
    source_map::SourceMap::new(&line.source)
        .range(start..end)
        .ok()
        .map(Box::new)
}

fn declaration_parse_error(
    line: usize,
    text: &str,
    cause: statement::ParseError,
    logical: &source_map::SourceMap,
    origin: Option<&sources::SourceLine>,
) -> LoadError {
    let mut error = LoadError::new(line, "invalid declaration syntax");
    error.parse_cause = Some(cause.clone());
    if let Some(origin) = origin {
        let physical = source_map::SourceMap::new(&origin.source);
        if let Some(original) = physical
            .logical_lines()
            .iter()
            .find(|candidate| candidate.start_byte() == origin.bytes.start)
        {
            error.diagnostic_range = original
                .map_span(cause.offset..cause.offset, &physical)
                .ok()
                .map(Box::new);
        }
    } else {
        // Parser offsets are relative to the statement, while `logical` indexes
        // the entire in-memory document. Map through the matching logical line
        // so preceding declarations cannot shift the reported location.
        let statement_line = logical.logical_lines().into_iter().find(|candidate| {
            logical
                .position(candidate.start_byte())
                .is_ok_and(|position| position.line == line)
        });
        if let Some(statement_line) = statement_line {
            error.diagnostic_range = statement_line
                .map_span(cause.offset..cause.offset, logical)
                .ok()
                .map(Box::new);
        }
    }
    let _ = text;
    error
}

/// A transaction execution failure, preserving its typed underlying cause.
#[derive(Debug)]
pub enum TransactionError {
    /// A configured diagnostic destination could not accept a lifecycle event.
    DebugLog(std::io::Error),
    /// A multipart temporary-file operation failed.
    UploadedFile(UploadFileError),
    /// Configured local geolocation record decoding failed.
    Geo(GeoError),
    /// The explicitly authorized configured audit writer failed.
    ConfiguredAudit(concurrent_audit::ConfiguredAuditError),
    /// A request body cannot be attached in the transaction's current lifecycle state.
    RequestBodyUnavailable(RequestBodyAttachError),
    /// Caller-owned storage could not complete segmented request-body input.
    RequestBodyBuffer(RequestBodyBufferError),
    /// A transaction-state expression or lookup failed.
    State(state::StateError),
    /// A compiled regular expression failed during matching.
    Regex(regex::RegexError),
    /// An invalid TX key selector was accepted by the reference loader but cannot be evaluated safely.
    InvalidTxSelector(String),
    /// A malformed audit-status pattern was accepted at load time and failed when used.
    InvalidAuditRelevantStatus(String),
    /// Legacy request-body processor failure, retained for source compatibility.
    ///
    /// Current built-in processors expose parse status through request-body
    /// variables and complete inspection rather than constructing this error.
    /// In particular, malformed multipart input does not by itself abort phase 2.
    RequestBodyProcessing(String),
    /// A registered custom operator failed while evaluating a request value.
    Operator(extension::OperatorError),
    /// A custom operator failed with a provider-defined typed cause.
    OperatorFailure(extension::OperatorFailure),
    /// A registered custom transformation failed while evaluating a request value.
    Transformation(extension::TransformationError),
    /// A custom transformation failed with a provider-defined typed cause.
    TransformationFailure(extension::TransformationFailure),
    /// A registered custom variable provider failed during request evaluation.
    Variable(extension::VariableError),
    /// A registered custom rule action failed.
    Action(extension::ActionError),
    /// A custom action failure raised through the source-preserving opt-in hook.
    ActionFailure(extension::ActionFailure),
    /// The selected native detection backend returned an error result.
    DetectorBackend(&'static str),
    /// A time-derived request variable could not be resolved.
    VariableResolution(VariableResolutionError),
    /// The operating system could not read process CPU time.
    ProcessClock(nix::errno::Errno),
}

/// Why a host could not attach the complete request body before phase two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestBodyAttachError {
    /// The request already supplied a body, including a present empty body.
    AlreadyPresent,
    /// No body is attached for explicit submission.
    NotPresent,
    /// Append policy has already been applied to the attached body.
    AlreadySubmitted,
    /// Header processing has not completed successfully.
    HeadersNotProcessed,
    /// Phase two or a later phase has started, or the transaction is terminal.
    TooLate,
}

impl fmt::Display for RequestBodyAttachError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "request body cannot be attached: {self:?}")
    }
}
impl Error for RequestBodyAttachError {}
impl fmt::Display for TransactionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UploadedFile(error) => error.fmt(f),
            Self::Geo(error) => error.fmt(f),
            Self::DebugLog(error) => write!(f, "debug log write failed: {error}"),
            Self::ConfiguredAudit(error) => error.fmt(f),
            Self::RequestBodyUnavailable(error) => error.fmt(f),
            Self::RequestBodyBuffer(error) => error.fmt(f),
            Self::State(error) => error.fmt(f),
            Self::Regex(error) => error.fmt(f),
            Self::InvalidTxSelector(pattern) => write!(f, "invalid TX target regex `{pattern}`"),
            Self::InvalidAuditRelevantStatus(error) => {
                write!(f, "invalid SecAuditLogRelevantStatus regex: {error}")
            }
            Self::RequestBodyProcessing(message) => {
                write!(f, "request body processing failed: {message}")
            }
            Self::Operator(error) => write!(f, "custom operator failed: {error}"),
            Self::OperatorFailure(error) => write!(f, "custom operator failed: {error}"),
            Self::Transformation(error) => write!(f, "custom transformation failed: {error}"),
            Self::TransformationFailure(error) => {
                write!(f, "custom transformation failed: {error}")
            }
            Self::Variable(error) => write!(f, "custom variable provider failed: {error}"),
            Self::Action(error) => write!(f, "custom action failed: {error}"),
            Self::ActionFailure(error) => write!(f, "custom action failed: {error}"),
            Self::DetectorBackend(operator) => {
                write!(f, "native detector returned an error for {operator}")
            }
            Self::VariableResolution(error) => error.fmt(f),
            Self::ProcessClock(error) => write!(f, "process CPU clock failed: {error}"),
        }
    }
}
impl Error for TransactionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::UploadedFile(error) => Some(error),
            Self::DebugLog(error) => Some(error),
            Self::Geo(error) => Some(error),
            Self::ConfiguredAudit(error) => Some(error),
            Self::State(error) => Some(error),
            Self::Regex(error) => Some(error),
            Self::InvalidTxSelector(_) => None,
            Self::InvalidAuditRelevantStatus(_) => None,
            Self::RequestBodyProcessing(_) => None,
            Self::RequestBodyUnavailable(error) => Some(error),
            Self::RequestBodyBuffer(error) => Some(error),
            Self::Operator(error) => Some(error),
            Self::OperatorFailure(error) => Some(error),
            Self::Transformation(error) => Some(error),
            Self::TransformationFailure(error) => Some(error),
            Self::Variable(error) => Some(error),
            Self::Action(error) => Some(error),
            Self::ActionFailure(error) => Some(error),
            Self::DetectorBackend(_) => None,
            Self::VariableResolution(error) => Some(error),
            Self::ProcessClock(error) => Some(error),
        }
    }
}
impl From<state::StateError> for TransactionError {
    fn from(error: state::StateError) -> Self {
        match error {
            state::StateError::ProcessClock(error) => Self::ProcessClock(error),
            other => Self::State(other),
        }
    }
}
impl From<regex::RegexError> for TransactionError {
    fn from(error: regex::RegexError) -> Self {
        Self::Regex(error)
    }
}

/// A decision made at request-header phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// No supported rule denied this request at the request-header phase.
    Continue,
    /// A matching `deny` rule stopped processing with this status and rule ID.
    Deny { status: u16, rule_id: RuleId },
    /// A matched `redirect` rule requests that the host use this destination.
    /// The engine does not construct a response or contact/follow the destination.
    ///
    /// ```
    /// use modsec::{Engine, Outcome, Request};
    /// let rules = Engine.load(concat!(
    ///     "SecRuleEngine On\n",
    ///     "SecRule REQUEST_METHOD \"@streq GET\" \"id:9901,phase:1,redirect:/fruit/pear\"\n",
    /// ))?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// match tx.process_request_headers()? {
    ///     Outcome::Redirect { status, path, .. } => {
    ///         assert_eq!(status, 302);
    ///         assert_eq!(path, "/fruit/pear");
    ///         // Host decides how to respond; this engine never follows the path.
    ///     }
    ///     other => panic!("unexpected outcome: {other:?}"),
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    Redirect {
        status: u16,
        rule_id: RuleId,
        path: String,
    },
    /// The configured request-body limit rejected the request before phase-two rules.
    RequestBodyRejected { status: u16 },
    /// The configured response-body limit rejected response processing (host should return this status).
    ResponseBodyRejected { status: u16 },
}

/// Phase boundary notification. `result` is present only for the finished event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseEvent {
    /// Phase number (request headers is phase 1).
    pub phase: u8,
    /// Whether evaluation has entered or completed.
    pub boundary: PhaseBoundary,
    /// Final transaction decision, or error marker on completion.
    pub result: Option<PhaseResult>,
}

/// Phase boundary paired with its opaque in-process transaction token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseObservation {
    /// Process-local correlation token, unrelated to request data or external IDs.
    pub transaction_id: u64,
    /// Existing phase event payload.
    pub phase: PhaseEvent,
}

/// Extension category reported at an actual failing dispatch site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtensionFailureKind {
    /// A registered operator failed while evaluating a rule condition.
    Operator,
    /// A registered transformation failed while preparing an operator input.
    Transformation,
    /// A registered action failed while applying a matched rule.
    /// A registered variable provider failed while resolving a rule target.
    Variable,
    /// An observer callback failed. Observer failures are currently isolated
    /// and are not recursively reported through this callback.
    Observer,
    /// A custom action failed while applying a matched rule.
    Action,
}

/// A synchronous diagnostic for one actual failed extension call.
///
/// The error is borrowed, not wrapped or replaced. Hosts may inspect its typed
/// source chain during the callback. No provider is called again for diagnosis.
/// Currently covers registered variable target and count-target resolution only;
/// assignment and logdata expansion are not covered.
#[derive(Debug)]
pub struct ExtensionFailureObservation<'a> {
    /// Opaque process-local transaction token used by other observations.
    pub transaction_id: u64,
    /// Phase containing the failed call.
    pub phase: u8,
    /// Actual rule or chain-member ID, not the last successfully observed rule.
    pub rule_id: RuleId,
    /// Failed extension category.
    pub kind: ExtensionFailureKind,
    /// Extension-specific invocation context. Selector is present only for variable providers.
    pub context: ExtensionFailureContext<'a>,
    /// Complete target selector passed to the provider, borrowed for this call.
    pub selector: &'a [u8],
    /// Original transaction error returned to the caller after this callback.
    pub error: &'a TransactionError,
}

/// Stable call-site context for an extension failure.
#[derive(Debug, Clone, Copy)]
pub struct ExtensionFailureContext<'a> {
    /// Variable selector, or None for non-variable extensions.
    pub selector: Option<&'a [u8]>,
}

/// Supported host debug stream thresholds, independent of the file destination.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum DebugObservationLevel {
    /// No host debug callbacks (the default).
    #[default]
    Off,
    /// Supported ordinary phase, operator-entry, rule-outcome, and retention diagnostics (level 4).
    Execution,
    /// Execution diagnostics plus the disabled-audit-engine notice (level 5).
    Audit,
    /// Audit diagnostics plus ordinary configured-inapplicability reasons (level 9).
    /// This does not enable the native value-level trace or additional file levels.
    RuleProcessing,
}

/// One synchronous ordinary debug record; references expire when the callback returns.
///
/// Text contains engine-generated metadata, not request bytes or expanded rule messages.
/// This is a bounded stream, not every native debug diagnostic or native wording.
/// Ordinary configured-removal and evaluation records are delivered during evaluation,
/// in rule order relative to actual log delivery, not replayed after the phase.
/// Retention summaries remain phase-end diagnostics, not additional log deliveries.
/// Bounded ordinary operator-entry records include operator/target categories,
/// configured operand length/kind and negation. Additional `operator_call` records
/// for non-multiMatch request-variable `streq`, `pm` and `eq` conditions carry
/// the configured operand and selector text (Debug-escaped), including reached
/// chain members. They never carry subject values or expanded labels.
/// Matching `operator_result` records carry the actual completed condition result;
/// an evaluation error produces no fabricated result. Chain members use their own
/// compiled rule association and a zero-based member position (an unnumbered
/// native child is associated with its starter ID here).
/// Entry precedes resolution, including empty selection; it is not a per-value call trace.
#[derive(Debug, Clone, Copy)]
pub struct DebugObservation<'a> {
    /// Opaque process-local transaction correlation token.
    pub transaction_id: u64,
    /// Native-equivalent diagnostic threshold, currently 4, 5, or 9.
    pub level: u8,
    /// Engine-generated diagnostic text, borrowed for this callback only.
    pub event: &'a str,
}

/// Explicit consent for sensitive trim diagnostics, independent of file debug levels.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TrimObservationLevel {
    /// Do not disclose values or emit trim callbacks (the default).
    #[default]
    Disabled,
    /// Native level-9-style value diagnostics for the bounded ordinary path.
    Values,
}

/// One actual successful built-in `t:trim` step, before operator evaluation.
///
/// Only ordinary non-chain, non-multiMatch request-variable conditions are covered.
/// No-op trims are included; cleared transforms, removed targets, empty selections,
/// unexecuted rules and failed or unreached steps emit nothing. These bytes can
/// contain sensitive application data. References expire when the callback returns.
/// This does not write debug files or promise native diagnostic wording.
#[derive(Debug, Clone, Copy)]
pub struct TrimObservation<'a> {
    /// Opaque process-local transaction correlation token.
    pub transaction_id: u64,
    /// Actual evaluation phase.
    pub phase: u8,
    /// Compiled rule ID.
    pub rule_id: u64,
    /// Configured selector; not an expanded value.
    pub selector: &'a str,
    /// Resolved member key, if this is a collection value.
    pub key: Option<&'a [u8]>,
    /// Zero-based physical candidate position within this selector's evaluation order.
    pub candidate_index: usize,
    /// Zero-based position in the effective compiled transformation sequence.
    pub transformation_index: usize,
    /// Native change status when established for this transformation; `None`
    /// means the engine does not claim a status based on output-byte comparison.
    ///
    /// This is `Option<bool>` (rather than the former `bool`) because some
    /// built-in and custom transformations do not expose a reliably observable
    /// native status. Consumers migrating from the former field should handle
    /// `None` explicitly (for example, with `if let Some(changed) = ...`);
    /// treating `None` as `false` or deriving it from byte equality is not
    /// equivalent to an observed native status.
    pub changed: Option<bool>,
    /// Actual bytes returned by this trim, not the final transformation result.
    pub value: &'a [u8],
}

/// Synchronous, read-only recipient of transaction phase and rule events.
/// Implementations are shared across transactions and must support concurrent calls.
/// Panics raised by callbacks during Rust unwinding are contained and ignored, so
/// they do not alter transaction evaluation or its returned result. This does not
/// apply to panic-abort builds/processes: aborts cannot be caught.
pub trait Observer: Send + Sync + fmt::Debug {
    /// Observe a concrete error returned by a public transaction phase call.
    /// Events are delivered synchronously and in call order; callback panics are contained.
    fn on_transaction_error(&self, _event: TransactionErrorEvent) {}
    /// Explicitly opt into sensitive trim output. Default is disabled even when
    /// `SecDebugLogLevel` or the host debug stream is enabled. This synchronous
    /// query is panic-contained (a panic disables the signal for that candidate).
    fn trim_observation_level(&self) -> TrimObservationLevel {
        TrimObservationLevel::Disabled
    }

    /// Receive an actual trim outcome after explicitly opting in with
    /// [`Observer::trim_observation_level`]. Delivery is synchronous, in candidate
    /// and transform execution order, before operator/rule completion callbacks.
    /// Panics are contained; observers cannot change evaluation results.
    ///
    /// ```
    /// use modsec::{Engine, Observer, PhaseEvent, Request, TrimObservation, TrimObservationLevel};
    /// #[derive(Debug)] struct Diagnostics;
    /// impl Observer for Diagnostics {
    ///     fn on_phase(&self, _: PhaseEvent) {}
    ///     fn trim_observation_level(&self) -> TrimObservationLevel {
    ///         TrimObservationLevel::Values // explicit consent to application bytes
    ///     }
    ///     fn on_trim(&self, e: TrimObservation<'_>) {
    ///         assert_eq!(e.value, b"pear");
    ///         assert_eq!(e.changed, Some(true));
    ///     }
    /// }
    /// let rules = Engine.load("SecRule ARGS \"@streq pear\" \"id:1,phase:1,pass,t:trim\"")?
    ///     .with_phase_observer(Diagnostics);
    /// rules.transaction(Request::with_uri(b"GET", b"/?fruit=%20pear%20"))
    ///     .process_request_headers()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn on_trim(&self, _event: TrimObservation<'_>) {}

    /// Observe the explicitly enabled host debug stream.
    ///
    /// Configure with `RuleSet::with_debug_observation_level`. Independent of
    /// phase/rule callbacks and file logging; ordinary unwinding is contained.
    fn on_debug(&self, _event: DebugObservation<'_>) {}

    /// Observe an actual failed registered variable target dispatch.
    ///
    /// Emitted before phase completion; never emitted on success or a miss.
    /// This additive callback leaves existing event order unchanged. Panics are
    /// contained as for `on_phase`. All references expire on return.
    ///
    /// ```
    /// use modsec::{ExtensionFailureKind, ExtensionFailureObservation, Observer, PhaseEvent};
    /// #[derive(Debug)] struct FruitDiagnostics;
    /// impl Observer for FruitDiagnostics {
    ///     fn on_phase(&self, _: PhaseEvent) {}
    ///     fn on_extension_failure(&self, event: ExtensionFailureObservation<'_>) {
    ///         assert_eq!(event.kind, ExtensionFailureKind::Variable);
    ///         let _occurrence = (event.transaction_id, event.phase, event.rule_id);
    ///         // Inspect event.error and its typed sources synchronously here.
    ///     }
    /// }
    /// ```
    fn on_extension_failure(&self, _event: ExtensionFailureObservation<'_>) {}

    /// Observe values committed by a custom action through `ActionContext::set_extension_values`.
    ///
    /// ```
    /// use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Observer, Request};
    /// use std::sync::{Arc, Mutex};
    /// #[derive(Debug)] struct Put;
    /// impl Action for Put {
    ///     fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
    ///         c.set_extension_values(b"FRUIT", vec![b"pear".to_vec()]); Ok(())
    ///     }
    /// }
    /// #[derive(Debug, Default, Clone)] struct Seen(Arc<Mutex<Vec<(u64, u8, u64, Vec<u8>, Vec<u8>)>>>);
    /// impl Observer for Seen {
    ///     fn on_phase(&self, _: modsec::PhaseEvent) {}
    ///     fn on_extension_values(&self, e: modsec::ExtensionValuesObservation<'_>) {
    ///         self.0.lock().unwrap().push((e.transaction_id, e.phase, e.rule_id, e.name.to_vec(), e.values[0].clone()));
    ///     }
    /// }
    /// let mut actions = ActionRegistry::new(); actions.register("put", Put)?;
    /// let rules = Engine.load_with_actions("SecRuleEngine On\nSecAction \"id:99090,phase:1,pass,put\"", &actions)?;
    /// let seen = Seen::default();
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.process_request_headers()?;
    /// assert_eq!(seen.0.lock().unwrap().len(), 0); // observer is opt-in
    /// let rules = Engine.load_with_actions("SecRuleEngine On\nSecAction \"id:99090,phase:1,pass,put\"", &actions)?.with_phase_observer(seen.clone());
    /// let mut tx = rules.transaction(Request::new("GET")); tx.process_request_headers()?;
    /// assert_eq!(seen.0.lock().unwrap()[0].1, 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    /// The exact label key and complete resulting value list are borrowed for this synchronous
    /// callback only. Repeated writes produce repeated events; writes are reported immediately,
    /// including writes made before an action later returns an error. Unexecuted actions,
    /// native variables, and direct `ExtensionContext` mutations are excluded. Panics are contained.
    fn on_extension_values(&self, _event: ExtensionValuesObservation<'_>) {}
    /// Observe completion of an explicit response-header, response-body, or logging phase call. This callback
    /// runs once per public invocation, including repeats and previous-error returns.
    /// It is opt-in through the configured observer and does not change the returned result.
    fn on_phase_call(&self, _event: PhaseCallObservation) {}
    /// Observe each public request-header phase invocation and its typed result.
    /// Synchronous and opt-in; errors are classified without changing the return value.
    ///
    /// ```
    /// use modsec::{Engine, Observer, Request, RequestPhaseCallObservation};
    /// #[derive(Debug)] struct Calls;
    /// impl Observer for Calls {
    ///     fn on_phase(&self, _: modsec::PhaseEvent) {}
    ///     fn on_request_phase_call(&self, event: RequestPhaseCallObservation) {
    ///         assert_eq!(event.phase, 1);
    ///         assert_eq!(event.invocation, 1);
    ///     }
    /// }
    /// let rules = Engine.load("")?.with_phase_observer(Calls);
    /// rules.transaction(Request::new("GET")).process_request_headers()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn on_request_phase_call(&self, _event: RequestPhaseCallObservation) {}
    /// Observe a successfully committed host response attachment or status update.
    /// Events contain only presence, byte length, and status facts, never payload bytes.
    /// The callback runs synchronously after transaction readback reflects the change;
    /// rejected operations and no-op status updates do not emit an event.
    fn on_host_state(&self, _event: HostStateObservation) {}
    /// Observe a successful literal assignment to a transaction-local `TX` name.
    /// This bounded event excludes arithmetic, deletion, regex-selected, chained,
    /// and non-TX mutations. The callback is synchronous and its byte slice is
    /// borrowed only for the duration of the call. Panics follow `on_phase` handling.
    fn on_tx_assignment(&self, _event: TxAssignment) {}
    /// Observe successful literal TX writes performed by an individually matched
    /// chain member. Opt-in and separate from `on_tx_assignment`, which excludes chains.
    /// Values are borrowed bytes valid only for this synchronous call. The event is
    /// emitted at the actual write point, so prior writes remain observable if a
    /// later member misses; it is not a prediction of final TX state. The byte value
    /// may contain application data, so avoid retaining or logging it unnecessarily.
    ///
    /// ```
    /// use modsec::{Engine, Observer, Request};
    /// use std::sync::{Arc, Mutex};
    /// #[derive(Debug, Default, Clone)]
    /// struct Writes(Arc<Mutex<Vec<(usize, Vec<u8>)>>>);
    /// impl Observer for Writes {
    ///     fn on_chain_tx_assignment(&self, e: modsec::ChainTxAssignment<'_>) {
    ///         self.0.lock().unwrap().push((e.member_position, e.value.to_vec()));
    ///     }
    ///     fn on_phase(&self, _event: modsec::PhaseEvent) {}
    /// }
    /// let seen = Writes::default();
    /// let rules = Engine.load(concat!(
    ///     "SecRuleEngine On\n",
    ///     "SecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,pass,nolog,chain\"\n",
    ///     "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=pear\"\n"
    /// ))?.with_phase_observer(seen.clone());
    /// let mut tx = rules.transaction(Request::new("POST"));
    /// tx.process_request_headers()?;
    /// assert_eq!(seen.0.lock().unwrap().as_slice(), &[(1, b"pear".to_vec())]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn on_chain_tx_assignment(&self, _event: ChainTxAssignment<'_>) {}
    /// Observe a successful ordinary TX deletion only when it removed a value.
    /// The name is normalized and borrowed for this synchronous callback.
    fn on_tx_deletion(&self, _event: TxDeletion) {}
    /// Observe an ordinary rule that was actually evaluated. This excludes rules
    /// bypassed by phase mismatch, removal, skip/skipAfter, or an earlier denial.
    /// The event contains rule identity and the final predicate result; `intervention`
    /// is set only when this rule itself caused a deny. No request bytes are exposed.
    fn on_rule(&self, _event: RuleEvent) {}
    /// Observe a rule result with transaction and phase attribution. Existing
    /// observers remain compatible: by default this forwards to [`on_rule`].
    /// The default forwards to [`Observer::on_rule`], preserving existing implementations.
    fn on_rule_context(&self, event: RuleObservation) {
        self.on_rule(event.rule);
    }
    /// Observe the real input and result for the narrowly supported scalar
    /// `REQUEST_METHOD @streq` evaluation. Bytes are borrowed for this call.
    /// Other selectors/operators and chains are intentionally excluded.
    fn on_method_streq(&self, _event: MethodStreqObservation<'_>) {}
    /// Observe a typed custom Action failure at its ordinary top-level rule boundary.
    /// Called synchronously once before the original typed error is returned; callback
    /// panics are contained. This is opt-in and does not replace rule or phase events.
    ///
    /// ```
    /// use modsec::{Action, ActionContext, ActionError, ActionFailure, ActionRegistry, Engine, Observer, Request};
    /// #[derive(Debug)] struct Broken;
    /// impl Action for Broken {
    ///     fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> { Ok(()) }
    ///     fn supports_arguments(&self) -> bool { true }
    ///     fn try_execute_with_argument_and_view(&self, _: &mut ActionContext<'_>, _: &str,
    ///         _: Option<&Request<'_>>, _: modsec::defaults::Phase) -> Result<(), ActionFailure> {
    ///         Err(ActionFailure::new(std::io::Error::other("fruit action failed")))
    ///     }
    /// }
    /// #[derive(Debug, Default)] struct Trace(std::sync::Mutex<Vec<u64>>);
    /// impl Observer for Trace {
    ///     fn on_phase(&self, _: modsec::PhaseEvent) {}
    ///     fn on_action_failure(&self, e: modsec::ActionFailureObservation) { self.0.lock().unwrap().push(e.rule_id); }
    /// }
    /// let mut actions = ActionRegistry::new(); actions.register("broken", Broken)?;
    /// let rules = Engine.load_with_actions("SecRuleEngine On\nSecAction \"id:9003,phase:1,pass,broken:pear\"", &actions)?;
    /// let trace = Trace::default();
    /// let rules = rules.with_phase_observer(trace);
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// assert!(tx.process_request_headers().is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn on_action_failure(&self, _event: ActionFailureObservation) {}
    /// Observe a matched redirect action as a host-only destination request.
    /// The path is borrowed for this synchronous callback; no response is sent.
    fn on_redirect(&self, _event: RedirectObservation<'_>) {}
    /// Observe a message only after it has been retained by the transaction.
    /// `occurrence` is its zero-based position in that transaction's `messages()`
    /// sequence, including messages from earlier phases. Called after the matching
    /// rule callback; phase-finished callbacks occur after all message callbacks.
    /// No ordering is guaranteed between concurrent transactions. The borrowed
    /// record is read-only and valid only during this synchronous call.
    fn on_message(&self, _event: MessageObservation<'_>) {}
    /// Observe a retained message with borrowed original byte metadata. The
    /// default forwards exactly once to [`Observer::on_message`].
    fn on_message_with_metadata<'a>(
        &self,
        event: MessageObservation<'a>,
        _metadata: MessageByteMetadata<'a>,
    ) {
        self.on_message(event);
    }
    /// Observe delivery to the host-facing rule log channel. This is distinct
    /// from retaining a record in `Transaction::messages()` and from `on_message`:
    /// it is called for the measured effective non-disruptive logged matches that
    /// deliver host warnings and have a retained record. For ordinary unchained
    /// matches without multiMatch, a final ordered action disabling delivery also disables this callback,
    /// without removing the legacy `messages()` record. Conversely, ordered
    /// `nolog,auditlog` delivers an ordinary warning while leaving that legacy view
    /// empty; the delivered record remains available through `retained_messages()`.
    /// Supported standalone positive multiMatch request rounds deliver before the
    /// final log actions and likewise need not populate the legacy view.
    /// A retained record alone does
    /// not imply delivery: disruptive matches are reported by `on_message` (when
    /// retained) and the transaction outcome, not this warning channel. The delivery
    /// carries its retained occurrence and record. This is a structured delivery
    /// notification, not a rendered error-log line: it does not synthesize host
    /// formatting, quoting, escaping, or fields that the rule did not provide.
    /// Implementations can synchronously copy the associated message and byte
    /// metadata into their own host log sink. This callback is infallible; borrowed
    /// data is valid only during the call, and panics are contained like other
    /// observer callbacks.
    fn on_log_delivery(&self, _event: LogDeliveryObservation<'_>) {}
    /// Observe log delivery with borrowed original message and logdata bytes. This
    /// preserves their values without applying host-log escaping or formatting. The
    /// default forwards exactly once to [`Observer::on_log_delivery`].
    fn on_log_delivery_with_metadata<'a>(
        &self,
        event: LogDeliveryObservation<'a>,
        _metadata: MessageByteMetadata<'a>,
    ) {
        self.on_log_delivery(event);
    }
    /// Observe a host log delivery with supported match provenance. The default
    /// forwards exactly once to [`Observer::on_log_delivery_with_metadata`], so
    /// existing callbacks and public event struct literals are unchanged.
    /// `None` means that no supported explanation is available, not no match.
    fn on_log_delivery_with_match_reason<'a>(
        &self,
        event: LogDeliveryObservation<'a>,
        metadata: MessageByteMetadata<'a>,
        _reason: Option<&'a MatchReason>,
    ) {
        self.on_log_delivery_with_metadata(event, metadata);
    }
    /// Observe a request phase boundary. Events contain summaries, not request data.
    /// A panic is swallowed when the process uses unwinding; aborting panics remain
    /// process-fatal.
    fn on_phase(&self, event: PhaseEvent);

    /// Observe a boundary with transaction context. Defaults to the legacy callback
    /// exactly once, so existing Observer implementations retain their behavior.
    fn on_phase_context(&self, event: PhaseObservation) {
        self.on_phase(event.phase);
    }
}

/// Owned diagnostic for a failed public transaction phase call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionErrorEvent {
    /// Numeric phase (1 through 5).
    pub phase: u8,
    /// Transaction identifier associated with the call.
    pub transaction_id: u64,
    /// Concrete error type name.
    pub error_kind: &'static str,
    /// Display-form error message.
    pub message: String,
    /// Display-form underlying source, when present.
    pub source: Option<String>,
}

/// Summary of a committed host-provided response state transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostStateObservation {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Per-transaction ordinal across host-state events, starting at one.
    pub ordinal: u64,
    /// The committed field and its bounded value summary.
    pub state: HostStateChange,
}

/// Non-sensitive summary for a committed host attachment or response status change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostStateChange {
    /// Response status attached before phase three.
    ResponseStatus { status: u16 },
    /// Response status supplied as part of the initial `Request` value.
    InitialResponseStatus { status: u16 },
    /// Status revised after phase three.
    ResponseStatusUpdated { previous: Option<u16>, status: u16 },
    /// Request body supplied with `Request` when the transaction was created.
    RequestBody { present: bool, byte_len: usize },
    /// Response body supplied with `Request` when the transaction was created.
    InitialResponseBody { present: bool, byte_len: usize },
    /// Response body attached through the direct host attachment API.
    ResponseBody { present: bool, byte_len: usize },
    /// Response body submitted through the body processing preparation API.
    ResponseBodySubmitted { present: bool, byte_len: usize },
}

/// A committed write to a transaction-local custom extension label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionValuesObservation<'a> {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Rule evaluation phase (1–5).
    pub phase: u8,
    /// Matching rule whose custom action performed the write.
    pub rule_id: RuleId,
    /// Exact label key supplied to the action, borrowed during this callback.
    pub name: &'a [u8],
    /// Complete resulting list, borrowed during this callback.
    pub values: &'a [Vec<u8>],
}

/// Typed, bounded summary of one public response-header, response-body, or logging phase invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseCallObservation {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Public phase API that produced this invocation.
    pub phase: PhaseCall,
    /// Invocation ordinal for calls to this phase in this transaction, starting at one.
    pub invocation: u64,
    /// Typed return classification (never includes error text or input bytes).
    pub result: PhaseCallResult,
}

/// Typed summary of one public request-header phase invocation (phases 1 and 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestPhaseCallObservation {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Request phase (1 for headers, 2 for body).
    pub phase: u8,
    /// Invocation ordinal for this phase in this transaction, starting at one.
    pub invocation: u64,
    /// Typed result classification.
    pub result: PhaseCallResult,
}

/// Public typed phase-call entry points reported by [`Observer::on_phase_call`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseCall {
    /// `Transaction::process_response_headers` (phase 3).
    ResponseHeaders,
    /// `Transaction::process_response_body` (phase 4).
    ResponseBody,
    /// `Transaction::process_logging` (phase 5).
    Logging,
}

/// Return classification for a public response-header phase invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseCallResult {
    Continue,
    Deny,
    Redirect,
    RequestBodyRejected,
    ResponseBodyRejected,
    Error(PhaseCallFailure),
}

/// Typed category for errors returned by the response-header phase call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseCallFailure {
    /// A multipart upload filesystem operation failed.
    UploadedFile,
    /// An authorized configured audit write failed.
    ConfiguredAudit,
    RequestBodyUnavailable,
    State,
    Regex,
    InvalidTxSelector,
    InvalidAuditRelevantStatus,
    RequestBodyProcessing,
    Operator,
    OperatorFailure,
    /// A native detection backend failed during evaluation.
    DetectorBackend,
    /// A local geolocation database failed during evaluation.
    Geo,
    Transformation,
    TransformationFailure,
    Variable,
    Action,
    ActionFailure,
    VariableResolution,
    ProcessClock,
    /// Diagnostic destination write failed.
    DebugLog,
}

/// A retained rule message correlated with its transaction and phase.
#[derive(Debug, Clone, Copy)]
pub struct MessageObservation<'a> {
    /// Existing process-local transaction token.
    pub transaction_id: u64,
    /// Rule evaluation phase (1–5).
    pub phase: u8,
    /// Stable zero-based position in the transaction's retained message list.
    pub occurrence: usize,
    /// Effective decision attributable to this retained record.
    pub decision: RuleMessageDecision,
    /// Status requested by an effective deny action, if any.
    pub status: Option<u16>,
    /// The exact retained record; duplicate message text remains distinguishable.
    pub message: &'a RuleMessage,
}

/// Borrowed original bytes retained for an ordinary message occurrence.
/// `None` means unavailable/absent; `Some(&[])` is an explicitly empty value.
#[derive(Debug, Clone, Copy)]
pub struct MessageByteMetadata<'a> {
    message: Option<&'a [u8]>,
    logdata: Option<&'a [u8]>,
    tags: Option<&'a [Vec<u8>]>,
}

impl<'a> MessageByteMetadata<'a> {
    /// Original expanded message bytes, if available.
    pub fn message_bytes(self) -> Option<&'a [u8]> {
        self.message
    }
    /// Original expanded logdata bytes, if available.
    pub fn logdata_bytes(self) -> Option<&'a [u8]> {
        self.logdata
    }
    /// Ordered original expanded tag bytes, if available.
    pub fn tag_bytes(self) -> Option<&'a [Vec<u8>]> {
        self.tags
    }

    /// Render the measured native ordinary error-log `[msg "…"]` field from
    /// the original expanded message bytes. Returns `None` when the message
    /// was unavailable; an explicitly empty message renders as `[msg ""]`.
    /// Controls and non-ASCII bytes use native `\\xNN` escaping; printable
    /// quotes and backslashes remain literal in this field. This allocates
    /// only when explicitly requested.
    pub fn rendered_message_field(self) -> Option<Vec<u8>> {
        self.message
            .map(|bytes| render_native_log_field(b"msg", bytes, false))
    }

    /// Render the measured native ordinary error-log `[data "…"]` field.
    /// Native output limits the data value to 200 bytes and appends its
    /// omitted-byte count; unavailable and empty data remain distinct. This
    /// renders only the field and does not claim whole-line parity.
    pub fn rendered_data_field(self) -> Option<Vec<u8>> {
        self.logdata.map(|bytes| {
            let mut value = Vec::new();
            let visible = bytes.len().min(200);
            value.extend_from_slice(&bytes[..visible]);
            if bytes.len() > visible {
                value.extend_from_slice(
                    format!(" ({} characters omitted)", bytes.len() - visible).as_bytes(),
                );
            }
            render_native_log_field(b"data", &value, true)
        })
    }
}

fn render_native_log_field(name: &[u8], value: &[u8], escape_special: bool) -> Vec<u8> {
    let mut output = Vec::with_capacity(name.len() + value.len() + 4);
    output.push(b'[');
    output.extend_from_slice(name);
    output.extend_from_slice(b" \"");
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &byte in value {
        if !(32..=126).contains(&byte) || (escape_special && (byte == b'"' || byte == b'\\')) {
            output.extend_from_slice(b"\\x");
            output.push(HEX[(byte >> 4) as usize]);
            output.push(HEX[(byte & 0x0f) as usize]);
        } else {
            output.push(byte);
        }
    }
    output.extend_from_slice(b"\"]");
    output
}

#[cfg(test)]
mod native_log_field_tests {
    use super::render_native_log_field;

    #[test]
    fn escapes_quotes_backslashes_controls_and_non_ascii_bytes() {
        assert_eq!(
            render_native_log_field(b"msg", b"a\"\\\n\xff", false),
            br#"[msg "a"\\x0a\xff"]"#
        );
        assert_eq!(
            render_native_log_field(b"data", b"a\"\\\n\xff", true),
            br#"[data "a\x22\x5c\x0a\xff"]"#
        );
    }

    #[test]
    fn truncates_data_by_native_byte_limit_before_escaping() {
        let mut value = vec![b'a'; 201];
        value[199] = b'"';
        let metadata = super::MessageByteMetadata {
            message: None,
            logdata: Some(&value),
            tags: None,
        };
        let rendered = metadata.rendered_data_field().unwrap();
        assert!(rendered.starts_with(b"[data \""));
        assert!(rendered.ends_with(br#"\x22 (1 characters omitted)"]"#));
        assert!(rendered[7..206].iter().all(|&byte| byte == b'a'));
    }
}

/// A measured host-facing warning delivery for an effective non-disruptive rule
/// ordered logging actions. The current public mapping emits this event only when the callback
/// delivery has a corresponding retained message; a retained message alone does not
/// imply delivery. Disruptive rule logging is represented by the transaction
/// intervention rather than this warning callback. Fields are borrowed only during
/// the synchronous callback.
#[derive(Debug, Clone, Copy)]
pub struct LogDeliveryObservation<'a> {
    /// Process-local transaction token.
    pub transaction_id: u64,
    /// Rule evaluation phase (1–5).
    pub phase: u8,
    /// Matched rule identifier, when present.
    pub rule_id: RuleId,
    /// Position in the legacy `messages()` view when it contains this record.
    /// When ordinary delivery does not populate that legacy view (including
    /// standalone positive multiMatch rounds before final log actions), the
    /// position is in `retained_messages()` instead.
    pub occurrence: usize,
    /// Effective outcome of this logged rule.
    pub decision: RuleMessageDecision,
    /// Status requested by an effective deny action, if any.
    pub status: Option<u16>,
    /// Retained record associated with this delivery, if any.
    pub message: &'a RuleMessage,
}

/// Successful ordinary transaction-local TX assignment, reported at its action point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxAssignment<'a> {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Rule evaluation phase (1–5).
    pub phase: u8,
    /// Numeric rule ID, when present.
    pub rule_id: Option<RuleId>,
    /// Normalized, lowercase TX name without its `TX.` prefix.
    pub name: &'a str,
    /// Newly assigned value, borrowed only during callback.
    pub value: &'a [u8],
}

/// A successful literal TX assignment performed immediately by a matched chain member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainTxAssignment<'a> {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Evaluation phase (1–5).
    pub phase: u8,
    /// Top-level rule that owns the chain.
    pub rule_id: Option<RuleId>,
    /// Zero-based source position of the member (starter is zero).
    pub member_position: usize,
    /// Normalized lowercase TX name without prefix.
    pub name: &'a str,
    /// Actual assigned value as bytes, borrowed during this callback only.
    pub value: &'a [u8],
}

/// Effective ordinary transaction-local TX deletion, reported at its action point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TxDeletion<'a> {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// Rule evaluation phase (1–5).
    pub phase: u8,
    /// Numeric rule ID, when present.
    pub rule_id: Option<RuleId>,
    /// Normalized, lowercase TX name without its `TX.` prefix.
    pub name: &'a str,
}

/// Rule result annotated with a process-local transaction token and evaluation phase.
///
/// The token correlates callbacks from one transaction, including when transactions
/// interleave on a shared observer. It is not stable across processes or runs and is
/// unrelated to request data. Rule observations cover ordinary evaluated rules in
/// phases 1–5 (including `SecAction`); chains are represented by their top-level rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleObservation {
    /// Stable for this transaction; distinct among transactions in this process.
    pub transaction_id: u64,
    /// ModSecurity phase in which the rule was evaluated (1–5).
    pub phase: u8,
    /// Existing rule result payload.
    pub rule: RuleEvent,
}

/// Attribution for a typed custom Action failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionFailureObservation {
    /// Process-local transaction token.
    pub transaction_id: u64,
    /// Rule evaluation phase (1–5).
    pub phase: u8,
    /// Top-level ordinary rule whose custom action failed.
    pub rule_id: RuleId,
}

/// A matched redirect action associated with its source rule and transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedirectObservation<'a> {
    /// Process-local transaction correlation token.
    pub transaction_id: u64,
    /// ModSecurity phase in which the source rule matched.
    pub phase: u8,
    /// Source rule identifier.
    pub rule_id: RuleId,
    /// Selected HTTP status (302 when no status action is specified).
    pub status: u16,
    /// Destination returned as inert host data, borrowed only during the callback.
    pub path: &'a str,
}

/// Result of evaluating one ordinary rule. Short-circuited rules produce no event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleEvent {
    /// SecRule identifier.
    pub rule_id: RuleId,
    /// Whether all conditions of this rule matched.
    pub matched: bool,
    /// Status code when this matching rule denied the transaction.
    pub intervention: Option<u16>,
}

/// Actual facts from one ordinary scalar method string-equality candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodStreqObservation<'a> {
    pub transaction_id: u64,
    pub phase: u8,
    pub rule_id: RuleId,
    /// Original request method bytes, before transformations.
    pub input: &'a [u8],
    /// Candidate bytes actually passed to `@streq` after transformations.
    pub candidate: &'a [u8],
    /// Expanded operand actually passed to the operator.
    pub operand: &'a [u8],
    pub matched: bool,
    pub effective_match: bool,
}

/// Boundary state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseBoundary {
    Started,
    Finished,
}

/// Publicly observable result summary for a phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseResult {
    Continue,
    Intervene,
    Error,
}

/// Rule engine behavior selected by SecRuleEngine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEngineMode {
    /// Evaluate rules and apply disruptive actions.
    On,
    /// Skip rule evaluation.
    Off,
    /// Evaluate rules without applying disruptive actions.
    DetectionOnly,
}

/// Whether `SecRuleEngine` was present in the compiled configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEngineModeSetting {
    PropertyNotSet,
    Explicit(RuleEngineMode),
}

/// Audit selection configured by `SecAuditEngine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditEngineMode {
    On,
    Off,
    RelevantOnly,
}

/// Supported audit destination routing mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditLogType {
    Serial,
    Concurrent,
}

/// Audit record representation selected by `SecAuditLogFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditLogFormat {
    Native,
    Json,
}

/// Immutable configured audit destination metadata. Paths are never opened by the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditDestination {
    pub log_type: AuditLogType,
    pub format: AuditLogFormat,
    pub path: String,
}

/// Caller-controlled destination for an already-produced audit record.
pub trait AuditSink {
    type Error;
    fn write_record(
        &mut self,
        destination: &AuditDestination,
        record: &[u8],
    ) -> Result<(), Self::Error>;
}

/// Synchronous host consumer for selected, finalized audit facts.
/// The view is borrowed only for the duration of the call; retain copies explicitly if needed.
pub trait AuditFactsSink {
    type Error;
    fn write_facts(
        &mut self,
        destination: &AuditDestination,
        facts: &FinalizedAuditRecord<'_>,
    ) -> Result<(), Self::Error>;
}

/// Effective source-member templates for RULE metadata in chain TX actions.
/// Unlike completed-chain messages, these inherit from the nearest ancestor.
#[derive(Debug, Clone)]
struct ChainMemberMetadata {
    message: Option<String>,
    logdata: Option<String>,
}

/// Condition stored in the immutable executable rule representation.
#[derive(Debug, Clone)]
enum RuleCondition {
    Always,
    /// Every member of an explicit chain must match before its actions run.
    All(Vec<RuleCondition>),
    /// One chain member predicate with its independent transform policy.
    ChainMember {
        condition: Box<RuleCondition>,
        transformations: Vec<crate::transformations::PreparedTransformation>,
        multi_match: bool,
        actions: Vec<RuleAction>,
        rule_id: RuleId,
        metadata: ChainMemberMetadata,
    },
    /// Apply an operator to every value resolved from request selectors.
    RequestVariables {
        selectors: Vec<String>,
        /// Selector positions contributed by startup target-addition directives.
        updated_target_indices: Vec<usize>,
        /// ByMsg-added ordinary ARGS_GET targets report the selected physical key.
        msg_physical_identity_indices: Vec<usize>,
        custom_variables: Vec<Option<std::sync::Arc<dyn Variable>>>,
        custom_exclusions: Vec<Vec<Vec<u8>>>,
        geo_selectors: Vec<Option<geo_selector::GeoSelector>>,
        compiled_targets: Option<target_list::Compiled>,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    Marker {
        name: String,
    },
    /// Apply a supported byte or numeric operator to the request method.
    /// Compare the scalar TX collection cardinality.
    TxCount {
        name: String,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
        transformations: Vec<crate::transformations::PreparedTransformation>,
    },
    /// Compare the number of members in a whole request collection (`&ARGS` or
    /// `&REQUEST_HEADERS`) without changing ordinary collection evaluation.
    RequestCount {
        selector: String,
        custom_provider: Option<std::sync::Arc<dyn crate::Variable>>,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
        transformations: Vec<crate::transformations::PreparedTransformation>,
    },
    /// Apply a byte or numeric operator to a present TX variable value.
    TxValue {
        name: String,
        /// Positive named argument selectors appended by SecRuleUpdateTargetByMsg.
        updated_targets: Vec<String>,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    /// Compare an IP persistent collection scalar selected by `initcol`.
    IpValue {
        name: String,
        /// Optional compiled selector for matching IP collection member names.
        selector: Option<crate::regex::Regex>,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    /// Compare a literal member of the transaction's bound RESOURCE collection.
    ResourceValue {
        name: String,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
    /// Apply an operator to all TX values or to regex-selected keys.
    TxSelected {
        /// None selects the whole collection without invoking a key matcher.
        regex: Option<Result<regex::Regex, String>>,
        /// Literal names removed before operator evaluation and action replay.
        exclusions: Vec<TxExclusion>,
        /// Explicit ordered whole, literal, pattern, or query projections.
        /// Duplicates are retained; an empty list selects nothing.
        targets: Vec<TxProjection>,
        operator: MethodOperator,
        parameter: String,
        negated: bool,
    },
}
#[derive(Debug, Clone)]
pub(crate) enum TxExclusion {
    Literal(String),
    Pattern(Result<regex::Regex, String>),
}

/// Ordered TX or query projection, preserving literal query spelling.
#[derive(Debug, Clone)]
enum TxProjection {
    Whole,
    Pattern(Result<regex::Regex, String>),
    Literal(String),
    Query(String),
}

#[derive(Debug, Clone)]
enum MethodOperator {
    /// A prepared operator and its shared compiled parameter-independent state.
    Custom(std::sync::Arc<dyn extension::Operator>),
    UnconditionalMatch,
    NoMatch,
    /// Lookup in the optional immutable local geolocation database.
    GeoLookup,
    String(StringOperator),
    Numeric(NumericOperator),
    Phrase(phrase::PhraseMatcher),
    ValidateByteRange(crate::validation::ByteRange),
    ValidateUrlEncoding,
    ValidateUtf8Encoding,
    IpMatch(crate::operators::IpMatch),
    DetectSqli,
    DetectXss,
    Regex {
        regex: regex::Regex,
        negated: bool,
        global: bool,
    },
}

/// Transaction-local native allow progression, separate from engine mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AllowScope {
    Phase,
    Request,
    All,
}
impl AllowScope {
    fn parse(argument: Option<&str>) -> Option<Self> {
        match argument {
            None => Some(Self::All),
            Some(value) if value.eq_ignore_ascii_case("phase") => Some(Self::Phase),
            Some(value) if value.eq_ignore_ascii_case("request") => Some(Self::Request),
            _ => None,
        }
    }
}

/// Ordered executable action attached to a compiled rule.
#[derive(Debug, Clone)]
enum RuleAction {
    /// Update the synthetic transaction-local environment.
    SetEnv {
        expression: Vec<u8>,
    },
    Allow(AllowScope),
    /// Continue to the next action and rule.
    Pass,
    /// Invoke a registered caller-defined action.
    Custom {
        action: Arc<dyn extension::Action>,
        argument: Option<String>,
    },
    /// Stop request processing with the configured status.
    Deny {
        status: u16,
    },
    /// Request a host-side redirect to an inert destination.
    Redirect {
        path: String,
        status: u16,
        // Update redirects retain bounded expansion and strict UTF-8 errors.
        expand: bool,
    },
    /// Apply a compiled TX setvar expression after a rule matches.
    SetVar {
        expression: Vec<u8>,
    },
    /// Set a bound IP member's expiry in seconds.
    ExpireVar {
        expression: Vec<u8>,
    },
    /// Export regex match groups into transaction TX variables.
    Capture,
    InitIp {
        key: Vec<u8>,
    },
    /// Bind the transaction to an expanded RESOURCE key after a matching rule.
    InitResource {
        key: Vec<u8>,
    },
    /// Bind RESOURCE to the key selected by the ordinary `setrsc` action.
    SetResourceKey {
        key: Vec<u8>,
    },
    /// Select the transaction's synthetic SESSION identifier.
    SetSessionId {
        id: Vec<u8>,
    },
    /// Set the transaction-local synthetic USERID label.
    SetUserId {
        id: Vec<u8>,
    },
    /// Bind the transaction to the GLOBAL namespace after this rule's actions.
    InitGlobal {
        key: Vec<u8>,
    },
    Skip {
        count: usize,
    },
    SkipAfter {
        marker: String,
    },
    /// Exclude later rules carrying this exact tag in this transaction.
    RemoveByTag {
        tag: String,
    },
    /// Exclude a target or collection member from later rules carrying an exact tag.
    RemoveTargetByTag {
        tag: String,
        target: String,
    },
    /// Exclude a target or collection member from a later rule with this ID.
    RemoveTargetById {
        id: u32,
        target: String,
    },
    /// Override the audit engine policy for this transaction.
    SetAuditEngine(AuditEngineMode),
    /// Override the rule engine mode for this transaction.
    SetRuleEngine(RuleEngineMode),
    /// Add or remove an ordinary audit part in this transaction.
    ModifyAuditPart {
        part: AuditLogPart,
        add: bool,
    },
    /// Override request-body inspection for this transaction.
    SetRequestBodyAccess(request_body::BodyAccess),
    /// Select the URL-encoded request body processor for later phases.
    RequestBodyProcessorUrlEncoded,
    /// Select XML request-body parsing for later request-body phases.
    RequestBodyProcessorXml,
    /// Select the JSON request body processor for later phases.
    RequestBodyProcessorJson,
    /// Native v3.0.17 recognizes this control but constructs a generic no-op action.
    ForceRequestBodyVariable,
    /// Exclude later rules by identifier, inclusive ranges supported.
    RemoveById {
        ids: Vec<u32>,
        ranges: Vec<(u32, u32)>,
    },
}
pub(crate) type RuleIdRemoval = (Vec<u32>, Vec<(u32, u32)>);

/// One immutable executable rule, retaining metadata and ordered semantics.
#[derive(Debug, Clone)]
struct Rule {
    /// Namespace bindings declared by this rule's `xmlns` actions.
    xml_namespaces: std::collections::BTreeMap<String, String>,
    /// Phase-default actions run once after candidate-local declared assignments.
    phase_default_actions: std::ops::Range<usize>,
    condition: RuleCondition,
    actions: Vec<RuleAction>,
    /// Whether this source rule explicitly continues a chain.
    chain: bool,
    /// This source rule was parsed immediately after an explicit chain starter/member.
    continuation_member: bool,
    id: RuleId,
    phase: u8,
    transformations: Vec<crate::transformations::PreparedTransformation>,
    multi_match: bool,
    log: bool,
    delivery_log: bool,
    message: Option<String>,
    /// Runtime event message supplied by action updates; RULE:msg remains declaration metadata.
    action_update_message: Option<String>,
    /// An update redirect ran before a later pass cleared only the intervention.
    canceled_update_redirect: bool,
    logdata: Option<String>,
    assignment_variables: std::collections::BTreeMap<String, std::sync::Arc<dyn Variable>>,
    logdata_variables: std::collections::BTreeMap<String, std::sync::Arc<dyn Variable>>,
    /// Runtime event data supplied by SecRuleUpdateActionById when no
    /// declaration-time logdata is present. This is not RULE:logdata metadata.
    action_update_logdata: Option<String>,
    tags: Vec<String>,
    /// Per-member explicit tag segment sizes for finalized chain tag expansion.
    chain_tag_segment_lengths: Option<Vec<usize>>,
    version: Option<String>,
    revision: Option<String>,
    severity: Option<Severity>,
    /// Severity values contributed to transaction execution state by
    /// SecRuleUpdateActionById, independent of retained event metadata.
    severity_updates: Vec<Severity>,
    /// Default-action severity used for execution state, not RULE metadata.
    default_severity: Option<Severity>,
    accuracy: Option<i32>,
    maturity: Option<i32>,
    audit_logging: Option<bool>,
    inventory_kind: Option<EnrolledRuleKind>,
    inventory_declared_id: Option<RuleId>,
    inventory_chained: bool,
    /// Physical origin attached to this executable group, never resolved by numeric ID.
    message_origin: Option<RuleMessageOrigin>,
}

/// Source statement category for a retained executable enrollment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnrolledRuleKind {
    SecRule,
    SecAction,
}

/// Read-only compiler inventory entry for an executable top-level rule group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnrolledRule {
    pub kind: EnrolledRuleKind,
    /// Declared numeric ID, absent for ID-less SecRule groups.
    pub declared_id: Option<RuleId>,
    /// Effective scheduling phase retained by the compiler.
    pub phase: u8,
    /// True when group was formed from an explicit chain.
    pub chained: bool,
    /// True for an executable chain group starter. Members are represented within this entry.
    pub chain_starter: bool,
    /// Number of source statements in this completed executable chain, including its starter.
    /// Standalone statements report one. This is compiler-retained structural metadata only.
    pub member_count: usize,
}

/// One retained declaration joined to its compiled label and exact source location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnrolledDeclaration<'a> {
    /// Structural enrollment metadata.
    pub enrollment: EnrolledRule,
    /// Final effective compile-time label for this retained top-level group.
    pub label: RuleLabel<'a>,
    /// Physical declaration origin, absent for in-memory input or unavailable source maps.
    pub origin: Option<&'a RuleOrigin>,
}
/// Rule severity, either a supported textual name or its numeric CRS level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Severity {
    Emergency,
    Alert,
    Critical,
    Error,
    Warning,
    Notice,
    Info,
    Debug,
    Numeric(i32),
}

/// Recognized audit log part identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditLogPart {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    Z,
}

/// Host-visible selected audit section backed by facts currently available.
#[derive(Debug, Clone, Copy)]
pub struct AuditLogSection<'a> {
    /// Section identifier in canonical output order (mandatory A and Z included).
    pub part: AuditLogPart,
    /// Ordinary ordered request headers for supported section B.
    pub request_headers: Option<&'a [Header<'a>]>,
    /// Ordinary ordered response headers for supported section F.
    pub response_headers: Option<&'a [Header<'a>]>,
    /// Borrowed request body for selected section C; absent if no body was attached.
    pub request_body: Option<&'a [u8]>,
    /// Borrowed response body for selected section E; absent if no body was attached.
    pub response_body: Option<&'a [u8]>,
    /// Actual request method bytes, when present, for selected section B.
    pub request_method: Option<&'a [u8]>,
    /// Actual request URI bytes, when present, for selected section B.
    pub request_uri: Option<&'a [u8]>,
    /// Actual request protocol bytes, when present, for selected section B.
    pub request_protocol: Option<&'a [u8]>,
    /// Actual response protocol bytes, when present, for selected section F.
    pub response_protocol: Option<&'a [u8]>,
    /// Actual response status, when present, for selected section F.
    pub response_status: Option<u16>,
    /// Rule message metadata for supported section H.
    pub messages: Option<&'a [RuleMessage]>,
    /// Retained expanded logdata entries from any rule phase, parallel to `messages` in H.
    /// `None` denotes omitted logdata; `Some(Vec::new())` denotes supported
    /// empty data. Present only for selected H; borrow each value as bytes via
    /// [`Option::as_deref`]. No text conversion is performed here.
    pub message_logdata_bytes: Option<&'a [Option<Vec<u8>>]>,
    /// Effective ordered producer component values in selected section H.
    /// This is source-configured metadata, not an inferred engine/connector identity.
    pub producer_components: Option<&'a [String]>,
}

/// Engine-owned, finalized view of selected ordinary audit facts.
///
/// This is an in-memory view only: it does not serialize a ModSecurity record,
/// write a file, or route data to an audit sink. References retain the
/// transaction's input lifetimes.
#[derive(Debug, Clone)]
pub struct FinalizedAuditRecord<'a> {
    /// The sections actually selected, in canonical section order.
    pub sections: Vec<AuditLogSection<'a>>,
    /// Whether request-header processing has completed.
    pub request_headers_processed: bool,
    /// Whether response-header processing has completed.
    pub response_headers_processed: bool,
    /// Whether the logging phase has finalized eligibility.
    pub logging_processed: bool,
}

/// Borrowed, occurrence-aligned H message evidence for a finalized audit decision.
/// `selected` distinguishes unselected H from selected H with no messages;
/// optional per-occurrence values distinguish unavailable data from available empty bytes.
#[derive(Debug, Clone, Copy)]
pub struct FinalizedAuditMessages<'a> {
    /// Whether section H was selected.
    pub selected: bool,
    /// Retained display messages, present only when H was selected.
    pub messages: Option<&'a [RuleMessage]>,
    /// Occurrence attribution, parallel to messages.
    pub contexts: Option<&'a [RuleMessageContext]>,
    /// Original expanded message bytes, parallel to messages.
    pub text_bytes: Option<&'a [Option<Vec<u8>>]>,
    /// Original expanded tag bytes, parallel to messages; order and duplicates retained.
    pub tag_bytes: Option<&'a [Option<Vec<Vec<u8>>>]>,
    /// Original expanded logdata bytes, parallel to messages.
    pub logdata_bytes: Option<&'a [Option<Vec<u8>>]>,
}

/// Caller-supplied framing context for the bounded native-text serializer.
/// `transaction_id` is rendered as ASCII and `boundary` must be a nonempty
/// printable ASCII token (no whitespace or delimiter dashes).
///
/// The serializer is opt-in; the host supplies framing values and receives
/// bytes directly. This example emits only the current A/Z subset after an
/// eligible transaction has reached logging finalization:
///
/// ```
/// use modsec::{AuditTextContext, Engine, Request};
///
/// let rules = Engine.load(r#"
/// SecAuditEngine On
/// SecAuditLogType Serial
/// SecAuditLog /synthetic/audit.log
/// SecAuditLogParts AZ
/// SecRuleEngine On
/// SecAction "id:991,phase:1,auditlog,pass"
/// "#).unwrap();
/// let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit")
///     .with_remote_addr(b"192.0.2.1").with_remote_port(b"1234")
///     .with_server_addr(b"192.0.2.2").with_server_port(b"80")
///     .with_unique_id(b"fruit-unique"));
/// tx.process_request_headers().unwrap();
/// tx.process_logging().unwrap();
/// let bytes = tx.serialize_audit_text(AuditTextContext {
///     transaction_id: "fruit-tx-1",
///     boundary: "fruit-boundary",
///     timestamp: "20261216-120000",
/// }).unwrap().expect("eligible audit record");
/// assert!(bytes.windows(4).any(|part| part == b"-A--"));
/// assert!(bytes.ends_with(b"--fruit-boundary-Z--\n"));
/// ```
///
/// This narrow API does not provide complete ModSecurity v3 audit-format
/// compatibility; sections other than A and Z fail explicitly.
#[derive(Debug, Clone, Copy)]
pub struct AuditTextContext<'a> {
    pub transaction_id: &'a str,
    pub boundary: &'a str,
    /// Timestamp in the ordinary audit header's `YYYYMMDD-HHMMSS` form.
    pub timestamp: &'a str,
}

/// Provenance of the civil timestamp supplied to native-shaped audit output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditTimeProvenance {
    /// Sampled by the host clock and projected using the stated UTC offset.
    HostClock,
    /// Fixed synthetic/test instant; not a measured wall-clock reading.
    Synthetic,
}

/// Timestamp inputs for the identity-bound Serial A/Z serializer.
/// `timestamp` is `DD/Mon/YYYY:HH:MM:SS`; `utc_offset_minutes` is east of UTC.
#[derive(Debug, Clone, Copy)]
pub struct AuditSerialContext<'a> {
    pub boundary: &'a str,
    pub timestamp: &'a str,
    pub utc_offset_minutes: i16,
    pub time_provenance: AuditTimeProvenance,
}

/// Failure to serialize a deliberately bounded in-memory audit format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditTextError {
    InvalidContext,
    UnsupportedSection(AuditLogPart),
    IncompleteConnectionFacts,
    MissingTransactionIdentity,
    MissingSectionFacts(AuditLogPart),
    UnsupportedFormatSelection(AuditLogFormat),
}
impl fmt::Display for AuditTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "audit text serialization failed: {self:?}")
    }
}
impl Error for AuditTextError {}

fn audit_timestamp_to_iso(timestamp: &str) -> Option<String> {
    let bytes = timestamp.as_bytes();
    if bytes.len() != 20
        || bytes[2] != b'/'
        || bytes[6] != b'/'
        || bytes[11] != b':'
        || bytes[14] != b':'
        || bytes[17] != b':'
    {
        return None;
    }
    let month = match &bytes[3..6] {
        b"Jan" => b"01",
        b"Feb" => b"02",
        b"Mar" => b"03",
        b"Apr" => b"04",
        b"May" => b"05",
        b"Jun" => b"06",
        b"Jul" => b"07",
        b"Aug" => b"08",
        b"Sep" => b"09",
        b"Oct" => b"10",
        b"Nov" => b"11",
        b"Dec" => b"12",
        _ => return None,
    };
    if !bytes[0..2]
        .iter()
        .chain(&bytes[7..11])
        .chain(&bytes[12..14])
        .chain(&bytes[15..17])
        .chain(&bytes[18..20])
        .all(u8::is_ascii_digit)
    {
        return None;
    }
    let number =
        |range: std::ops::Range<usize>| -> Option<u32> { timestamp.get(range)?.parse().ok() };
    let day = number(0..2)?;
    let year = number(7..11)?;
    let hour = number(12..14)?;
    let minute = number(15..17)?;
    let second = number(18..20)?;
    let month_number = match month {
        b"01" => 1,
        b"02" => 2,
        b"03" => 3,
        b"04" => 4,
        b"05" => 5,
        b"06" => 6,
        b"07" => 7,
        b"08" => 8,
        b"09" => 9,
        b"10" => 10,
        b"11" => 11,
        _ => 12,
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month_number {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if day == 0 || day > days || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    Some(format!(
        "{}{}{}-{}{}{}",
        &timestamp[7..11],
        std::str::from_utf8(month).ok()?,
        &timestamp[0..2],
        &timestamp[12..14],
        &timestamp[15..17],
        &timestamp[18..20]
    ))
}
/// Immutable, shareable compiled ruleset.
#[derive(Debug, Clone)]
pub struct RuleSet {
    pcre_match_limit: u32,
    debug_log: Option<Arc<std::sync::Mutex<std::fs::File>>>,
    debug_log_level: i32,
    debug_observation_level: DebugObservationLevel,
    debug_removed_rules: Vec<evaluate::RemovedRuleDebug>,
    debug_log_path: Option<std::path::PathBuf>,
    rule_origins: std::collections::HashMap<RuleId, RuleOrigin>,
    enrolled_origins: Vec<Option<RuleOrigin>>,
    phase_observer: Option<Arc<dyn Observer>>,
    mode: RuleEngineMode,
    mode_was_configured: bool,
    audit_engine: AuditEngineMode,
    audit_control_active: bool,
    audit_log_parts: Vec<AuditLogPart>,
    audit_log_format: AuditLogFormat,
    audit_log_type: AuditLogType,
    audit_log_prefix: Vec<u8>,
    audit_destination: Option<AuditDestination>,
    audit_storage_dir: Option<String>,
    audit_secondary_path: Option<String>,
    audit_file_mode: u32,
    audit_directory_mode: u32,
    configured_audit: Option<Arc<concurrent_audit::ConfiguredAuditWriter>>,
    configured_audit_diagnostics: Vec<concurrent_audit::ConfiguredAuditDiagnostic>,
    audit_relevant_status: Result<regex::Regex, String>,
    rules: Vec<Rule>,
    collections: collections::CollectionStore,
    resource_collection: collections::ResourceCollection,
    global_collection: collections::GlobalCollection,
    component_signatures: Vec<String>,
    response_body_access: bool,
    response_body_limit: usize,
    response_body_limit_action: request_body::BodyLimitAction,
    response_body_mime_types: Vec<String>,
    response_body_mime_filter_enabled: bool,
    tmp_save_uploaded_files: bool,
    upload_keep_files: bool,
    upload_file_mode: u32,
    upload_dir: std::path::PathBuf,
    request_body_policy: request_body::BodyPolicy,
    request_body_json_depth_limit: usize,
    parse_xml_into_args: request_body::XmlArgsMode,
    xml_external_entity: bool,
    response_body_mime_types_cleared: bool,
    arguments_limit: usize,
    declared_arguments_limit: Option<usize>,
    argument_separator: u8,
    cookie_format: u64,
    web_app_id: String,
    unicode_map: Option<UnicodeMap>,
    geo_database: Option<Arc<GeoDatabase>>,
}

/// Read-only metadata retained by the compiler for one ordinary statement.
/// Templates are raw load-time text; placeholders are not expanded here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleLabel<'a> {
    /// Effective phase selected at load time.
    pub phase: u8,
    /// Effective message template, if retained (including an explicitly empty value).
    pub message: Option<&'a str>,
    /// Effective log-data template, if retained.
    pub logdata: Option<&'a str>,
    /// Effective tags in compiled order, including duplicates.
    pub tags: &'a [String],
    /// Effective version label.
    pub version: Option<&'a str>,
    /// Effective revision label.
    pub revision: Option<&'a str>,
    /// Severity explicitly declared on this rule; absent when omitted.
    pub severity: Option<&'a Severity>,
    /// Effective severity after phase-default inheritance, without erasing
    /// whether the declaration itself was explicit.
    pub effective_severity: Option<&'a Severity>,
    /// Where the effective severity came from.
    pub severity_origin: RuleSeverityOrigin,
    /// Numeric accuracy declaration (absence is distinct from runtime default zero).
    pub accuracy: Option<i32>,
    /// Numeric maturity declaration (absence is distinct from runtime default zero).
    pub maturity: Option<i32>,
}

fn label_for_rule(rule: &Rule) -> RuleLabel<'_> {
    RuleLabel {
        phase: rule.phase,
        message: rule.message.as_deref(),
        logdata: rule.logdata.as_deref(),
        tags: &rule.tags,
        version: rule.version.as_deref(),
        revision: rule.revision.as_deref(),
        severity: rule.severity.as_ref(),
        effective_severity: rule.severity.as_ref().or(rule.default_severity.as_ref()),
        severity_origin: if rule.severity.is_some() {
            RuleSeverityOrigin::Explicit
        } else if rule.default_severity.is_some() {
            RuleSeverityOrigin::PhaseDefault
        } else {
            RuleSeverityOrigin::Absent
        },
        accuracy: rule.accuracy,
        maturity: rule.maturity,
    }
}

/// Provenance of the effective severity on a compiled ordinary rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSeverityOrigin {
    /// Neither a rule severity nor a phase default supplied one.
    Absent,
    /// The rule declared its own severity.
    Explicit,
    /// The rule inherited a severity from its effective phase default.
    PhaseDefault,
}

/// Result of inspecting a compiled identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleLabelLookup<'a> {
    /// No compiled node has this identifier.
    Unknown,
    /// The identifier belongs to a node that is not an ordinary statement.
    Unsupported,
    /// Static metadata from finalized compiled data.
    Rule(RuleLabel<'a>),
}

impl RuleSet {
    /// Return the configured `SecPcreMatchLimit` (default 1000).
    ///
    /// Zero selects the backend default. Nonzero values are propagated to both
    /// eager and macro-expanded expressions. The current safe backend's pattern
    /// option can lower, but cannot raise, its own default match-context ceiling;
    /// this getter reports the requested configuration, not that backend ceiling.
    ///
    /// ```
    /// let rules = modsec::Engine.load("SecPcreMatchLimit 0\n")?;
    /// assert_eq!(rules.pcre_match_limit(), 0);
    /// # Ok::<(), modsec::LoadError>(())
    /// ```
    pub fn pcre_match_limit(&self) -> u32 {
        self.pcre_match_limit
    }

    /// Returns retained top-level executable rule groups after load-time removals.
    /// Markers and chain continuation statements are not separate entries. This
    /// initial inventory covers SecRule and SecAction only; other enrollment
    /// classes are not represented here. Source receipt occurrence joins are
    /// not exposed. The returned iterator borrows the immutable ruleset.
    ///
    /// ```
    /// let rules = modsec::Engine::default().load("SecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass\"").unwrap();
    /// let entries: Vec<_> = rules.enrolled_rules().collect();
    /// assert_eq!(entries[0].kind, modsec::EnrolledRuleKind::SecRule);
    /// assert_eq!(entries[0].declared_id, Some(7));
    /// assert_eq!(entries[0].member_count, 1);
    /// ```
    pub fn enrolled_rules(&self) -> impl Iterator<Item = EnrolledRule> + '_ {
        self.rules.iter().filter_map(|rule| {
            rule.inventory_kind.map(|kind| EnrolledRule {
                kind,
                declared_id: rule.inventory_declared_id,
                phase: rule.phase,
                chained: rule.inventory_chained,
                chain_starter: rule.inventory_chained,
                member_count: match &rule.condition {
                    RuleCondition::All(members) => members.len(),
                    _ => 1,
                },
            })
        })
    }

    /// Returns each retained ordinary declaration joined with its own final label and origin.
    ///
    /// Entries are top-level compiled groups in enrollment order. For a chain, the
    /// origin is the starter declaration and the label is the final group label;
    /// continuation members are not separate entries. In-memory text has no
    /// filesystem origin. No receipt-occurrence identity is provided.
    ///
    /// ```
    /// use modsec::Engine;
    /// let rules = Engine::default().load(r#"SecAction "id:7,phase:1,pass,nolog,msg:'fruit'""#)?;
    /// let declarations: Vec<_> = rules.enrolled_declarations().collect();
    /// assert_eq!(declarations[0].enrollment.declared_id, Some(7));
    /// assert_eq!(declarations[0].label.message, Some("fruit"));
    /// assert_eq!(declarations[0].origin, None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn enrolled_declarations(&self) -> impl Iterator<Item = EnrolledDeclaration<'_>> + '_ {
        self.rules
            .iter()
            .zip(&self.enrolled_origins)
            .filter_map(|(rule, origin)| {
                let kind = rule.inventory_kind?;
                Some(EnrolledDeclaration {
                    enrollment: EnrolledRule {
                        kind,
                        declared_id: rule.inventory_declared_id,
                        phase: rule.phase,
                        chained: rule.inventory_chained,
                        chain_starter: rule.inventory_chained,
                        member_count: match &rule.condition {
                            RuleCondition::All(members) => members.len(),
                            _ => 1,
                        },
                    },
                    label: label_for_rule(rule),
                    origin: origin.as_ref(),
                })
            })
    }

    /// Returns the accepted effective `SecDebugLogLevel` (default `0`).
    ///
    /// The grammar is one or more ASCII decimal digits, including leading zeroes.
    /// Values are retained without clamping in the nonnegative native `int`
    /// domain (`0..=i32::MAX`), not restricted to the conventional levels 0–9.
    /// Values outside that representable domain return a typed load error; native
    /// `atoi` overflow behavior is not a compatibility contract. A destination
    /// is optional: without `SecDebugLog`, the level is retained in memory and
    /// no debug file is opened.
    /// Level zero suppresses ordinary debug records; level four records the
    /// supported phase and rule/message-retention events; level five adds the
    /// transaction's disabled-audit-engine diagnostic when its effective audit
    /// engine mode is `Off`. Levels six through nine retain those supported
    /// events, not the complete native diagnostic stream. Higher levels retain
    /// that same supported subset. This is immutable load-time metadata; reading it
    /// performs no I/O.
    ///
    /// ```
    /// let rules = modsec::Engine::default().load("SecDebugLogLevel 0").unwrap();
    /// assert_eq!(rules.debug_log_level(), 0);
    /// ```
    pub fn debug_log_level(&self) -> i32 {
        self.debug_log_level
    }

    /// Configure the host debug stream after loading, without rewriting rule text.
    ///
    /// Consumes this ruleset; clones and transactions borrowing another ruleset
    /// retain their configuration. Does not open files, change the loaded
    /// `SecDebugLogLevel`, or enable other observer callbacks. Attach a recipient
    /// with `Self::with_phase_observer`. Only the documented level-4/5 subset is
    /// supported; this is not full native level-1-through-9 tracing.
    ///
    /// ```
    /// use modsec::{DebugObservation, DebugObservationLevel, Engine, Observer, PhaseEvent, Request};
    /// #[derive(Debug)] struct FruitTrace;
    /// impl Observer for FruitTrace {
    ///     fn on_phase(&self, _: PhaseEvent) {}
    ///     fn on_debug(&self, event: DebugObservation<'_>) {
    ///         assert_eq!(event.level, 4);
    ///     }
    /// }
    /// let rules = Engine.load("SecRuleEngine On")?
    ///     .with_phase_observer(FruitTrace)
    ///     .with_debug_observation_level(DebugObservationLevel::Execution);
    /// rules.transaction(Request::new("GET")).process_request_headers()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn with_debug_observation_level(mut self, level: DebugObservationLevel) -> Self {
        self.debug_observation_level = level;
        self
    }

    /// Return the host debug threshold, independent of `Self::debug_log_level`.
    pub fn debug_observation_level(&self) -> DebugObservationLevel {
        self.debug_observation_level
    }

    /// Returns the exact accepted `SecDebugLog` path text, if configured.
    /// The borrowed path is retained independently of the writer; this getter
    /// does not open, inspect, or otherwise access the filesystem.
    pub fn debug_log_path(&self) -> Option<&std::path::Path> {
        self.debug_log_path.as_deref()
    }
    /// Read the effective body-processing configuration retained at load time.
    /// Effective values reflect the final directive in source order, including defaults;
    /// `declared_limit` and `declared_no_files_limit` separately indicate whether
    /// their directives appeared. Those provenance fields do not establish that
    /// omitted native defaults have identical effective behavior.
    /// this accessor neither reparses source nor reports transaction-local
    /// processor selections. Runtime choices remain available on `Transaction`.
    ///
    /// ```
    /// use modsec::{Engine, BodyAccess, BodyLimitAction, XmlArgsMode};
    /// let rules = Engine.load("SecRequestBodyLimit 8192\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecParseXmlIntoArgs On\n")?;
    /// assert_eq!(rules.request_body_policy().limit, 8192);
    /// assert_eq!(rules.request_body_policy().access, BodyAccess::On);
    /// assert_eq!(rules.response_body_limit(), 524288);
    /// assert!(rules.response_body_access());
    /// assert_eq!(rules.xml_args_mode(), XmlArgsMode::On);
    /// # Ok::<(), modsec::LoadError>(())
    /// ```
    pub fn request_body_policy(&self) -> request_body::BodyPolicy {
        self.request_body_policy
    }

    /// Effective response body access setting (false when omitted).
    pub fn response_body_access(&self) -> bool {
        self.response_body_access
    }

    /// Effective response body byte limit, including the engine default.
    pub fn response_body_limit(&self) -> usize {
        self.response_body_limit
    }

    /// Effective JSON nesting depth limit, including the engine default.
    pub fn request_body_json_depth_limit(&self) -> usize {
        self.request_body_json_depth_limit
    }

    /// Effective XML argument projection mode, including the default `Off`.
    pub fn xml_args_mode(&self) -> request_body::XmlArgsMode {
        self.parse_xml_into_args
    }

    /// Whether `SecXMLExternalEntity` was configured as `On`.
    ///
    /// This is retained configuration metadata only. External entity resolution is
    /// not implemented; enabling it does not authorize external resource access.
    pub fn xml_external_entity_enabled(&self) -> bool {
        self.xml_external_entity
    }

    /// Return the code page selected by the successfully loaded `SecUnicodeMapFile`, if any.
    ///
    /// This reports configuration metadata only; it does not expose the mapping file
    /// path or table, and does not alter transformations. In-memory configuration
    /// without a mapping reports `None`.
    ///
    /// ```
    /// use modsec::Engine;
    /// let rules = Engine.load("SecRuleEngine On\n")?;
    /// assert_eq!(rules.unicode_map_code_page(), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn unicode_map_code_page(&self) -> Option<u32> {
        self.unicode_map.as_ref().map(UnicodeMap::code_page)
    }

    /// Inspect the finalized static labels for an ordinary compiled statement.
    ///
    /// This returns raw templates, not runtime-expanded message or log data. It
    /// neither samples a clock nor recompiles rules. Non-ordinary nodes (for
    /// example markers) are reported as [`RuleLabelLookup::Unsupported`].
    ///
    /// ```
    /// use modsec::{Engine, RuleLabelLookup, RuleSeverityOrigin};
    /// let rules = Engine.load(r#"SecRule REQUEST_METHOD "@streq GET" "id:7,phase:1,pass,msg:'fruit %{REQUEST_METHOD}',tag:pear,tag:apple""#)?;
    /// match rules.rule_label(7) {
    ///     RuleLabelLookup::Rule(label) => {
    ///         assert_eq!(label.message, Some("fruit %{REQUEST_METHOD}"));
    ///         assert_eq!(label.tags, ["pear", "apple"]);
    ///     }
    ///     other => panic!("unexpected lookup: {other:?}"),
    /// }
    /// assert_eq!(rules.rule_label(8), RuleLabelLookup::Unknown);
    /// if let RuleLabelLookup::Rule(label) = rules.rule_label(7) {
    ///     assert_eq!(label.severity_origin, RuleSeverityOrigin::Absent);
    ///     assert_eq!(label.severity, None);
    ///     assert_eq!(label.accuracy, None);
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn rule_label(&self, id: RuleId) -> RuleLabelLookup<'_> {
        let Some(rule) = self.rules.iter().find(|rule| rule.id == id) else {
            return RuleLabelLookup::Unknown;
        };
        if matches!(rule.condition, RuleCondition::Marker { .. }) {
            return RuleLabelLookup::Unsupported;
        }
        RuleLabelLookup::Rule(label_for_rule(rule))
    }

    /// Return a new immutable ruleset sharing an explicitly selected host GLOBAL namespace.
    ///
    /// This is opt-in: ordinary independent loads have isolated GLOBAL state.
    /// Transactions created before this call retain their original binding; new
    /// transactions from the returned ruleset use `state`. The unrelated
    /// `CollectionStore` exposed by [`RuleSet::collections`] remains separate.
    pub fn with_global_state(mut self, state: &collections::GlobalCollection) -> Self {
        self.global_collection = state.clone();
        self
    }

    /// Select explicit host-owned RESOURCE state for this immutable ruleset.
    ///
    /// Independent loads remain isolated unless given clones of the same handle.
    /// Existing transactions retain their original ruleset and store selection.
    /// Legacy collection access, IP and GLOBAL are not redirected.
    ///
    /// ```
    /// use modsec::{collections::ResourceCollection, Engine, Request};
    /// let state = ResourceCollection::new();
    /// let first = Engine.load("SecRuleEngine On\n")?.with_resource_state(&state);
    /// let second = Engine.load("SecRuleEngine On\n")?.with_resource_state(&state);
    /// first.transaction(Request::new("GET")).bind_resource("fruit")?
    ///     .set("label", b"apple".as_slice())?;
    /// assert_eq!(second.transaction(Request::new("GET")).bind_resource("fruit")?
    ///     .get("label")?.as_deref(), Some(b"apple".as_slice()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn with_resource_state(mut self, state: &collections::ResourceCollection) -> Self {
        self.resource_collection = state.clone();
        self
    }

    /// Configuration provenance, distinct from effective DetectionOnly fallback.
    /// Omission reports `PropertyNotSet`; it does not change the effective fallback.
    pub fn rule_engine_mode_setting(&self) -> RuleEngineModeSetting {
        if self.mode_was_configured {
            RuleEngineModeSetting::Explicit(self.mode)
        } else {
            RuleEngineModeSetting::PropertyNotSet
        }
    }

    /// Return the declaration location for a uniquely numbered rule loaded from files.
    /// Rules loaded from in-memory text have no fabricated filesystem location.
    ///
    /// ```
    /// use modsec::Engine;
    /// let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7,phase:1,pass\"")?;
    /// assert_eq!(rules.rule_origin(7), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn rule_origin(&self, id: RuleId) -> Option<&RuleOrigin> {
        self.rule_origins.get(&id)
    }

    /// Register a synchronous, stateful observer for request-header boundaries.
    /// The observer is shared only by transactions using this ruleset; use interior
    /// synchronization for captured state. It receives no request contents.
    pub fn with_phase_observer<O: Observer + 'static>(mut self, observer: O) -> Self {
        self.phase_observer = Some(Arc::new(observer));
        self
    }

    /// Selected audit destination; metadata only, never opened by the engine.
    pub fn audit_destination(&self) -> Option<&AuditDestination> {
        self.audit_destination.as_ref()
    }

    /// Effective `SecAuditLogStorageDir` label, or `None` when omitted.
    ///
    /// This is retained configuration metadata, not filesystem authorization.
    /// The engine never opens this path. Hosts must explicitly create and own
    /// their storage adapter; native automatic persistence remains unsupported.
    pub fn audit_storage_dir(&self) -> Option<&str> {
        self.audit_storage_dir.as_deref()
    }

    /// Effective audit serialization format, including when no destination is configured.
    pub fn audit_log_format(&self) -> AuditLogFormat {
        self.audit_log_format
    }
    /// Return the configured `SecWebAppId` label (empty when omitted).
    pub fn web_app_id(&self) -> &str {
        &self.web_app_id
    }
    /// Return the effective SecCookieFormat value (0 by default).
    pub fn cookie_format(&self) -> u64 {
        self.cookie_format
    }
    /// Return effective `SecComponentSignature` values in source order.
    ///
    /// Repeated declarations are retained rather than collapsed, so callers
    /// can observe the complete effective ordered configuration.
    pub fn component_signatures(&self) -> &[String] {
        &self.component_signatures
    }
    /// Effective maximum number of arguments parsed from a URI query.
    pub fn arguments_limit(&self) -> usize {
        self.arguments_limit
    }
    /// Return the last explicitly declared `SecArgumentsLimit`, if any.
    ///
    /// This reports source configuration only; [`Self::arguments_limit`] is
    /// the effective cap and retains the engine's existing default policy.
    /// Repeated directives are applied in order, so this is the final value.
    ///
    /// ```
    /// use modsec::Engine;
    /// let omitted = Engine.load("SecRuleEngine On\n")?;
    /// assert_eq!(omitted.declared_arguments_limit(), None);
    /// let explicit = Engine.load("SecArgumentsLimit 1000\n")?;
    /// assert_eq!(explicit.declared_arguments_limit(), Some(1000));
    /// assert_eq!(explicit.arguments_limit(), 1000);
    /// # Ok::<(), modsec::LoadError>(())
    /// ```
    pub fn declared_arguments_limit(&self) -> Option<usize> {
        self.declared_arguments_limit
    }
    /// Effective byte used to separate automatically parsed URI query arguments.
    pub fn argument_separator(&self) -> u8 {
        self.argument_separator
    }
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
        let mut state = state::TransactionState::default();
        state.set_web_app_id(self.web_app_id.as_bytes());
        state.record_urlencoded_error(fields::query_urlencoded_error(
            request.uri(),
            self.argument_separator,
        ));
        state.geo_database = self.geo_database.clone();
        let mut transaction = Transaction {
            ruleset: self,
            mode: self.mode,
            request,
            generated_unique_id: None,
            configured_audit_started: self
                .configured_audit
                .as_ref()
                .map(|_| std::time::SystemTime::now()),
            configured_audit_delivered: false,
            configured_audit_attempted: false,
            configured_audit_runtime_diagnostics: Vec::new(),
            configured_audit_identity_failure: None,
            observer_transaction_id: NEXT_OBSERVER_TRANSACTION_ID.fetch_add(1, Ordering::Relaxed),
            transaction_errors: Vec::new(),
            host_state_event_count: 0,
            processed: false,
            replay_request_headers_after_logging: false,
            connection_processed: false,
            request_headers_intervened: false,
            body_processed: false,
            request_body_decision: None,
            request_body_submission_error: false,
            request_body_submitted: false,
            response_headers_processed: false,
            response_headers_call_count: 0,
            request_headers_call_count: 0,
            request_body_call_count: 0,
            response_body_processed: false,
            response_body_call_count: 0,
            response_body_phase_entered: false,
            response_body_snapshot: None,
            response_body_projection_selected: false,
            response_body_submitted: false,
            response_body_submission_selected: false,
            logging_processed: false,
            debug_audit_engine_notice_written: false,
            logging_call_count: 0,
            processing_failed: false,
            ip_collection_key: None,
            ip_collection_display_key: None,
            resource_collection_key: None,
            global_collection_key: None,
            state,
            extension_context: crate::ExtensionContext::default(),
            messages: Vec::new(),
            message_contexts: Vec::new(),
            message_logdata_bytes: Vec::new(),
            message_text_bytes: Vec::new(),
            message_tag_bytes: Vec::new(),
            message_match_reasons: Vec::new(),
            removed_rule_tags: Vec::new(),
            removed_rule_ids: Vec::new(),
            removed_targets: Vec::new(),
            request_body_processor: request
                .headers()
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(b"Content-Type"))
                .map(|h| {
                    h.value
                        .split(|b| *b == b';')
                        .next()
                        .unwrap_or_default()
                        .trim_ascii()
                })
                .filter(|v| v.eq_ignore_ascii_case(b"application/x-www-form-urlencoded"))
                .map(|_| "URLENCODED".to_owned())
                .or_else(|| {
                    request
                        .headers()
                        .iter()
                        .find(|h| h.name.eq_ignore_ascii_case(b"Content-Type"))
                        .map(|h| {
                            h.value
                                .split(|b| *b == b';')
                                .next()
                                .unwrap_or_default()
                                .trim_ascii()
                        })
                        .filter(|v| v.eq_ignore_ascii_case(b"multipart/form-data"))
                        .map(|_| "MULTIPART".to_owned())
                })
                .unwrap_or_default(),
            request_body_supports_no_files_limit: request
                .headers()
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(b"Content-Type"))
                .is_some_and(|h| {
                    let mime = h
                        .value
                        .split(|b| *b == b';')
                        .next()
                        .unwrap_or_default()
                        .trim_ascii();
                    mime.eq_ignore_ascii_case(b"application/x-www-form-urlencoded")
                }),
            request_body_arguments: None,
            request_body_argument_origin: None,
            request_body_error: false,
            request_body_error_message: None,
            request_body_processor_error_message: Some(String::new()),
            request_body_part_headers: None,
            request_body_multipart_boundary_quoted: None,
            request_body_multipart_strict_error: None,
            request_body_multipart_invalid_quoting: None,
            request_body_multipart_unmatched_boundary: None,
            request_body_multipart_lf_line: None,
            request_body_multipart_crlf_lf_lines: None,
            uploaded_files: uploaded_files::UploadedFiles::new(self.upload_keep_files),
            upload_extraction_attempted: false,
            request_body_file_sizes: None,
            request_body_file_metadata: None,
            request_body_filename_parameters: None,
            query_arguments: None,
            query_origins: Vec::new(),
            collections: self.collections.clone(),
            audit_decision: None,
            audit_override: None,
            audit_parts: Some(self.audit_log_parts.clone()),
            global_binding: self.global_collection.bind(),
            labels: Vec::new(),
            process_cpu_start: crate::process_clock::process_cpu_seconds(),
        };
        if self.configured_audit.is_some() && request.effective_unique_id().is_none() {
            match EffectiveUniqueId::prepare() {
                Ok(id) => transaction.generated_unique_id = Some(id),
                Err(error) => transaction.configured_audit_identity_failure = Some(error),
            }
        }
        if let Some(body) = transaction.request.request_body() {
            transaction.observe_host_state(HostStateChange::RequestBody {
                present: true,
                byte_len: body.len(),
            });
        }
        if let Some(status) = transaction.request.response_status() {
            transaction.observe_host_state(HostStateChange::InitialResponseStatus { status });
        }
        if let Some(body) = transaction.request.response_body() {
            transaction.observe_host_state(HostStateChange::InitialResponseBody {
                present: true,
                byte_len: body.len(),
            });
        }
        transaction
    }

    /// Create a transaction with an automatically prepared, transaction-owned
    /// correlation label when the request has no effective label. Explicit
    /// request labels (including empty labels) retain precedence. The legacy
    /// raw request getter remains absent for omitted labels.
    pub fn transaction_with_correlation<'r>(
        &self,
        request: Request<'r>,
    ) -> Result<Transaction<'_, 'r>, EffectiveUniqueIdError> {
        let needs_label = request.effective_unique_id().is_none();
        let mut transaction = self.transaction(request);
        if needs_label && transaction.generated_unique_id.is_none() {
            transaction.generated_unique_id = Some(EffectiveUniqueId::prepare()?);
        }
        Ok(transaction)
    }

    /// Access persistent collection state owned by this ruleset instance.
    /// Transactions created from cloned rulesets share this store; independently
    /// loaded rulesets do not. Rule actions do not yet initialize collections.
    pub fn collections(&self) -> &collections::CollectionStore {
        &self.collections
    }
}

/// File and one-based physical line containing a rule declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOrigin {
    path: std::path::PathBuf,
    line: usize,
}

// The native scanner's target-update transition consumes its line ending and
// immediately adjacent empty physical lines without advancing its reported
// location counter. Keep this accounting separate from RuleOrigin, which is
// always physical provenance. `updates` and declaration lines use the
// source-map's combined one-based line index; source identity is the backing
// allocation, not a path (the same path may be loaded more than once).
fn message_origin_line_loss(
    declaration_line: usize,
    updates: &[usize],
    origins: &[sources::SourceLine],
) -> usize {
    let Some(declaration) = declaration_line.checked_sub(1).and_then(|i| origins.get(i)) else {
        return 0;
    };
    updates
        .iter()
        .filter(|line| **line < declaration_line)
        .map(|line| {
            let Some(index) = line.checked_sub(1) else {
                return 0;
            };
            let Some(update) = origins.get(index) else {
                return 0;
            };
            if !std::sync::Arc::ptr_eq(&update.source, &declaration.source) {
                return 0;
            }
            let source = update.source.as_bytes();
            let mut loss = 0;
            let end = update.bytes.end;
            if source.get(end) == Some(&b'\n')
                || (source.get(end) == Some(&b'\r') && source.get(end + 1) == Some(&b'\n'))
            {
                loss += 1;
            } else {
                return 0;
            }
            // Subsequent truly empty lines continue the scanner's whitespace
            // transition. A spaces-only line terminates it before its LF.
            let mut next = index + 1;
            while let Some(blank) = origins.get(next) {
                if !std::sync::Arc::ptr_eq(&blank.source, &update.source)
                    || !blank.text.is_empty()
                    || blank.line != update.line + (next - index)
                {
                    break;
                }
                let ending = blank.bytes.end;
                if source.get(ending) == Some(&b'\n')
                    || (source.get(ending) == Some(&b'\r')
                        && source.get(ending + 1) == Some(&b'\n'))
                {
                    loss += 1;
                } else {
                    break;
                }
                next += 1;
            }
            loss
        })
        .sum()
}

impl RuleOrigin {
    /// Source file path (canonicalized by file loading).
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }
    /// One-based source line.
    pub fn line(&self) -> usize {
        self.line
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
/// One in-memory configuration unit and its diagnostic source path.
#[derive(Debug, Clone)]
pub struct ConfigSource<'a> {
    path: std::path::PathBuf,
    text: &'a str,
}

impl<'a> ConfigSource<'a> {
    /// Create a labeled in-memory configuration unit. The path is not read.
    pub fn new(path: impl AsRef<std::path::Path>, text: &'a str) -> Self {
        Self {
            path: path.as_ref().to_owned(),
            text,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Engine;

fn trim_outer_quotes(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

impl Engine {
    /// Compile an engine-mode unit followed by an ordinary method or labeled
    /// query-argument text rule unit.
    ///
    /// This deliberately narrow composition API accepts `SecRuleEngine` and
    /// ordinary `REQUEST_METHOD` or `ARGS_GET:name` `SecRule` directives in either unit. Other directives
    /// and split/chained rule syntax are rejected, never discarded. If both
    /// units set a mode, the first explicit mode controls the compiled set;
    /// otherwise the second mode (or DetectionOnly default) applies. Rules are
    /// compiled once in unit order and retain their origins.
    /// `load_sources` remains the combined-stream API.
    ///
    /// # Examples
    ///
    /// ```
    /// use modsec::{ConfigSource, Engine, Outcome, Request};
    /// let rules = Engine.load_method_units(
    ///     ConfigSource::new("mode.conf", "SecRuleEngine On\n"),
    ///     ConfigSource::new("fruit.conf", "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:82002,phase:1,deny,status:403,msg:'pear'\"\n"),
    /// )?;
    /// let mut tx = rules.transaction(Request::new("PEAR"));
    /// assert_eq!(tx.process_request_headers()?, Outcome::Deny { status: 403, rule_id: 82002 });
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_method_units(
        &self,
        mode_unit: ConfigSource<'_>,
        method_unit: ConfigSource<'_>,
    ) -> Result<RuleSet, SourceError> {
        self.load_method_sources(&[mode_unit, method_unit])
    }

    /// Compile an ordered collection of labeled units in a bounded rule subset.
    /// Each unit may contain one simple engine mode and ordinary `REQUEST_METHOD`
    /// rules or `ARGS_GET:name` text equality rules. Rules must state `phase:1`.
    /// A single `SecDefaultAction "phase:1,pass,log,..."` may provide `lowercase`
    /// and `trim` transformations to rules across this candidate, including
    /// rules before its declaration. Duplicate defaults and unsupported default
    /// actions/transforms produce source-labeled typed errors. This is a
    /// single immutable compilation, not repeated mutation of a native RulesSet;
    /// it does not merge shared configuration or update an existing ruleset.
    /// The first explicit mode wins; rules compile once in input order and retain origins.
    /// This does not model repeated native RulesSet loads or permit other directives.
    ///
    /// # Examples
    ///
    /// ```
    /// use modsec::{ConfigSource, Engine, Outcome, Request};
    /// let rules = Engine.load_method_sources(&[
    ///     ConfigSource::new("defaults.conf", "SecDefaultAction \"phase:1,pass,log,t:lowercase,t:trim\"\n"),
    ///     ConfigSource::new("method.conf", "SecRule REQUEST_METHOD \"@streq pear\" \"id:82003,phase:1,pass,log,msg:'pear'\"\n"),
    /// ])?;
    /// let mut tx = rules.transaction(Request::new(" PEAR "));
    /// assert_eq!(tx.process_request_headers()?, Outcome::Continue);
    /// assert_eq!(tx.messages().len(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_method_sources(&self, units: &[ConfigSource<'_>]) -> Result<RuleSet, SourceError> {
        fn mode_of(
            text: &str,
            path: &std::path::Path,
            allowed_rules: bool,
            has_default: &mut bool,
        ) -> Result<Option<RuleEngineMode>, SourceError> {
            let mut mode = None;
            for (index, line) in text.lines().enumerate() {
                let s = line.trim();
                if s.is_empty() || s.starts_with('#') {
                    continue;
                }
                let lower = s.to_ascii_lowercase();
                if lower.starts_with("secruleengine") {
                    let fields: Vec<_> = s.split_ascii_whitespace().collect();
                    if fields.len() != 2 || !fields[0].eq_ignore_ascii_case("SecRuleEngine") {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::unsupported(
                                index + 1,
                                "only a simple SecRuleEngine mode is supported in method-unit composition",
                            ),
                        });
                    }
                    let parsed = match fields[1].to_ascii_lowercase().as_str() {
                        "on" => RuleEngineMode::On,
                        "off" => RuleEngineMode::Off,
                        "detectiononly" => RuleEngineMode::DetectionOnly,
                        _ => {
                            return Err(SourceError::RuleAt {
                                path: path.to_owned(),
                                source: LoadError::unsupported(
                                    index + 1,
                                    "unsupported SecRuleEngine mode",
                                ),
                            });
                        }
                    };
                    if mode.replace(parsed).is_some() {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::unsupported(
                                index + 1,
                                "one SecRuleEngine directive per unit is supported",
                            ),
                        });
                    }
                } else if allowed_rules && lower.starts_with("secdefaultaction ") {
                    if std::mem::replace(has_default, true) {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::unsupported(
                                index + 1,
                                "only one phase-1 SecDefaultAction is supported across method-unit composition",
                            ),
                        });
                    }
                    let body = s.get("SecDefaultAction".len()..).unwrap_or("").trim();
                    let default =
                        crate::defaults::lower(body).map_err(|error| SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::new(index + 1, error.to_string()),
                        })?;
                    let supported = default.phase == crate::defaults::Phase::RequestHeaders
                        && default.disruptive == crate::defaults::DisruptiveAction::Pass
                        && default.log
                        && !default.audit_log
                        && default.transformations.iter().all(|name| {
                            matches!(
                                name.as_str(),
                                "lowercase" | "uppercase" | "trim" | "hexEncode"
                            )
                        });
                    if !supported {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::unsupported(
                                index + 1,
                                "method-unit SecDefaultAction supports only phase:1, pass, log, and lowercase/uppercase/trim/hexEncode transformations",
                            ),
                        });
                    }
                } else if allowed_rules && lower.starts_with("secrule ") {
                    let rest = s.get(8..).unwrap_or("");
                    let target = rest.split_ascii_whitespace().next().unwrap_or("");
                    let method_target = target.eq_ignore_ascii_case("REQUEST_METHOD");
                    let arg_target = target
                        .get(..9)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("ARGS_GET:"))
                        && target.len() > 9;
                    if !method_target && !arg_target {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::unsupported(
                                index + 1,
                                "composition accepts only ordinary REQUEST_METHOD or named ARGS_GET rules",
                            ),
                        });
                    }
                    let mut quotes = rest.match_indices('"').map(|(index, _)| index);
                    let action_bounds = quotes.nth(2).zip(quotes.next());
                    let has_chain_action = action_bounds.is_some_and(|(start, end)| {
                        rest[start + 1..end]
                            .split(',')
                            .any(|action| action.trim().eq_ignore_ascii_case("chain"))
                    });
                    if has_chain_action || rest.contains('\\') {
                        return Err(SourceError::RuleAt {
                            path: path.to_owned(),
                            source: LoadError::unsupported(
                                index + 1,
                                "split/chained SecRule syntax is unsupported in method-unit composition",
                            ),
                        });
                    }
                } else {
                    return Err(SourceError::RuleAt {
                        path: path.to_owned(),
                        source: LoadError::unsupported(
                            index + 1,
                            "directive is outside the method-unit composition subset",
                        ),
                    });
                }
            }
            Ok(mode)
        }
        let mut selected_mode = None;
        let mut has_default = false;
        let mut stripped = Vec::with_capacity(units.len());
        for unit in units {
            let mode = mode_of(unit.text, &unit.path, true, &mut has_default)?;
            if selected_mode.is_none() {
                selected_mode = mode;
            }
            let text = unit
                .text
                .lines()
                .map(|line| {
                    if line
                        .trim()
                        .to_ascii_lowercase()
                        .starts_with("secruleengine")
                    {
                        ""
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            stripped.push(text);
        }
        let sources: Vec<_> = units
            .iter()
            .zip(&stripped)
            .map(|(unit, text)| ConfigSource::new(&unit.path, text))
            .collect();
        let mut rules = self.load_sources(&sources)?;
        rules.mode = selected_mode.unwrap_or(RuleEngineMode::DetectionOnly);
        Ok(rules)
    }

    /// Compile method/named-argument rule units while composing their phase-1
    /// default transformation vectors in unit order. Unlike
    /// [`Engine::load_method_sources`], this explicitly permits one supported
    /// default declaration per source unit. The declarations must each be
    /// phase-1 `pass,log` with only `lowercase`, `uppercase`, `trim`, and/or `hexEncode`; repetitions and
    /// order are retained. All other subset and validation rules are unchanged.
    ///
    /// This is an immutable compilation route, not repeated mutation of a
    /// ruleset. The ordinary loader APIs retain their combined-stream duplicate
    /// declaration behavior.
    pub fn load_method_sources_composed(
        &self,
        units: &[ConfigSource<'_>],
    ) -> Result<RuleSet, SourceError> {
        let mut transforms = Vec::new();
        let mut rewritten = Vec::with_capacity(units.len());
        let mut default_origin: Option<std::path::PathBuf> = None;
        let mut default_unit = None;
        let mut default_line = None;
        for unit in units {
            let mut kept = Vec::new();
            let mut unit_has_default = false;
            for (index, line) in unit.text.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.to_ascii_lowercase().starts_with("secdefaultaction") {
                    if std::mem::replace(&mut unit_has_default, true) {
                        return Err(SourceError::RuleAt {
                            path: unit.path.clone(),
                            source: LoadError::unsupported(
                                index + 1,
                                "only one phase-1 SecDefaultAction per composed source unit is supported",
                            ),
                        });
                    }
                    let body = trimmed.get("SecDefaultAction".len()..).unwrap_or("").trim();
                    let default =
                        crate::defaults::lower(body).map_err(|error| SourceError::RuleAt {
                            path: unit.path.clone(),
                            source: LoadError::new(index + 1, error.to_string()),
                        })?;
                    if default.phase != crate::defaults::Phase::RequestHeaders
                        || default.disruptive != crate::defaults::DisruptiveAction::Pass
                        || !default.log
                        || default.audit_log
                        || default.transformations.iter().any(|name| {
                            !matches!(
                                name.as_str(),
                                "lowercase" | "uppercase" | "trim" | "hexEncode"
                            )
                        })
                    {
                        return Err(SourceError::RuleAt {
                            path: unit.path.clone(),
                            source: LoadError::unsupported(
                                index + 1,
                                "composed defaults support only phase:1, pass, log, and lowercase/uppercase/trim/hexEncode transformations",
                            ),
                        });
                    }
                    if default_origin.is_none() {
                        default_origin = Some(unit.path.clone());
                        default_unit = Some(rewritten.len());
                        default_line = Some(index);
                    }
                    transforms.extend(default.transformations);
                    // Retain this physical line so all subsequent parser line
                    // numbers continue to identify the caller's source.
                    kept.push(String::new());
                } else {
                    kept.push(line.to_owned());
                }
            }
            rewritten.push((unit.path.clone(), kept.join("\n")));
        }
        if let Some(origin) = default_origin {
            let mut default = String::from("SecDefaultAction \"phase:1,pass,log");
            for name in transforms {
                default.push_str(",t:");
                default.push_str(&name);
            }
            default.push('\"');
            if let (Some(unit), Some(line)) = (default_unit, default_line) {
                if let Some((_, text)) = rewritten.get_mut(unit) {
                    let mut physical: Vec<_> = text.split('\n').map(str::to_owned).collect();
                    if let Some(slot) = physical.get_mut(line) {
                        *slot = default;
                    }
                    *text = physical.join("\n");
                }
            } else if rewritten.is_empty() {
                rewritten.push((origin, default));
            }
        }
        let sources: Vec<_> = rewritten
            .iter()
            .map(|(path, text)| ConfigSource::new(path, text))
            .collect();
        self.load_method_sources(&sources)
    }
    /// Load several in-memory rule units in order as one compilation.
    ///
    /// Each unit retains its own diagnostic origin, but directives are parsed
    /// in a single combined stream: this is *not* equivalent to repeatedly
    /// loading a mutable ModSecurity `RulesSet`. In particular, setting and
    /// duplicate-ID behavior follows this engine's combined-stream semantics.
    /// This bounded API does not expand `Include`; use [`Engine::load_file`]
    /// for a file tree. The returned ruleset is immutable and shareable.
    ///
    /// ```
    /// use modsec::{ConfigSource, Engine};
    /// let units = [
    ///     ConfigSource::new("fruit-a.conf", "SecRuleEngine On\n"),
    ///     ConfigSource::new("fruit-b.conf", "SecRule REQUEST_METHOD \"@streq POST\" \"id:82001,phase:1,deny,status:403\"\n"),
    /// ];
    /// let rules = Engine.load_sources(&units)?;
    /// # let _ = rules;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_sources(&self, units: &[ConfigSource<'_>]) -> Result<RuleSet, SourceError> {
        self.load_sources_with_config(units, &EngineConfig::default())
    }

    /// Like [`Engine::load_sources`], with the usual synchronous extensions.
    pub fn load_sources_with_config(
        &self,
        units: &[ConfigSource<'_>],
        config: &EngineConfig,
    ) -> Result<RuleSet, SourceError> {
        self.load_sources_internal(units, config, None)
    }

    /// Compile ordinary configuration source units in order, composing their
    /// phase-indexed `SecDefaultAction` transformation lists. Each unit may contain
    /// at most one default per phase, restricted to `phase:1..=5,pass,log` and `t:lowercase`,
    /// `t:uppercase`, `t:trim`, or `t:hexEncode`. The listed transformations
    /// are concatenated in source-unit and declaration order within their phase
    /// and applied to rules without explicit transformations. All other directives and rules
    /// are parsed and compiled normally; this is not a general emulation of
    /// repeated native ruleset loading. Includes are not expanded.
    ///
    /// Ordinary [`Engine::load_sources`] keeps combined-stream semantics,
    /// including duplicate-default errors. This opt-in route only changes the
    /// supported defaults; duplicate rule IDs and all other parser/compiler
    /// behavior remain errors as usual.
    pub fn load_sources_composed(
        &self,
        units: &[ConfigSource<'_>],
    ) -> Result<RuleSet, SourceError> {
        self.load_sources_composed_with_config(units, &EngineConfig::default())
    }

    /// Configured variant of [`Engine::load_sources_composed`].
    pub fn load_sources_composed_with_config(
        &self,
        units: &[ConfigSource<'_>],
        config: &EngineConfig,
    ) -> Result<RuleSet, SourceError> {
        // Defaults are scoped by phase. Merge declarations from distinct
        // physical units only within their own phase, preserving order.
        let mut transforms: [Vec<String>; 6] = std::array::from_fn(|_| Vec::new());
        let mut phases_seen = [false; 6];
        let mut rewritten = Vec::with_capacity(units.len());
        let mut origin = None;
        let mut origin_unit = None;
        let mut origin_line = None;
        for unit in units {
            let source_map = source_map::SourceMap::new(unit.text);
            let logical_lines = source_map.logical_lines();
            let mut kept: Vec<String> = unit.text.lines().map(str::to_owned).collect();
            let mut unit_phases_seen = [false; 6];
            for (logical_index, logical) in logical_lines.iter().enumerate() {
                let index = source_map
                    .position(logical.start_byte())
                    .map_or(0, |p| p.line - 1);
                let line = logical.text();
                if line
                    .trim()
                    .to_ascii_lowercase()
                    .starts_with("secdefaultaction")
                {
                    let body = line
                        .trim()
                        .get("SecDefaultAction".len()..)
                        .unwrap_or("")
                        .trim();
                    let (default, metadata) =
                        crate::defaults::lower_with_metadata(body).map_err(|error| {
                            SourceError::RuleAt {
                                path: unit.path.clone(),
                                source: LoadError::new(index + 1, error.to_string()),
                            }
                        })?;
                    if std::mem::replace(&mut unit_phases_seen[default.phase as usize], true) {
                        return Err(SourceError::RuleAt {
                            path: unit.path.clone(),
                            source: LoadError::unsupported(
                                index + 1,
                                "only one SecDefaultAction per phase per source unit is supported",
                            ),
                        });
                    }
                    if default.disruptive != crate::defaults::DisruptiveAction::Pass
                        || !default.log
                        || default.audit_log
                        || default.status != 403
                        || metadata.message.is_some()
                        || metadata.logdata.is_some()
                        || !metadata.tags.is_empty()
                        || !metadata.setvars.is_empty()
                        || metadata.severity.is_some()
                        || default.transformations.iter().any(|name| {
                            crate::transformations::prepare(name, &config.transformations).is_err()
                        })
                    {
                        return Err(SourceError::RuleAt {
                            path: unit.path.clone(),
                            source: LoadError::unsupported(
                                index + 1,
                                "composed defaults support pass/log and transformations registered with this loader",
                            ),
                        });
                    }
                    if origin.is_none() {
                        origin = Some(unit.path.clone());
                        origin_unit = Some(rewritten.len());
                        origin_line = Some(index);
                    }
                    phases_seen[default.phase as usize] = true;
                    transforms[default.phase as usize].extend(default.transformations);
                    let record_end = logical_lines
                        .get(logical_index + 1)
                        .map_or(unit.text.len(), |next| next.start_byte());
                    let last = source_map
                        .position(record_end.saturating_sub(1))
                        .map_or(index, |p| p.line - 1);
                    for physical in kept.iter_mut().take(last + 1).skip(index) {
                        physical.clear();
                    }
                }
            }
            rewritten.push((unit.path.clone(), kept.join("\n")));
        }
        if let Some(path) = origin {
            let defaults: Vec<_> = transforms
                .iter()
                .enumerate()
                .filter(|(phase, _)| phases_seen[*phase])
                .map(|(phase, ts)| {
                    let mut default = format!("SecDefaultAction \"phase:{phase},pass,log");
                    for transform in ts {
                        default.push_str(",t:");
                        default.push_str(transform);
                    }
                    default.push('\"');
                    default
                })
                .collect();
            if let (Some(unit), Some(line)) = (origin_unit, origin_line) {
                let physical: Vec<_> = rewritten[unit].1.split('\n').map(str::to_owned).collect();
                let mut physical = physical;
                physical.splice(line..=line, defaults);
                rewritten[unit].1 = physical.join("\n");
            } else {
                rewritten.push((path, defaults.join("\n")));
            }
        }
        let sources: Vec<_> = rewritten
            .iter()
            .map(|(path, text)| ConfigSource::new(path, text))
            .collect();
        self.load_sources_internal(&sources, config, None)
    }

    /// Compile sources and return receipts for successful phrase-file reads.
    /// Receipts contain the exact bytes used to compile each matcher, in rule
    /// order; ordinary loading remains unchanged and stores none by default.
    ///
    /// ```
    /// use modsec::{ConfigSource, Engine};
    /// use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    /// let dir = std::env::temp_dir().join(format!("modsec-receipt-{}", SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
    /// fs::create_dir_all(&dir)?;
    /// fs::write(dir.join("labels"), b"amber\n")?;
    /// let source = ConfigSource::new(dir.join("rules.conf"), r#"SecRule REQUEST_METHOD "@pmFromFile labels" "id:99801,phase:1,deny""#);
    /// let (_, receipts) = Engine.load_sources_with_phrase_receipts(&[source])?;
    /// assert_eq!(receipts[0].contents(), b"amber\n");
    /// fs::remove_dir_all(dir)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_sources_with_phrase_receipts(
        &self,
        units: &[ConfigSource<'_>],
    ) -> Result<(RuleSet, Vec<phrase::PhraseResourceReceipt>), SourceError> {
        let mut receipts = Vec::new();
        let rules =
            self.load_sources_internal(units, &EngineConfig::default(), Some(&mut receipts))?;
        Ok((rules, receipts))
    }

    /// Compile sources with the explicit extension registrations and return
    /// receipts for successful phrase-file reads.
    ///
    /// ```
    /// use modsec::{ConfigSource, Engine, EngineConfig};
    /// let config = EngineConfig::new();
    /// let units = [ConfigSource::new("fruit.conf", "SecRuleEngine On\n")];
    /// let (rules, receipts) = Engine.load_sources_with_config_and_phrase_receipts(&units, &config)?;
    /// assert!(receipts.is_empty());
    /// # let _ = rules;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_sources_with_config_and_phrase_receipts(
        &self,
        units: &[ConfigSource<'_>],
        config: &EngineConfig,
    ) -> Result<(RuleSet, Vec<phrase::PhraseResourceReceipt>), SourceError> {
        let mut receipts = Vec::new();
        let rules = self.load_sources_internal(units, config, Some(&mut receipts))?;
        Ok((rules, receipts))
    }

    fn load_sources_internal(
        &self,
        units: &[ConfigSource<'_>],
        config: &EngineConfig,
        receipts: Option<&mut Vec<phrase::PhraseResourceReceipt>>,
    ) -> Result<RuleSet, SourceError> {
        let mut text = String::new();
        let mut lines = Vec::new();
        for unit in units {
            let path = unit.path.clone();
            let backing: Arc<str> = Arc::from(unit.text);
            let mut offset = 0;
            for (index, physical) in unit.text.split_inclusive('\n').enumerate() {
                let line = physical
                    .strip_suffix('\n')
                    .unwrap_or(physical)
                    .strip_suffix('\r')
                    .unwrap_or_else(|| physical.strip_suffix('\n').unwrap_or(physical));
                let start = offset;
                offset += physical.len();
                lines.push(sources::SourceLine {
                    text: line.to_owned(),
                    path: path.clone(),
                    line: index + 1,
                    bytes: start..start + line.len(),
                    source: backing.clone(),
                    memory_reference: true,
                });
                text.push_str(physical);
            }
            if !unit.text.is_empty() && !unit.text.ends_with('\n') {
                text.push('\n');
            }
        }
        self.load_impl(
            &text,
            Some(&lines),
            &config.operators,
            &config.variables,
            &config.actions,
            &config.transformations,
            receipts,
        )
        .map_err(|source| map_expanded_source_error(source, &lines))
    }
    /// Load supported directives; any unknown directive or option is an error.
    ///
    /// `SecDebugLog PATH` creates or opens its destination during loading,
    /// including when `SecDebugLogLevel 0` disables diagnostic output. A failed
    /// destination open returns [`LoadErrorKind::Filesystem`]. Level zero does
    /// not write diagnostic bytes during ordinary transaction processing.
    ///
    /// When `SecRuleEngine` is omitted, rules are evaluated in
    /// [`RuleEngineMode::DetectionOnly`], matching ModSecurity 3.0.17's
    /// public rules-loading behavior. Specify `SecRuleEngine On` to enable
    /// disruptive interventions.
    pub fn load(&self, source: &str) -> Result<RuleSet, LoadError> {
        self.load_impl(
            source,
            None,
            &OperatorRegistry::new(),
            &VariableRegistry::new(),
            &ActionRegistry::new(),
            &TransformationRegistry::new(),
            None,
        )
    }

    /// Load in-memory rules with a caller-supplied local source path.
    ///
    /// The path supplies the origin for relative local resources such as
    /// `SecUnicodeMapFile`; it is not read as a rules file and `Include`
    /// directives are not expanded. Diagnostics retain the source path and
    /// line. Without this method, [`Engine::load`] remains originless.
    ///
    /// ```
    /// use modsec::Engine;
    /// use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    /// let dir = std::env::temp_dir().join(format!("modsec-doc-{}", SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
    /// fs::create_dir_all(&dir)?;
    /// let rules = Engine.load_with_source("SecRuleEngine On\n", dir.join("memory.conf"))?;
    /// let _ = rules;
    /// fs::remove_dir_all(dir)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_with_source(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
    ) -> Result<RuleSet, SourceError> {
        self.load_with_source_and_config(source, path, &EngineConfig::default())
    }

    /// Like [`Engine::load_with_source`], using caller-supplied extension registries.
    pub fn load_with_source_and_config(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
        config: &EngineConfig,
    ) -> Result<RuleSet, SourceError> {
        let path = path.as_ref().to_owned();
        let backing: Arc<str> = Arc::from(source);
        let mut offset = 0;
        let lines = source
            .split_inclusive('\n')
            .enumerate()
            .map(|(index, physical)| {
                let text = physical
                    .strip_suffix('\n')
                    .unwrap_or(physical)
                    .trim_end_matches('\r');
                let start = offset;
                offset += physical.len();
                sources::SourceLine {
                    text: text.to_owned(),
                    path: path.clone(),
                    line: index + 1,
                    bytes: start..start + text.len(),
                    source: backing.clone(),
                    memory_reference: true,
                }
            })
            .collect::<Vec<_>>();
        self.load_impl(
            source,
            Some(&lines),
            &config.operators,
            &config.variables,
            &config.actions,
            &config.transformations,
            None,
        )
        .map_err(|source| SourceError::RuleAt { path, source })
    }

    /// Load caller-provided rules using a local source identity and expand ordinary
    /// `Include` directives relative to each containing source. The root path is
    /// metadata only: its contents are never read from or written to disk. Included
    /// files are read synchronously through the normal bounded file-loading pipeline.
    /// Unlike [`Engine::load`], this explicit method permits those local reads.
    ///
    /// ```
    /// use modsec::Engine;
    /// use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    /// let dir = std::env::temp_dir().join(format!("modsec-memory-include-{}", SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
    /// fs::create_dir_all(&dir)?;
    /// fs::write(dir.join("fruit.conf"), "SecRuleEngine On\n")?;
    /// let rules = Engine.load_with_source_and_includes("Include fruit.conf\n", dir.join("memory.conf"))?;
    /// let _ = rules;
    /// fs::remove_dir_all(dir)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_with_source_and_includes(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
    ) -> Result<RuleSet, SourceError> {
        self.load_with_source_and_includes_and_config(source, path, &EngineConfig::default())
    }

    /// Configured variant of [`Engine::load_with_source_and_includes`].
    pub fn load_with_source_and_includes_and_config(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
        config: &EngineConfig,
    ) -> Result<RuleSet, SourceError> {
        let loaded = sources::load_memory_root(path.as_ref(), source)?;
        let lines = loaded.lines;
        let expanded = lines
            .iter()
            .map(sources::SourceLine::expanded_text)
            .collect::<Vec<_>>()
            .join("\n");
        self.load_impl(
            &expanded,
            Some(&lines),
            &config.operators,
            &config.variables,
            &config.actions,
            &config.transformations,
            None,
        )
        .map_err(|error| map_expanded_source_error(error, &lines))
    }

    /// Load one memory root with local Includes and return only successfully
    /// consumed disk-file read occurrences. The root itself is never opened and
    /// is not represented as a disk receipt. Ordinary loading captures nothing.
    ///
    /// ```
    /// use modsec::Engine;
    /// use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    /// let dir = std::env::temp_dir().join(format!("modsec-memory-receipt-{}", SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
    /// fs::create_dir_all(&dir)?;
    /// fs::write(dir.join("fruit.conf"), "SecRuleEngine On\n")?;
    /// let (rules, reads) = Engine.load_with_source_and_includes_with_receipt("Include fruit.conf\n", dir.join("memory.conf"))?;
    /// assert_eq!(reads.len(), 1);
    /// assert_eq!(reads[0].bytes, b"SecRuleEngine On\n");
    /// fs::remove_dir_all(dir)?;
    /// # let _ = rules;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_with_source_and_includes_with_receipt(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceError> {
        self.load_with_source_and_includes_with_config_and_receipt(
            source,
            path,
            &EngineConfig::default(),
        )
    }

    /// Configured form of [`Engine::load_with_source_and_includes_with_receipt`].
    pub fn load_with_source_and_includes_with_config_and_receipt(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
        config: &EngineConfig,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceError> {
        let loaded = sources::load_memory_root_with_receipt(path.as_ref(), source, true)?;
        let reads = loaded.reads;
        let lines = loaded.lines;
        let expanded = lines
            .iter()
            .map(sources::SourceLine::expanded_text)
            .collect::<Vec<_>>()
            .join("\n");
        let rules = self
            .load_impl(
                &expanded,
                Some(&lines),
                &config.operators,
                &config.variables,
                &config.actions,
                &config.transformations,
                None,
            )
            .map_err(|error| map_expanded_source_error(error, &lines))?;
        Ok((rules, reads))
    }

    /// Load a memory root with opt-in containing-Include diagnostics and optional receipts.
    /// The source identity is metadata; it is not opened as a root file.
    ///
    /// ```
    /// use modsec::{Engine, EngineConfig};
    /// let (_, reads) = Engine.load_with_source_and_includes_with_diagnostics(
    ///     "# apple\n", "apple.conf", &EngineConfig::default(), true,
    /// )?;
    /// assert!(reads.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_with_source_and_includes_with_diagnostics(
        &self,
        source: &str,
        path: impl AsRef<std::path::Path>,
        config: &EngineConfig,
        capture: bool,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceFailure> {
        let loaded =
            sources::load_memory_root_with_receipt_diagnostic(path.as_ref(), source, capture)?;
        let reads = loaded.reads;
        let lines = loaded.lines;
        let expanded = lines
            .iter()
            .map(sources::SourceLine::expanded_text)
            .collect::<Vec<_>>()
            .join("\n");
        let rules = self
            .load_impl(
                &expanded,
                Some(&lines),
                &config.operators,
                &config.variables,
                &config.actions,
                &config.transformations,
                None,
            )
            .map_err(|error| map_expanded_source_error(error, &lines))?;
        Ok((rules, reads))
    }

    /// Compile ordered caller-owned memory roots, expanding each root's ordinary
    /// local `Include` relative to that root's own source path. Root contents are
    /// never opened; only explicitly included children are read. The resulting
    /// roots and children form one ordered rules stream (declarations therefore
    /// have the same combined-stream semantics as a single expanded source).
    ///
    /// ```
    /// use modsec::Engine;
    /// use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    /// let dir = std::env::temp_dir().join(format!("modsec-roots-{}", SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
    /// fs::create_dir_all(&dir)?;
    /// fs::create_dir_all(dir.join("a"))?;
    /// fs::create_dir_all(dir.join("b"))?;
    /// fs::write(dir.join("a/fruit.conf"), "SecRuleEngine On\n")?;
    /// fs::write(dir.join("b/fruit.conf"), "# second root child\n")?;
    /// let roots = [("Include \"fruit.conf\"\n", dir.join("a/root.conf")),
    ///              ("# pear root\nInclude \"fruit.conf\"\n", dir.join("b/root.conf"))];
    /// let rules = Engine.load_with_sources_and_includes(&roots)?;
    /// let _ = rules;
    /// fs::remove_dir_all(dir)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_with_sources_and_includes(
        &self,
        roots: &[(&str, std::path::PathBuf)],
    ) -> Result<RuleSet, SourceError> {
        self.load_with_sources_and_includes_and_config(roots, &EngineConfig::default())
    }

    /// Configured variant of [`Engine::load_with_sources_and_includes`].
    pub fn load_with_sources_and_includes_and_config(
        &self,
        roots: &[(&str, std::path::PathBuf)],
        config: &EngineConfig,
    ) -> Result<RuleSet, SourceError> {
        let mut lines = Vec::new();
        for (source, path) in roots {
            lines.extend(sources::load_memory_root(path, source)?.lines);
        }
        let expanded = lines
            .iter()
            .map(sources::SourceLine::expanded_text)
            .collect::<Vec<_>>()
            .join("\n");
        self.load_impl(
            &expanded,
            Some(&lines),
            &config.operators,
            &config.variables,
            &config.actions,
            &config.transformations,
            None,
        )
        .map_err(|error| map_expanded_source_error(error, &lines))
    }

    /// Load rules with configured custom variables, resolved synchronously at evaluation time.
    pub fn load_with_variables(
        &self,
        source: &str,
        variables: &VariableRegistry,
    ) -> Result<RuleSet, LoadError> {
        self.load_impl(
            source,
            None,
            &OperatorRegistry::new(),
            variables,
            &ActionRegistry::new(),
            &TransformationRegistry::new(),
            None,
        )
    }

    /// Load using an explicitly configured operator registry. Registered operators
    /// are resolved at compile time and invoked synchronously for each candidate.
    pub fn load_with_operators(
        &self,
        source: &str,
        operators: &OperatorRegistry,
    ) -> Result<RuleSet, LoadError> {
        self.load_impl(
            source,
            None,
            operators,
            &VariableRegistry::new(),
            &ActionRegistry::new(),
            &TransformationRegistry::new(),
            None,
        )
    }

    /// Load rules with explicitly registered synchronous custom actions.
    pub fn load_with_actions(
        &self,
        source: &str,
        actions: &ActionRegistry,
    ) -> Result<RuleSet, LoadError> {
        self.load_impl(
            source,
            None,
            &OperatorRegistry::new(),
            &VariableRegistry::new(),
            actions,
            &TransformationRegistry::new(),
            None,
        )
    }

    /// Load with a reusable configuration. Registries are copied into the
    /// compiled ruleset as immutable shared registrations; configuration is
    /// scoped to this load and does not alter the stateless `Engine` value.
    pub fn load_with_config(
        &self,
        source: &str,
        config: &EngineConfig,
    ) -> Result<RuleSet, LoadError> {
        self.load_impl(
            source,
            None,
            &config.operators,
            &config.variables,
            &config.actions,
            &config.transformations,
            None,
        )
    }

    // Keep the existing registry arguments explicit; the optional receipt
    // sink is a narrow compile-time observation and not persistent Engine state.
    #[allow(clippy::too_many_arguments)]
    fn load_impl(
        &self,
        source: &str,
        origins: Option<&[sources::SourceLine]>,
        operators: &OperatorRegistry,
        variables: &VariableRegistry,
        actions: &ActionRegistry,
        transformations: &TransformationRegistry,
        phrase_receipts: Option<&mut Vec<phrase::PhraseResourceReceipt>>,
    ) -> Result<RuleSet, LoadError> {
        // Continuations are joined before parsing so every directive follows the
        // same generated SecLang statement grammar, regardless of physical layout.
        let source_map = source_map::SourceMap::new(source);
        let mut geo_database = None;
        let mut statements = Vec::new();
        let mut message_origin_updates = Vec::new();
        let mut response_body_access = false;
        let mut response_body_limit = 524_288usize;
        let mut response_body_limit_action = request_body::BodyLimitAction::ProcessPartial;
        let mut response_body_mime_types = Vec::new();
        let mut response_body_mime_filter_enabled = false;
        let mut tmp_save_uploaded_files = false;
        let mut upload_keep_files = false;
        let mut upload_file_mode = 0u32;
        let mut upload_dir = std::path::PathBuf::from("/tmp");
        let mut request_body_access = request_body::BodyAccess::On;
        let mut request_body_limit = 13_107_200usize;
        let mut request_body_no_files_limit = 131_072usize;
        let mut declared_request_body_limit = None;
        let mut declared_request_body_no_files_limit = None;
        let mut request_body_action = request_body::BodyLimitAction::Unspecified;
        let mut request_body_json_depth_limit = 512usize;
        let mut parse_xml_into_args = request_body::XmlArgsMode::Off;
        let mut xml_external_entity = false;
        let mut pcre_match_limit = 1000u32;
        let mut arguments_limit = 1000usize;
        let mut declared_arguments_limit = None;
        let mut argument_separator = b'&';
        let mut response_body_mime_types_cleared = false;
        let mut cookie_format = 0u64;
        let mut web_app_id = String::new();
        let mut debug_log_level = 0i32;
        let mut debug_log_path: Option<std::path::PathBuf> = None;
        let mut unicode_map = None;
        let mut audit_engine = AuditEngineMode::Off;
        // ModSecurity's implicit default differs from its recommended config.
        // The latter explicitly declares ABIJDEFHZ; omission defaults to ABCFHZ.
        let mut audit_log_parts = vec![
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::C,
            AuditLogPart::F,
            AuditLogPart::H,
            AuditLogPart::Z,
        ];
        let mut audit_log_type = AuditLogType::Serial;
        let mut audit_log_format = AuditLogFormat::Native;
        let mut audit_log_prefix = Vec::new();
        let mut audit_log_path: Option<String> = None;
        let mut audit_secondary_path = None;
        let mut audit_file_mode = 0o640;
        let mut audit_directory_mode = 0o750;
        let mut audit_storage_dir = None;
        let mut audit_relevant_status = regex::Regex::new("^(?:5\\d\\d|4\\d\\d)$")
            .map_err(|error| {
                LoadError::configuration(1, format!("invalid default audit status regex: {error}"))
            })
            .map(Ok)?;
        for logical in source_map.component_signature_lines() {
            let original_text = logical.text();
            if original_text
                .split_once(char::is_whitespace)
                .is_some_and(|(name, _)| name.eq_ignore_ascii_case("SecComponentSignature"))
                && logical
                    .has_continuation_before(original_text.find('"').unwrap_or(original_text.len()))
                && statement::parse_component_signature(original_text).is_ok()
            {
                let line = source_map
                    .position(logical.start_byte())
                    .map_or(1, |p| p.line);
                return Err(LoadError::new(
                    line,
                    "SecComponentSignature cannot use physical line continuation",
                ));
            }
            let normalized_text;
            let (keyword, _) = original_text
                .split_once(char::is_whitespace)
                .unwrap_or((original_text, ""));
            let canonical = statement::canonical_directive(keyword);
            let text = if let Some(canonical) = canonical {
                // All accepted canonical spellings are ASCII and have exactly
                // the same byte length as their case variants. Replace only
                // those bytes, retaining the original separator and offsets.
                normalized_text = format!("{canonical}{}", &original_text[keyword.len()..]);
                normalized_text.as_str()
            } else {
                original_text
            };
            let line = source_map
                .position(logical.start_byte())
                .map_or(1, |position| position.line);
            let source_line = origins.and_then(|items| items.get(line.saturating_sub(1)));
            let source_path = source_line.map(|item| item.path.clone());
            if text.is_empty() {
                statements.push(compile::Statement::BlankBoundary);
                continue;
            }
            if text.trim().is_empty() || text.trim_start().starts_with('#') {
                continue;
            }
            if keyword.eq_ignore_ascii_case("SecComponentSignature") {
                let value = statement::parse_component_signature(text).map_err(|cause| {
                    declaration_parse_error(line, text, cause, &source_map, source_line)
                })?;
                if value.is_empty() {
                    return Err(LoadError::new(
                        line,
                        "SecComponentSignature must not be empty",
                    ));
                }
                statements.push(compile::Statement::ComponentSignature {
                    value: value.to_owned(),
                });
                continue;
            }
            if text.trim() == "SecResponseBodyMimeTypesClear" {
                response_body_mime_types.clear();
                response_body_mime_filter_enabled = true;
                response_body_mime_types_cleared = true;
                continue;
            }
            if let Ok(directive) = statement::parse_directive(text) {
                match directive.name {
                    "SecGeoLookupDb" => {
                        let path = directive.body.trim();
                        if path.is_empty()
                            || path
                                .bytes()
                                .any(|b| b.is_ascii_whitespace() || b == b'"' || b == b'\'')
                        {
                            return Err(LoadError::new(
                                line,
                                "SecGeoLookupDb requires one unquoted path",
                            ));
                        }
                        let path = std::path::Path::new(path);
                        let resolved = if path.is_absolute() {
                            path.to_owned()
                        } else {
                            source_path
                                .as_deref()
                                .and_then(std::path::Path::parent)
                                .unwrap_or_else(|| std::path::Path::new("."))
                                .join(path)
                        };
                        geo_database =
                            Some(Arc::new(GeoDatabase::open(&resolved).map_err(|cause| {
                                let mut error = LoadError::new(
                                    line,
                                    format!("{}: {cause}", resolved.display()),
                                );
                                error.kind = LoadErrorKind::Configuration;
                                error.detail_cause = Some(Box::new(LoadDetailCause::Geo(cause)));
                                error
                            })?));
                        continue;
                    }
                    "SecUnicodeMapFile" => {
                        let mut fields = directive.body.split_ascii_whitespace();
                        let path = fields.next().filter(|s| !s.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "invalid SecUnicodeMapFile value")
                        })?;
                        let code_page = fields
                            .next()
                            .and_then(|s| s.parse::<u32>().ok())
                            .filter(|_| fields.next().is_none())
                            .ok_or_else(|| {
                                LoadError::new(line, "invalid SecUnicodeMapFile code page")
                            })?;
                        let source = source_path.as_deref().ok_or_else(|| {
                            LoadError::new(
                                line,
                                "SecUnicodeMapFile requires a file-backed configuration",
                            )
                        })?;
                        unicode_map = Some(
                            UnicodeMap::load_relative_to(path, source, code_page).map_err(|e| {
                                LoadError::new(line, format!("invalid SecUnicodeMapFile: {e}"))
                            })?,
                        );
                        continue;
                    }
                    "SecArgumentSeparator" => {
                        // v3.0.17 only applies this setting when the argument
                        // consists of one token. A trailing token is accepted
                        // by the loader but leaves the prior setting intact.
                        let mut tokens = directive.body.split_ascii_whitespace();
                        let value = tokens.next().unwrap_or("");
                        let value = if (value.starts_with('\'') && value.ends_with('\''))
                            || (value.starts_with('"') && value.ends_with('"'))
                        {
                            &value[1..value.len() - 1]
                        } else {
                            value
                        };
                        let bytes = value.as_bytes();
                        if bytes.len() != 1 || !bytes[0].is_ascii() {
                            return Err(LoadError::new(line, "invalid SecArgumentSeparator value"));
                        }
                        if tokens.next().is_none() {
                            argument_separator = bytes[0];
                        }
                        continue;
                    }
                    "SecArgumentsLimit" => {
                        arguments_limit =
                            directive.body.trim().parse().map_err(|_| {
                                LoadError::new(line, "invalid SecArgumentsLimit value")
                            })?;
                        declared_arguments_limit = Some(arguments_limit);
                        continue;
                    }
                    "SecWebAppId" => {
                        let value = directive.body.trim();
                        let reject = |cause, span: std::ops::Range<usize>| {
                            let mut error = LoadError::new(line, "invalid SecWebAppId value");
                            error.web_app_id_cause = Some(cause);
                            error.diagnostic_range =
                                logical.map_span(span, &source_map).ok().map(Box::new);
                            error
                        };
                        let body_start = directive.body.as_ptr() as usize - text.as_ptr() as usize;
                        let trim_start = directive.body.len() - directive.body.trim_start().len();
                        let operand_start = body_start + trim_start;
                        // v3.0.17's effective WEBAPPID value retains the closing
                        // quote, despite accepting the opening quote as syntax.
                        // Preserve that observed behavior; the opening quote is
                        // not included in the configured value.
                        let value = if value.starts_with('"') {
                            let quoted = value.strip_prefix('"').ok_or_else(|| {
                                reject(WebAppIdError::UnclosedQuote, operand_start..text.len())
                            })?;
                            let end = statement::web_app_id_double_quoted_end(value)
                                .map(|offset| offset - 1)
                                .ok_or_else(|| {
                                    reject(WebAppIdError::UnclosedQuote, text.len()..text.len())
                                })?;
                            // A trailing configuration comment is outside the literal;
                            // a hash within it remains part of the configured bytes.
                            let suffix = quoted[end + 1..].trim();
                            if end == 0 || (!suffix.is_empty() && !suffix.starts_with('#')) {
                                let cause = if end == 0 {
                                    WebAppIdError::EmptyQuotedValue
                                } else {
                                    WebAppIdError::TrailingOperand
                                };
                                let suffix_offset =
                                    quoted[end + 1..].len() - quoted[end + 1..].trim_start().len();
                                let range = if end == 0 {
                                    operand_start..(operand_start + 2).min(text.len())
                                } else {
                                    operand_start + end + 2 + suffix_offset..text.len()
                                };
                                return Err(reject(cause, range));
                            }
                            if directive
                                .separator
                                .as_bytes()
                                .iter()
                                .all(|byte| *byte == b' ')
                                && directive.separator.len() >= 2
                            {
                                &quoted[..end]
                            } else {
                                &quoted[..=end]
                            }
                        } else if value.starts_with('\'') {
                            // The native directive parser treats a matched single-quoted
                            // label as delimited, but an unmatched opening quote as data.
                            // Unlike the double-quoted path, the matched delimiters are
                            // both removed and an empty single-quoted label is valid.
                            if value.len() >= 2 && value.ends_with('\'') {
                                &value[1..value.len() - 1]
                            } else {
                                value
                            }
                        } else if value.is_empty() {
                            return Err(reject(
                                WebAppIdError::EmptyValue,
                                operand_start..operand_start,
                            ));
                        } else {
                            value
                        };
                        let physical_ending = if let Some(origin) = source_line {
                            origin.source.as_bytes().get(origin.bytes.end) == Some(&b'\r')
                                && origin.source.as_bytes().get(origin.bytes.end + 1)
                                    == Some(&b'\n')
                        } else {
                            let physical_end = logical
                                .map_span(0..text.len(), &source_map)
                                .map(|range| range.end.byte)
                                .unwrap_or(text.len());
                            source_map.source().as_bytes().get(physical_end) == Some(&b'\r')
                                && source_map.source().as_bytes().get(physical_end + 1)
                                    == Some(&b'\n')
                        };
                        let value = if !value.starts_with(['"', '\''])
                            && directive.separator == " "
                            && directive.body == value
                            && value.is_ascii()
                            && !value.bytes().any(|byte| byte.is_ascii_whitespace())
                            && physical_ending
                        {
                            // Logical line framing excludes CRLF. This ordinary bare
                            // label's observed physical value includes the CR byte.
                            format!("{value}\r")
                        } else {
                            value.to_owned()
                        };
                        web_app_id = value;
                        continue;
                    }
                    "SecDebugLogLevel" => {
                        let value = directive.body.trim();
                        // Released grammar: [0-9]+, mapped to a native int without
                        // a conventional verbosity cap. Do not accept Rust's `+`.
                        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                            return Err(LoadError::new(line, "invalid SecDebugLogLevel value"));
                        }
                        debug_log_level = value.parse().map_err(|_| {
                            LoadError::new(line, "SecDebugLogLevel exceeds the native int domain")
                        })?;
                        continue;
                    }
                    "SecDebugLog" => {
                        let path = directive.body.trim().trim_matches(['\"', '\'']);
                        if path.is_empty() {
                            return Err(LoadError::new(line, "invalid SecDebugLog path"));
                        }
                        debug_log_path = Some(std::path::PathBuf::from(path));
                        if debug_log_level == 0 {
                            std::fs::OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open(path)
                                .map_err(|error| {
                                    let mut load_error = LoadError::configuration(
                                        line,
                                        format!("cannot open SecDebugLog destination: {error}"),
                                    );
                                    load_error.kind = LoadErrorKind::Filesystem;
                                    load_error
                                })?;
                        }
                        continue;
                    }
                    "SecCookieFormat" => {
                        cookie_format = directive
                            .body
                            .trim()
                            .parse::<u64>()
                            .ok()
                            .filter(|value| *value != 1)
                            .ok_or_else(|| LoadError::new(line, "invalid SecCookieFormat value"))?;
                        continue;
                    }
                    "SecTmpSaveUploadedFiles" => {
                        tmp_save_uploaded_files =
                            if directive.body.trim().eq_ignore_ascii_case("On") {
                                true
                            } else if directive.body.trim().eq_ignore_ascii_case("Off") {
                                false
                            } else {
                                return Err(LoadError::new(
                                    line,
                                    "invalid SecTmpSaveUploadedFiles value",
                                ));
                            };
                        continue;
                    }
                    "SecUploadKeepFiles" => {
                        upload_keep_files = if directive.body.trim().eq_ignore_ascii_case("On") {
                            true
                        } else if directive.body.trim().eq_ignore_ascii_case("Off") {
                            false
                        } else {
                            return Err(LoadError::new(
                                line,
                                "invalid SecUploadKeepFiles value; accepted values are On or Off (RelevantOnly is unsupported)",
                            ));
                        };
                        continue;
                    }
                    "SecUploadDir" => {
                        let operand = directive.body.trim();
                        let path = operand
                            .strip_prefix('"')
                            .and_then(|s| s.strip_suffix('"'))
                            .unwrap_or(operand);
                        if path.is_empty() || path.as_bytes().contains(&0) {
                            return Err(LoadError::new(line, "invalid SecUploadDir value"));
                        }
                        upload_dir = path.into();
                        continue;
                    }
                    "SecUploadFileMode" => {
                        let value = directive.body.trim();
                        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                            return Err(LoadError::new(line, "invalid SecUploadFileMode value"));
                        }
                        upload_file_mode = value.parse::<u32>().map_err(|_| {
                            LoadError::new(
                                line,
                                "SecUploadFileMode exceeds the native uint32 domain",
                            )
                        })?;
                        continue;
                    }
                    "SecRequestBodyAccess" => {
                        request_body_access = if directive.body.trim().eq_ignore_ascii_case("On") {
                            request_body::BodyAccess::On
                        } else if directive.body.trim().eq_ignore_ascii_case("Off") {
                            request_body::BodyAccess::Off
                        } else {
                            return Err(LoadError::new(line, "invalid SecRequestBodyAccess value"));
                        };
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecDisableBackendCompression") => {
                        // v3.0.17 accepts Off as a no-op. Its parser explicitly
                        // rejects On as unsupported, so do not silently enable
                        // a host behavior this engine cannot provide.
                        if directive.body.trim().eq_ignore_ascii_case("Off") {
                            continue;
                        }
                        return Err(LoadError::new(
                            line,
                            "SecDisableBackendCompression is not supported",
                        ));
                    }
                    "SecParseXmlIntoArgs" => {
                        parse_xml_into_args = match directive.body.trim() {
                            "Off" => request_body::XmlArgsMode::Off,
                            "On" => request_body::XmlArgsMode::On,
                            "OnlyArgs" => request_body::XmlArgsMode::OnlyArgs,
                            _ => {
                                return Err(LoadError::new(
                                    line,
                                    "invalid SecParseXmlIntoArgs value",
                                ));
                            }
                        };
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecXMLExternalEntity") => {
                        // The XML body parser does not resolve external entities. Accept
                        // the native configuration switch while retaining that safe default.
                        let value = directive.body.trim();
                        if value.eq_ignore_ascii_case("On") {
                            xml_external_entity = true;
                        } else if value.eq_ignore_ascii_case("Off") {
                            xml_external_entity = false;
                        } else {
                            return Err(LoadError::new(line, "invalid SecXMLExternalEntity value"));
                        }
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecPcreMatchLimit") => {
                        let value = directive.body.trim();
                        // The native scanner admits decimal digits only, not
                        // Rust's optional leading plus or quoted numbers.
                        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                            return Err(LoadError::new(line, "invalid SecPcreMatchLimit value"));
                        }
                        pcre_match_limit = value
                            .parse()
                            .map_err(|_| LoadError::new(line, "invalid SecPcreMatchLimit value"))?;
                        continue;
                    }
                    "SecPcreMatchLimitRecursion" => {
                        directive.body.trim().parse::<u32>().map_err(|_| {
                            LoadError::new(line, "invalid SecPcreMatchLimitRecursion value")
                        })?;
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLogType") => {
                        audit_log_type = match directive.body.trim().to_ascii_lowercase().as_str() {
                            "serial" => AuditLogType::Serial,
                            // v3.0.17 accepts both spellings for the same
                            // parallel audit writer (scanner rule: Parallel|Concurrent).
                            "concurrent" | "parallel" => AuditLogType::Concurrent,
                            _ => {
                                return Err(LoadError::unsupported(
                                    line,
                                    "unsupported SecAuditLogType (supported: Serial, Concurrent)",
                                ));
                            }
                        };
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLogPrefix") => {
                        let operand = directive.body.trim();
                        // The native scanner accepts either a quoted string or
                        // an unquoted operand (including internal whitespace).
                        let prefix = if operand.starts_with('"') {
                            if operand.len() < 2 || !operand.ends_with('"') {
                                return Err(LoadError::new(
                                    line,
                                    "invalid SecAuditLogPrefix value",
                                ));
                            }
                            &operand[1..operand.len() - 1]
                        } else {
                            operand
                        };
                        if prefix.is_empty()
                            || prefix.contains('"')
                            || prefix.contains('\0')
                            || prefix.contains('\n')
                            || prefix.contains('\r')
                        {
                            return Err(LoadError::new(line, "invalid SecAuditLogPrefix value"));
                        }
                        audit_log_prefix = prefix.as_bytes().to_vec();
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLogFormat") => {
                        match directive.body.trim().to_ascii_lowercase().as_str() {
                            "native" => audit_log_format = AuditLogFormat::Native,
                            "json" => audit_log_format = AuditLogFormat::Json,
                            "http" | "xml" => {
                                return Err(LoadError::unsupported(
                                    line,
                                    "SecAuditLogFormat HTTP/XML serialization is not supported",
                                ));
                            }
                            _ => {
                                return Err(LoadError::new(
                                    line,
                                    "invalid SecAuditLogFormat value",
                                ));
                            }
                        }
                        continue;
                    }
                    "SecAuditLogStorageDir" => {
                        // v3.0.17 CONFIG_VALUE_PATH, not an arbitrary string or
                        // a filesystem existence check. Quotes enclose one path;
                        // unquoted spaces are part of that path.
                        let body = directive.body.trim();
                        let path = if let Some(quoted) = body.strip_prefix('"') {
                            let Some(end) = quoted.find('"') else {
                                return Err(LoadError::new(
                                    line,
                                    "unterminated audit storage directory",
                                ));
                            };
                            let tail = quoted[end + 1..].trim_start();
                            if !tail.is_empty() && !tail.starts_with('#') {
                                return Err(LoadError::new(
                                    line,
                                    "trailing audit storage directory operand",
                                ));
                            }
                            &quoted[..end]
                        } else {
                            body.split('#').next().unwrap_or("").trim_end()
                        };
                        if path.is_empty()
                            || !path
                                .bytes()
                                .all(|c| c.is_ascii_alphanumeric() || b"_/.*: \\()-".contains(&c))
                        {
                            return Err(LoadError::new(line, "invalid audit storage directory"));
                        }
                        audit_storage_dir = Some(path.to_owned());
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLogFileMode")
                        || name.eq_ignore_ascii_case("SecAuditLogDirMode") =>
                    {
                        let mode = u32::from_str_radix(directive.body.trim(), 8)
                            .ok()
                            .filter(|mode| *mode <= 0o7777)
                            .ok_or_else(|| LoadError::new(line, "invalid audit permission mode"))?;
                        if name.eq_ignore_ascii_case("SecAuditLogFileMode") {
                            audit_file_mode = mode;
                        } else {
                            audit_directory_mode = mode;
                        }
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLog")
                        || name.eq_ignore_ascii_case("SecAuditLog2") =>
                    {
                        let operand = directive.body.trim();
                        let path = if operand.starts_with('"')
                            && operand.ends_with('"')
                            && operand.len() >= 2
                        {
                            if operand[1..operand.len() - 1].contains('"') {
                                return Err(LoadError::new(
                                    line,
                                    "invalid quoted SecAuditLog destination",
                                ));
                            }
                            operand[1..operand.len() - 1].to_owned()
                        } else {
                            if operand.contains('"') {
                                return Err(LoadError::new(
                                    line,
                                    "invalid quoted SecAuditLog destination",
                                ));
                            }
                            operand.to_owned()
                        };
                        if path.is_empty() || path.contains('\0') {
                            return Err(LoadError::new(line, "invalid SecAuditLog destination"));
                        }
                        if name.eq_ignore_ascii_case("SecAuditLog2") {
                            audit_secondary_path = Some(path);
                        } else {
                            audit_log_path = Some(path);
                        }
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditEngine") => {
                        audit_engine = match directive.body.trim().to_ascii_lowercase().as_str() {
                            "on" => AuditEngineMode::On,
                            "off" => AuditEngineMode::Off,
                            "relevantonly" => AuditEngineMode::RelevantOnly,
                            _ => return Err(LoadError::new(line, "invalid SecAuditEngine value")),
                        };
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLogParts") => {
                        let mut selected = Vec::new();
                        for byte in directive.body.trim().bytes() {
                            let part = match byte {
                                b'A' => AuditLogPart::A,
                                b'B' => AuditLogPart::B,
                                b'C' => AuditLogPart::C,
                                b'D' => AuditLogPart::D,
                                b'E' => AuditLogPart::E,
                                b'F' => AuditLogPart::F,
                                b'G' => AuditLogPart::G,
                                b'H' => AuditLogPart::H,
                                b'I' => AuditLogPart::I,
                                b'J' => AuditLogPart::J,
                                b'K' => AuditLogPart::K,
                                b'Z' => AuditLogPart::Z,
                                _ => {
                                    return Err(LoadError::new(
                                        line,
                                        "invalid SecAuditLogParts value",
                                    ));
                                }
                            };
                            if !selected.contains(&part) {
                                selected.push(part);
                            }
                        }
                        if selected.is_empty() {
                            return Err(LoadError::new(line, "empty SecAuditLogParts value"));
                        }
                        audit_log_parts = selected;
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecTmpDir")
                        || name.eq_ignore_ascii_case("SecDataDir") =>
                    {
                        // v3.0.17 accepts these inert configuration values at
                        // load time; this engine deliberately performs no filesystem work.
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecStatusEngine") => {
                        // The v3.0.17 setting controls optional status telemetry.
                        // This engine does not emit that telemetry.
                        continue;
                    }
                    name if name.eq_ignore_ascii_case("SecAuditLogRelevantStatus") => {
                        // This directive takes a quoted regular expression in
                        // configuration syntax. Compile its operand, not the
                        // quote delimiters retained by the directive parser.
                        let operand = directive.body.trim();
                        let pattern = operand
                            .strip_prefix('"')
                            .and_then(|value| value.strip_suffix('"'))
                            .unwrap_or(operand);
                        audit_relevant_status =
                            regex::Regex::new(pattern).map_err(|error| error.to_string());
                        continue;
                    }
                    "SecRequestBodyLimit" => {
                        request_body_limit =
                            parse_unsigned_decimal(directive.body).map_err(|_| {
                                LoadError::configuration(line, "invalid SecRequestBodyLimit value")
                            })?;
                        declared_request_body_limit = Some(request_body_limit);
                        continue;
                    }
                    "SecRequestBodyNoFilesLimit" => {
                        request_body_no_files_limit = parse_unsigned_decimal(directive.body)
                            .map_err(|_| {
                                LoadError::configuration(
                                    line,
                                    "invalid SecRequestBodyNoFilesLimit value",
                                )
                            })?;
                        declared_request_body_no_files_limit = Some(request_body_no_files_limit);
                        continue;
                    }
                    "SecRequestBodyLimitAction" => {
                        request_body_action =
                            if directive.body.trim().eq_ignore_ascii_case("Reject") {
                                request_body::BodyLimitAction::Reject
                            } else if directive.body.trim().eq_ignore_ascii_case("ProcessPartial") {
                                request_body::BodyLimitAction::ProcessPartial
                            } else {
                                return Err(LoadError::unsupported(
                                    line,
                                    "unsupported SecRequestBodyLimitAction value",
                                ));
                            };
                        continue;
                    }
                    "SecRequestBodyJsonDepthLimit" => {
                        request_body_json_depth_limit =
                            directive.body.trim().parse().map_err(|_| {
                                LoadError::configuration(
                                    line,
                                    "invalid SecRequestBodyJsonDepthLimit value",
                                )
                            })?;
                        continue;
                    }
                    "SecResponseBodyAccess" => {
                        response_body_access = if directive.body.trim().eq_ignore_ascii_case("On") {
                            true
                        } else if directive.body.trim().eq_ignore_ascii_case("Off") {
                            false
                        } else {
                            return Err(LoadError::new(
                                line,
                                "invalid SecResponseBodyAccess value",
                            ));
                        };
                        continue;
                    }
                    "SecResponseBodyLimit" => {
                        response_body_limit =
                            parse_unsigned_decimal(directive.body).map_err(|_| {
                                LoadError::configuration(line, "invalid SecResponseBodyLimit value")
                            })?;
                        continue;
                    }
                    "SecResponseBodyLimitAction" => {
                        response_body_limit_action =
                            if directive.body.trim().eq_ignore_ascii_case("Reject") {
                                request_body::BodyLimitAction::Reject
                            } else if directive.body.trim().eq_ignore_ascii_case("ProcessPartial") {
                                request_body::BodyLimitAction::ProcessPartial
                            } else {
                                return Err(LoadError::unsupported(
                                    line,
                                    "unsupported SecResponseBodyLimitAction value",
                                ));
                            };
                        continue;
                    }
                    "SecResponseBodyMimeTypesClear" => {
                        response_body_mime_types.clear();
                        response_body_mime_filter_enabled = false;
                        response_body_mime_types_cleared = true;
                        continue;
                    }
                    "SecResponseBodyMimeType" => {
                        let value = directive.body.trim().trim_matches(['\'', '"']);
                        if value.is_empty() {
                            return Err(LoadError::new(line, "empty response MIME type list"));
                        }
                        response_body_mime_types
                            .extend(value.split_ascii_whitespace().map(str::to_owned));
                        response_body_mime_filter_enabled = true;
                        continue;
                    }
                    _ => {}
                }
            }
            if let Ok(directive) = statement::parse_directive(text)
                && directive.name == "SecMarker"
            {
                statements.push(compile::Statement::Marker {
                    name: directive.body.trim().trim_matches(['"', '\'']).to_owned(),
                    line,
                });
                continue;
            }
            if statement::parse_directive(text)
                .is_ok_and(|directive| directive.name.eq_ignore_ascii_case("SecComponentSignature"))
            {
                let value = statement::parse_component_signature(text)
                    .map_err(|_| LoadError::new(line, "invalid SecComponentSignature syntax"))?;
                if value.is_empty() {
                    return Err(LoadError::new(
                        line,
                        "SecComponentSignature must not be empty",
                    ));
                }
                statements.push(compile::Statement::ComponentSignature {
                    value: value.to_owned(),
                });
                continue;
            }
            if keyword.eq_ignore_ascii_case("SecRuleUpdateTargetById") {
                let update = statement::parse_target_update(text).map_err(|cause| {
                    declaration_parse_error(line, text, cause, &source_map, source_line)
                })?;
                statements.push(compile::Statement::TargetUpdate {
                    rule_id: update.rule_id,
                    targets: trim_outer_quotes(update.targets).to_owned(),
                    line,
                });
                message_origin_updates.push(line);
                continue;
            }
            if text.trim_start().starts_with("SecRuleUpdateTargetByTag") {
                let update = statement::parse_tag_target_update(text)
                    .map_err(|_| LoadError::new(line, "invalid SecRuleUpdateTargetByTag syntax"))?;
                statements.push(compile::Statement::TagTargetUpdate {
                    tag: update.tag.to_owned(),
                    target: trim_outer_quotes(update.target).to_owned(),
                    line,
                });
                message_origin_updates.push(line);
                continue;
            }
            if text
                .trim_start()
                .get(.."SecRuleUpdateTargetByMsg".len())
                .is_some_and(|keyword| keyword.eq_ignore_ascii_case("SecRuleUpdateTargetByMsg"))
            {
                let update = statement::parse_msg_target_update(text)
                    .map_err(|_| LoadError::new(line, "invalid SecRuleUpdateTargetByMsg syntax"))?;
                statements.push(compile::Statement::MsgTargetUpdate {
                    message: update.message.to_owned(),
                    target: trim_outer_quotes(update.target).to_owned(),
                    line,
                });
                message_origin_updates.push(line);
                continue;
            }
            if text.trim_start().starts_with("SecRuleUpdateActionById") {
                let update = statement::parse_action_update_with_boundary(
                    text,
                    logical.reaches_source_eof(source_map.source()),
                )
                .map_err(|cause| {
                    declaration_parse_error(line, text, cause, &source_map, source_line)
                })?;
                let mut actions = update.actions.trim_matches('"').to_owned();
                if !update.actions.starts_with('"') {
                    actions.push_str(logical.terminal_ending(source_map.source()));
                }
                statements.push(compile::Statement::ActionUpdate {
                    rule_id: update.rule_id,
                    actions,
                    line,
                });
                continue;
            }
            if let Ok(directive) = statement::parse_directive(text)
                && directive.name.eq_ignore_ascii_case("SecRuleEngine")
            {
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
            if let Ok(directive) = statement::parse_directive(text)
                && directive.name.eq_ignore_ascii_case("SecRuleRemoveById")
            {
                statements.push(compile::Statement::RemoveById {
                    operands: directive
                        .body
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_owned(),
                    line,
                });
                continue;
            }
            if let Ok(directive) = statement::parse_directive(text)
                && (directive.name.eq_ignore_ascii_case("SecRuleRemoveByTag")
                    || directive.name.eq_ignore_ascii_case("SecRuleRemoveByMsg"))
            {
                let raw_selector = directive.body.split('#').next().unwrap_or("").trim();
                let selector = if directive.name.eq_ignore_ascii_case("SecRuleRemoveByMsg") {
                    statement::parse_remove_by_msg_selector(text)
                        .map_err(|_| LoadError::new(line, "invalid rule metadata selector"))?
                } else if raw_selector.starts_with('"')
                    && raw_selector.ends_with('"')
                    && raw_selector.len() >= 2
                {
                    &raw_selector[1..raw_selector.len() - 1]
                } else {
                    raw_selector
                };
                if selector.is_empty()
                    || (raw_selector.starts_with('"') != raw_selector.ends_with('"'))
                    || (!raw_selector.starts_with('"') && selector.split_whitespace().count() != 1)
                {
                    return Err(LoadError::new(line, "invalid rule metadata selector"));
                }
                statements.push(compile::Statement::RemoveByMetadata {
                    selector: selector.to_owned(),
                    by_tag: directive.name.eq_ignore_ascii_case("SecRuleRemoveByTag"),
                    line,
                });
                continue;
            }
            let terminal_suffix = |document: &str, end: usize| -> Option<String> {
                let suffix = document.get(end..)?;
                // Literal words belong to the generated terminal-tag envelope.
                // Unmerged source bytes may only be physical EOF framing;
                // otherwise a rejected declaration could be recovered here.
                suffix
                    .bytes()
                    .all(|byte| matches!(byte, b'\r' | b'\n'))
                    .then(|| suffix.to_owned())
            };
            let physical_ending = if let Some(origins) = origins {
                let terminal_line = source_map
                    .position(logical.content_end_byte())
                    .ok()
                    .and_then(|position| origins.get(position.line.saturating_sub(1)));
                terminal_line.and_then(|terminal| {
                    let starts_in_same_file = source_line.is_some_and(|start| {
                        start.path == terminal.path
                            && std::sync::Arc::ptr_eq(&start.source, &terminal.source)
                    });
                    starts_in_same_file
                        .then(|| terminal_suffix(&terminal.source, terminal.bytes.end))
                        .flatten()
                        .map(|mut suffix| {
                            // Include expansion retains an empty origin record for
                            // each directive. Native's terminal scanner observes
                            // that directive's physical line ending after the
                            // included document's own terminal bytes.
                            let terminal_index = source_map
                                .position(logical.content_end_byte())
                                .ok()
                                .map(|position| position.line.saturating_sub(1));
                            if let Some(index) = terminal_index {
                                // Only include directives on this terminal
                                // source's expansion ancestry contribute their
                                // physical ending. Earlier unrelated Include
                                // markers are not containing origins.
                                let mut child_path = terminal.path.as_path();
                                let mut cursor = index;
                                while cursor > 0 {
                                    let marker_index = (0..cursor).rev().find(|&candidate| {
                                        let marker = &origins[candidate];
                                        marker.text.is_empty()
                                            && marker.path != child_path
                                            && origins
                                                .get(candidate + 1)
                                                .is_some_and(|child| child.path == child_path)
                                    });
                                    let Some(marker_index) = marker_index else {
                                        break;
                                    };
                                    let parent = &origins[marker_index];
                                    let end = parent.bytes.end;
                                    let after =
                                        end + usize::from(
                                            parent.source.as_bytes().get(end) == Some(&b'\r'),
                                        ) + usize::from(
                                            parent.source.as_bytes().get(
                                                end + usize::from(
                                                    parent.source.as_bytes().get(end)
                                                        == Some(&b'\r'),
                                                ),
                                            ) == Some(&b'\n'),
                                        );
                                    suffix.push_str(parent.source.get(end..after).unwrap_or(""));
                                    child_path = parent.path.as_path();
                                    cursor = marker_index;
                                }
                            }
                            suffix
                        })
                })
            } else {
                terminal_suffix(source, logical.content_end_byte())
            };
            // Resource predicates can own plain physical text through EOF,
            // not just line endings. Keep this separate from the more restrictive
            // metadata recovery envelope and do not cross expanded file origins.
            let resource_ending = if origins.is_none() {
                source.get(logical.content_end_byte()..)
            } else {
                physical_ending.as_deref()
            };
            // Both declarations use the same native free-text token. Resolve
            // its boundary against physical source, not just this action list:
            // later apostrophes terminate it; apostrophe-free following lines
            // remain operand text and must not become executable statements.
            let numeric_tail = |actions: &str, action_start: usize| {
                let physical_suffix = |offset| {
                    logical
                        .map_span(offset..offset, &source_map)
                        .ok()
                        .and_then(|range| source.get(range.start.byte..))
                };
                if let Some(start) = action_list::bare_numeric_operand(actions)
                    && physical_suffix(action_start + start)
                        .is_some_and(action_list::numeric_apostrophe_boundary)
                {
                    return Err(LoadError::new(
                        line,
                        "unexpected apostrophe after an unquoted numeric metadata operand",
                    ));
                }
                Ok(action_list::terminal_numeric_end(actions).filter(|end| {
                    physical_suffix(action_start + end).is_some_and(|suffix| !suffix.contains('\''))
                }))
            };
            if let Ok(action) = statement::parse_action(text) {
                // Strip exactly the available envelope, retaining literal quotes
                // owned by terminal predicate text rather than trim-matching.
                let closed = action.actions.ends_with('"');
                let payload = &action.actions[1..action.actions.len() - usize::from(closed)];
                let mut action_text = payload.to_owned();
                if let Some(ending) = physical_ending.as_deref()
                    && let Some(recovered) = action_list::recover_terminal_revision(
                        &action_text,
                        &format!(
                            "{}{ending}",
                            if closed {
                                format!("\"{}", &text[text.trim_end_matches([' ', '\t']).len()..])
                            } else {
                                String::new()
                            }
                        ),
                    )
                {
                    action_text = recovered;
                }
                let numeric_tail = numeric_tail(&action_text, action.actions_span.start + 1)?;
                if let Some(end) = numeric_tail {
                    action_text.truncate(end);
                }
                let terminal_message = if (!closed || action_list::parse(&action_text).is_err())
                    && let Some(ending) = physical_ending.as_deref()
                    && let Some((prefix, label)) = action_list::open_message(&action_text)
                {
                    let mut message = label.to_owned();
                    if closed {
                        message.push('"');
                    }
                    message.push_str(ending);
                    let prefix = prefix.to_owned();
                    action_text = prefix;
                    Some(message)
                } else {
                    None
                };
                let recovered = resource_ending.and_then(|ending| {
                    action_list::recover_terminal_resource(
                        &action_text,
                        &format!(
                            "{}{ending}",
                            &text[text.trim_end_matches([' ', '\t']).len()..]
                        ),
                    )
                });
                let resource_tail = recovered.is_some();
                statements.push(compile::Statement::Action {
                    actions: recovered.unwrap_or(action_text),
                    terminal_message,
                    line,
                });
                if numeric_tail.is_some() || resource_tail {
                    break;
                }
                continue;
            }
            if let Ok(directive) = statement::parse_directive(text)
                && directive.name == "SecDefaultAction"
            {
                statements.push(compile::Statement::DefaultAction {
                    body: directive.body.to_owned(),
                    line,
                });
                continue;
            }
            let parsed = statement::parse(text).map_err(|cause| {
                let mut error = LoadError::new(line, "invalid or unsupported directive syntax");
                if let Some(origin) = origins.and_then(|items| items.get(line.saturating_sub(1))) {
                    let physical = source_map::SourceMap::new(&origin.source);
                    if logical.is_continued() {
                        // Reconstruct the logical declaration in its original file so
                        // parser offsets account for omitted continuation markers and
                        // indentation without inventing a span across source files.
                        let original = physical.logical_lines();
                        let physical_line = original
                            .iter()
                            .find(|candidate| candidate.start_byte() == origin.bytes.start);
                        if let Some(original) = physical_line {
                            error.diagnostic_range = original
                                .map_span(cause.offset..cause.offset, &physical)
                                .ok()
                                .map(Box::new);
                        }
                    } else {
                        let offset = origin.bytes.start.saturating_add(cause.offset);
                        error.diagnostic_range = physical.range(offset..offset).ok().map(Box::new);
                    }
                } else if origins.is_none() {
                    error.diagnostic_range = logical
                        .map_span(cause.offset..cause.offset, &source_map)
                        .ok()
                        .map(Box::new);
                }
                error
            })?;
            let operator = parsed.operator;
            let operator = if operator.starts_with('"') {
                operator
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .ok_or_else(|| LoadError::new(line, "invalid operator"))?
            } else {
                operator
            };
            let mut rule_source_path = source_path.clone();
            if source_line.is_some_and(|origin| origin.memory_reference)
                && let Some((name, operand)) = operator.split_once(char::is_whitespace)
                && name.eq_ignore_ascii_case("@pmFromFile")
            {
                let path = std::path::Path::new(operand.trim_matches(['\'', '"']));
                if !path.is_absolute()
                    && std::env::current_dir()
                        .ok()
                        .is_some_and(|cwd| cwd.join(path).is_file())
                {
                    // Native v3.0.17 checks the process CWD before the in-memory
                    // source reference directory for this measured operator.
                    rule_source_path = std::env::current_dir()
                        .ok()
                        .map(|cwd| cwd.join("memory.conf"));
                }
            }
            let mut actions = parsed
                .actions
                .strip_prefix('"')
                .map(|s| {
                    let s = if parsed.actions_closed {
                        s.strip_suffix('"').unwrap_or(s)
                    } else {
                        s
                    };
                    s.to_owned()
                })
                .unwrap_or_default();
            if let Some(ending) = physical_ending.as_deref()
                && let Some(recovered) = action_list::recover_terminal_revision(
                    &actions,
                    &format!(
                        "{}{}{ending}",
                        if parsed.actions_closed { "\"" } else { "" },
                        &text[parsed.actions_padding.clone()]
                    ),
                )
            {
                actions = recovered;
            }
            let numeric_tail = numeric_tail(&actions, parsed.actions_span.start + 1)?;
            if let Some(end) = numeric_tail {
                actions.truncate(end);
            }
            // A logical-line boundary is not necessarily the end of the
            // complete source document: it may be a physical newline, a
            // continuation, or an expanded Include boundary. Keep EOF
            // eligibility tied to the original terminal bytes and the final
            // generated statement only.
            // Recovery is limited to the final physical record of its source
            // document. A record's content range excludes its line ending, so
            // accept only the exact empty/LF/CRLF suffix through physical EOF.
            // This preserves provenance and cannot consume another declaration.
            let terminal_action_eof = parsed.actions_closed && physical_ending.is_some();
            let mut resource_tail = false;
            if parsed.actions_closed
                && let Some(recovered) = resource_ending.and_then(|ending| {
                    action_list::recover_terminal_resource(
                        &actions,
                        &format!("{}{ending}", &text[parsed.actions_padding.clone()]),
                    )
                })
            {
                actions = recovered;
                resource_tail = true;
            }
            let terminal_physical_ending = physical_ending.unwrap_or_default();
            let terminal_action_padding =
                if parsed.actions_padding.end > parsed.actions_padding.start {
                    text[parsed.actions_padding.clone()].to_owned()
                } else {
                    String::new()
                };
            let actions_omitted = parsed.actions.is_empty();
            statements.push(compile::Statement::Rule {
                variable: parsed.targets.to_owned(),
                operator: operator.to_owned(),
                actions: actions.to_owned(),
                actions_omitted,
                terminal_action_eof,
                terminal_physical_ending,
                terminal_action_padding,
                line,
                source_path: rule_source_path,
            });
            if numeric_tail.is_some() || resource_tail {
                break;
            }
        }

        let mut compiled = compile::compile(
            statements,
            operators,
            variables,
            actions,
            transformations,
            pcre_match_limit,
            phrase_receipts,
        )?;
        let rule_origins = compiled
            .declaration_lines
            .iter()
            .filter_map(|(id, line)| {
                let origin = origins?.get(line.checked_sub(1)?)?;
                Some((
                    *id,
                    RuleOrigin {
                        path: origin.path.clone(),
                        line: origin.line,
                    },
                ))
            })
            .collect();
        let enrolled_origins: Vec<Option<RuleOrigin>> = compiled
            .rule_lines
            .iter()
            .map(|line| {
                let line = (*line)?;
                let origin = origins?.get(line.checked_sub(1)?)?;
                Some(RuleOrigin {
                    path: origin.path.clone(),
                    line: origin.line,
                })
            })
            .collect();
        // Keep the physical enrollment provenance while matching the native
        // scanner's line counter for message contexts, per retained rule group.
        for (rule, line) in compiled.rules.iter_mut().zip(&compiled.rule_lines) {
            rule.message_origin = line.and_then(|line| {
                let origin = origins?.get(line.checked_sub(1)?)?;
                let lost_lines = message_origin_line_loss(line, &message_origin_updates, origins?);
                Some(RuleMessageOrigin {
                    path: origin.path.clone(),
                    line: origin.line.saturating_sub(lost_lines),
                })
            });
        }
        let body_mode = match compiled.mode {
            RuleEngineMode::On => request_body::EngineMode::On,
            RuleEngineMode::Off => request_body::EngineMode::Off,
            RuleEngineMode::DetectionOnly => request_body::EngineMode::DetectionOnly,
        };
        let audit_destination =
            audit_log_path
                .or_else(|| audit_secondary_path.clone())
                .map(|path| AuditDestination {
                    log_type: audit_log_type,
                    format: audit_log_format,
                    path,
                });
        let collections = collections::CollectionStore::default();
        let resource_collection = collections::ResourceCollection::from_store(collections.clone());
        Ok(RuleSet {
            pcre_match_limit,
            debug_log_level,
            debug_log_path: debug_log_path.clone(),
            debug_log: if debug_log_level > 0 {
                debug_log_path
                    .map(|path| {
                        std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(path)
                            .map(|file| Arc::new(std::sync::Mutex::new(file)))
                    })
                    .transpose()
                    .map_err(|error| {
                        LoadError::configuration(
                            0,
                            format!("cannot open SecDebugLog destination: {error}"),
                        )
                    })?
            } else {
                None
            },
            rule_origins,
            enrolled_origins,
            phase_observer: None,
            debug_observation_level: DebugObservationLevel::Off,
            mode: compiled.mode,
            mode_was_configured: compiled.mode_was_configured,
            audit_engine,
            audit_control_active: compiled.audit_control_active,
            audit_log_parts,
            audit_log_format,
            audit_log_type,
            audit_log_prefix,
            audit_destination,
            audit_secondary_path,
            audit_file_mode,
            audit_directory_mode,
            configured_audit: None,
            configured_audit_diagnostics: Vec::new(),
            audit_storage_dir,
            audit_relevant_status,
            rules: compiled.rules,
            debug_removed_rules: compiled.debug_removed_rules,
            collections,
            resource_collection,
            global_collection: collections::GlobalCollection::new(),
            component_signatures: compiled.component_signatures,
            response_body_access,
            response_body_limit,
            response_body_limit_action,
            response_body_mime_types,
            response_body_mime_filter_enabled,
            tmp_save_uploaded_files,
            upload_keep_files,
            upload_file_mode,
            upload_dir,
            request_body_policy: request_body::BodyPolicy {
                access: request_body_access,
                limit: request_body_limit,
                declared_limit: declared_request_body_limit,
                no_files_limit: request_body_no_files_limit,
                declared_no_files_limit: declared_request_body_no_files_limit,
                action: request_body_action,
                engine: body_mode,
            },
            request_body_json_depth_limit,
            parse_xml_into_args,
            xml_external_entity,
            response_body_mime_types_cleared,
            arguments_limit,
            declared_arguments_limit,
            argument_separator,
            cookie_format,
            web_app_id,
            unicode_map,
            geo_database,
        })
    }

    /// Load a local rule file, expanding `Include` directives in place.
    /// Include paths are resolved relative to the file containing the directive.
    pub fn load_file(&self, path: impl AsRef<std::path::Path>) -> Result<RuleSet, SourceError> {
        self.load_file_with_config(path, &EngineConfig::default())
    }

    /// Load a local rule file with an explicit configuration, preserving
    /// include-relative paths and source origins in diagnostics.
    pub fn load_file_with_config(
        &self,
        path: impl AsRef<std::path::Path>,
        config: &EngineConfig,
    ) -> Result<RuleSet, SourceError> {
        self.load_file_internal(path.as_ref(), config, false)
            .map(|(rules, _)| rules)
    }

    /// Load a file and return immutable receipts of successful source reads.
    /// Captures exact bytes already consumed by the loader; never rereads files.
    pub fn load_file_with_receipt(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceError> {
        self.load_file_internal(path.as_ref(), &EngineConfig::default(), true)
    }

    /// Load a file with explicit extension registrations and immutable source
    /// read receipts. Failed loads return the same error without partial data.
    ///
    /// ```
    /// use modsec::{Engine, EngineConfig};
    /// let path = std::env::temp_dir().join(format!("modsec-read-config-{}", std::process::id()));
    /// std::fs::write(&path, "SecRuleEngine On\n")?;
    /// let (rules, reads) = Engine.load_file_with_config_and_receipt(&path, &EngineConfig::new())?;
    /// assert_eq!(reads.len(), 1);
    /// std::fs::remove_file(path)?;
    /// # let _ = rules;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn load_file_with_config_and_receipt(
        &self,
        path: impl AsRef<std::path::Path>,
        config: &EngineConfig,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceError> {
        self.load_file_internal(path.as_ref(), config, true)
    }

    fn load_file_internal(
        &self,
        path: &std::path::Path,
        config: &EngineConfig,
        capture: bool,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceError> {
        self.load_file_with_diagnostics(path, config, capture)
            .map_err(|failure| failure.error)
    }

    /// Load a file with opt-in containing-Include diagnostics.
    /// `capture` selects receipts without returning partial results on failure.
    pub fn load_file_with_diagnostics(
        &self,
        path: &std::path::Path,
        config: &EngineConfig,
        capture: bool,
    ) -> Result<(RuleSet, Vec<SourceRead>), SourceFailure> {
        let loaded = sources::load_with_receipt_diagnostic(path, capture)?;
        let reads = loaded.reads;
        let lines = loaded.lines;
        // Preserve parser spans when the expanded input is still a single
        // physical source. Any include can shift byte offsets, including a
        // later parent line, so ranges are withheld for the whole expanded
        // source unless every line originates in the same file.
        // For a direct file, parse the exact bytes read from disk rather than
        // rebuilding it from `.lines()`: that preserves CRLF offsets and EOF.
        let source = if let Some(source) = loaded.direct_source {
            source
        } else {
            lines
                .iter()
                .map(sources::SourceLine::expanded_text)
                .collect::<Vec<_>>()
                .join("\n")
        };
        let rules = self
            .load_impl(
                &source,
                Some(&lines),
                &config.operators,
                &config.variables,
                &config.actions,
                &config.transformations,
                None,
            )
            .map_err(|error| {
                let source_line = lines.get(error.line.saturating_sub(1));
                match source_line {
                    Some(line) => SourceError::RuleAt {
                        path: line.path.clone(),
                        source: LoadError {
                            line: line.line,
                            diagnostic_range: physical_diagnostic_range(&error, line),
                            parse_cause: error.parse_cause,
                            web_app_id_cause: error.web_app_id_cause,
                            ..error
                        },
                    },
                    None => SourceError::Rule(error),
                }
            })?;
        Ok((rules, reads))
    }
}

/// Registries and compile-time extension settings for one Engine load.
///
/// Custom operators and actions are resolved during compilation and retained
/// by the immutable ruleset. Registered transformations are compiled into
/// ordinary SecRule transformation sequences and run synchronously.
///
/// ```
/// use modsec::{Action, ActionContext, ActionError, Engine, EngineConfig, Operator, OperatorError, Outcome, Request};
/// #[derive(Debug)] struct HasPrefix;
/// impl Operator for HasPrefix {
///     fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
///         Ok(value.starts_with(parameter))
///     }
/// }
/// #[derive(Debug)] struct LabelFruit;
/// impl Action for LabelFruit {
///     fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
///         context.add_label("fruit");
///         Ok(())
///     }
/// }
/// let mut config = EngineConfig::new();
/// config.operators_mut().register("prefix", HasPrefix)?;
/// config.actions_mut().register("fruit", LabelFruit)?;
/// let rules = Engine.load_with_config(
///     "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@prefix P\" \"id:2,phase:1,fruit,deny,status:401\"",
///     &config,
/// )?;
/// let mut builtin = rules.transaction(Request::new("POST"));
/// assert_eq!(builtin.process_request_headers()?, Outcome::Deny { status: 403, rule_id: 1 });
/// let mut custom = rules.transaction(Request::new("PATCH"));
/// assert_eq!(custom.process_request_headers()?, Outcome::Deny { status: 401, rule_id: 2 });
/// assert_eq!(custom.labels(), ["fruit"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Default)]
pub struct EngineConfig {
    operators: OperatorRegistry,
    actions: ActionRegistry,
    transformations: TransformationRegistry,
    variables: VariableRegistry,
}

impl EngineConfig {
    /// Create an empty configuration.
    pub fn new() -> Self {
        Self::default()
    }

    /// Access the custom operator registry for registration.
    pub fn operators_mut(&mut self) -> &mut OperatorRegistry {
        &mut self.operators
    }

    /// Access the custom action registry for registration.
    pub fn actions_mut(&mut self) -> &mut ActionRegistry {
        &mut self.actions
    }

    /// Replace custom action registrations.
    pub fn with_actions(mut self, actions: ActionRegistry) -> Self {
        self.actions = actions;
        self
    }

    /// Access custom variable registrations used by [`Engine::load_with_config`].
    pub fn variables_mut(&mut self) -> &mut VariableRegistry {
        &mut self.variables
    }

    /// Replace custom variable registrations.
    pub fn with_variables(mut self, variables: VariableRegistry) -> Self {
        self.variables = variables;
        self
    }

    /// Access transformation registrations used by `Engine::load_with_config`.
    pub fn transformations_mut(&mut self) -> &mut TransformationRegistry {
        &mut self.transformations
    }

    /// Replace custom operator registrations.
    pub fn with_operators(mut self, operators: OperatorRegistry) -> Self {
        self.operators = operators;
        self
    }

    /// Replace the custom transformation registry.
    ///
    /// These registrations are available while compiling rules with
    /// `Engine::load_with_config`.
    pub fn with_transformations(mut self, transformations: TransformationRegistry) -> Self {
        self.transformations = transformations;
        self
    }
}

// Use the same safe, byte-oriented collection policy as rule-facing header
// projections. This keeps audit serialization from retaining a second,
// size-limited approximation of the native unordered-multimap order.
fn native_header_order<'a, 'h>(headers: &'a [Header<'h>]) -> Vec<&'a Header<'h>> {
    let names: Vec<&[u8]> = headers.iter().map(|header| header.name).collect();
    let order = crate::collection_order::indices(&names)
        // If the supported policy cannot represent the requested bucket
        // growth, retain the existing physical order rather than inventing a
        // partially modeled projection.
        .unwrap_or_else(|| (0..headers.len()).collect());
    order.into_iter().map(|index| &headers[index]).collect()
}

#[cfg(test)]
mod native_header_order_tests {
    use super::{Header, native_header_order};

    fn names(headers: &[Header<'_>]) -> Vec<Vec<u8>> {
        native_header_order(headers)
            .into_iter()
            .map(|header| header.name.to_vec())
            .collect()
    }

    fn values(headers: &[Header<'_>]) -> Vec<Vec<u8>> {
        native_header_order(headers)
            .into_iter()
            .map(|header| header.value.to_vec())
            .collect()
    }

    #[test]
    fn models_measured_native_repeats_collisions_case_and_rehash() {
        let request = [
            Header {
                name: b"X-Quince",
                value: b"golden",
            },
            Header {
                name: b"X-Lime",
                value: b"green",
            },
            Header {
                name: b"X-Quince",
                value: b"ripe",
            },
        ];
        assert_eq!(
            names(&request),
            [b"X-Quince".as_slice(), b"X-Quince", b"X-Lime"].map(<[u8]>::to_vec)
        );
        assert_eq!(
            values(&request),
            [b"golden".as_slice(), b"ripe", b"green"].map(<[u8]>::to_vec)
        );

        let response = [
            Header {
                name: b"X-Plum",
                value: b"purple",
            },
            Header {
                name: b"X-Fig",
                value: b"sweet",
            },
            Header {
                name: b"X-Plum",
                value: b"round",
            },
            Header {
                name: b"X-Date",
                value: b"soft",
            },
            Header {
                name: b"X-Fig",
                value: b"fresh",
            },
        ];
        assert_eq!(
            names(&response),
            [
                b"X-Plum".as_slice(),
                b"X-Plum",
                b"X-Fig",
                b"X-Fig",
                b"X-Date"
            ]
            .map(<[u8]>::to_vec)
        );
        assert_eq!(
            values(&response),
            [b"purple".as_slice(), b"round", b"sweet", b"fresh", b"soft"].map(<[u8]>::to_vec)
        );

        let collisions = [
            Header {
                name: b"X-Pear",
                value: b"golden",
            },
            Header {
                name: b"X-Fig",
                value: b"sweet",
            },
            Header {
                name: b"X-Plum",
                value: b"purple",
            },
        ];
        assert_eq!(
            names(&collisions),
            [b"X-Pear".as_slice(), b"X-Plum", b"X-Fig"].map(<[u8]>::to_vec)
        );

        let case_changed = [
            Header {
                name: b"X-Quince",
                value: b"golden",
            },
            Header {
                name: b"x-quince",
                value: b"ripe",
            },
            Header {
                name: b"X-Lime",
                value: b"green",
            },
        ];
        assert_eq!(
            names(&case_changed),
            [b"X-Quince".as_slice(), b"x-quince", b"X-Lime"].map(<[u8]>::to_vec)
        );

        let twelve = [
            b"X-Apple".as_slice(),
            b"X-Pear",
            b"X-Plum",
            b"X-Fig",
            b"X-Date",
            b"X-Lime",
            b"X-Quince",
            b"X-Apricot",
            b"X-Cherry",
            b"X-Mango",
            b"X-Melon",
            b"X-Peach",
        ]
        .map(|name| Header {
            name,
            value: b"fruit",
        });
        assert_eq!(
            names(&twelve),
            [
                b"X-Melon".as_slice(),
                b"X-Pear",
                b"X-Lime",
                b"X-Cherry",
                b"X-Plum",
                b"X-Quince",
                b"X-Mango",
                b"X-Apple",
                b"X-Date",
                b"X-Apricot",
                b"X-Fig",
                b"X-Peach"
            ]
            .map(<[u8]>::to_vec)
        );
    }
}

/// Per-request state; immutable rules are shared, request data remains borrowed.
///
/// Use [`RuleSet::transaction`] to construct one; each transaction processes
/// request headers independently and at most once.
pub struct Transaction<'s, 'r> {
    ruleset: &'s RuleSet,
    /// Effective engine mode owned by this transaction; the shared ruleset remains immutable.
    mode: RuleEngineMode,
    request: Request<'r>,
    generated_unique_id: Option<EffectiveUniqueId>,
    configured_audit_started: Option<std::time::SystemTime>,
    configured_audit_delivered: bool,
    configured_audit_attempted: bool,
    configured_audit_runtime_diagnostics: Vec<concurrent_audit::ConcurrentAuditError>,
    configured_audit_identity_failure: Option<EffectiveUniqueIdError>,
    observer_transaction_id: u64,
    /// Failed public phase calls, retained in invocation order.
    transaction_errors: Vec<TransactionErrorEvent>,
    host_state_event_count: u64,
    processed: bool,
    /// One-shot permission for an explicit host-triggered late phase-1 replay.
    replay_request_headers_after_logging: bool,
    connection_processed: bool,
    request_headers_intervened: bool,
    body_processed: bool,
    request_body_decision: Option<request_body::BodyDecision<'r>>,
    request_body_submission_error: bool,
    request_body_submitted: bool,
    response_headers_processed: bool,
    response_headers_call_count: u64,
    request_headers_call_count: u64,
    request_body_call_count: u64,
    response_body_processed: bool,
    response_body_call_count: u64,
    response_body_phase_entered: bool,
    /// Bounded response body retained for the logging phase.
    response_body_snapshot: Option<&'r [u8]>,
    response_body_projection_selected: bool,
    response_body_submitted: bool,
    response_body_submission_selected: bool,
    logging_processed: bool,
    debug_audit_engine_notice_written: bool,
    logging_call_count: u64,
    processing_failed: bool,
    ip_collection_key: Option<String>,
    ip_collection_display_key: Option<String>,
    /// Transaction-local RESOURCE key selected by initcol.
    resource_collection_key: Option<String>,
    /// Transaction-local GLOBAL collection key, retained between phases.
    global_collection_key: Option<String>,
    /// Mutable TX variables owned by this transaction, never shared by rulesets.
    state: state::TransactionState,
    /// Owned extension bytes, isolated to this transaction.
    extension_context: crate::ExtensionContext,
    messages: Vec<RuleMessage>,
    /// Transaction-owned attribution parallel to the compatibility message records.
    message_contexts: Vec<RuleMessageContext>,
    /// Lossless bytes for supported retained logdata, indexed like `messages`.
    message_logdata_bytes: Vec<Option<Vec<u8>>>,
    /// Lossless expanded bytes for supported retained ordinary messages.
    message_text_bytes: Vec<Option<Vec<u8>>>,
    message_tag_bytes: Vec<Option<Vec<Vec<u8>>>>,
    message_match_reasons: Vec<Option<MatchReason>>,
    /// Transaction-local dynamic rule exclusions, in action order.
    removed_rule_tags: Vec<String>,
    removed_rule_ids: Vec<RuleIdRemoval>,
    removed_targets: Vec<RuntimeTargetRemoval>,
    request_body_processor: String,
    request_body_error: bool,
    request_body_error_message: Option<String>,
    // v3.0.17 publishes this named variable as one scalar even while empty.
    request_body_processor_error_message: Option<String>,
    request_body_supports_no_files_limit: bool,
    request_body_arguments: Option<Vec<OwnedArgument<'r>>>,
    request_body_argument_origin: Option<ParsedArgumentOrigin>,
    /// Multipart part headers are kept separately to preserve OwnedArgument's
    /// public struct-literal layout.
    request_body_part_headers: Option<Vec<Option<&'r [u8]>>>,
    request_body_multipart_boundary_quoted: Option<bool>,
    request_body_multipart_strict_error: Option<bool>,
    request_body_multipart_invalid_quoting: Option<bool>,
    request_body_multipart_unmatched_boundary: Option<u8>,
    request_body_multipart_lf_line: Option<bool>,
    request_body_multipart_crlf_lf_lines: Option<bool>,
    uploaded_files: uploaded_files::UploadedFiles,
    upload_extraction_attempted: bool,
    request_body_file_sizes: Option<Vec<(Vec<u8>, usize)>>,
    request_body_file_metadata: Option<Vec<UploadMetadata<'r>>>,
    request_body_filename_parameters: Option<Vec<multipart::FilenameParameter<'r>>>,
    /// URI query arguments parsed once for this transaction; decoded bytes are owned.
    query_arguments: Option<Vec<OwnedArgument<'r>>>,
    query_origins: Vec<fields::ArgumentOrigin>,
    collections: collections::CollectionStore,
    audit_decision: Option<bool>,
    audit_override: Option<AuditEngineMode>,
    audit_parts: Option<Vec<AuditLogPart>>,
    global_binding: collections::GlobalBinding,
    labels: Vec<String>,
    process_cpu_start: Result<f64, nix::errno::Errno>,
}
/// A response field could not be attached at the transaction's current point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseAttachmentError {
    /// The corresponding response phase (or a later phase) has already run.
    PhaseAlreadyProcessed,
    /// The field was supplied at transaction creation or attached previously.
    AlreadyAttached,
    /// A revised HTTP status must be in the standard 100–599 range.
    InvalidStatus,
}
impl fmt::Display for ResponseAttachmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PhaseAlreadyProcessed => f.write_str("response phase already processed"),
            Self::AlreadyAttached => f.write_str("response field already attached"),
            Self::InvalidStatus => f.write_str("response status must be between 100 and 599"),
        }
    }
}
impl Error for ResponseAttachmentError {}

/// Failure while coalescing or submitting a segmented response body.
#[derive(Debug)]
pub enum ResponseSegmentError {
    /// The phase lifecycle rejected the attachment.
    Attachment(ResponseAttachmentError),
    /// Caller-owned storage could not be completed; the transaction is unchanged.
    Buffer(RequestBodyBufferError),
}
impl fmt::Display for ResponseSegmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Attachment(error) => error.fmt(f),
            Self::Buffer(error) => error.fmt(f),
        }
    }
}
impl Error for ResponseSegmentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Attachment(error) => Some(error),
            Self::Buffer(error) => Some(error),
        }
    }
}

/// Result of a request-body append or single submission before phase two.
/// A rejection is a host decision, not a request to run subsequent phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestBodySubmission {
    /// Native append success: false for an overflowing ProcessPartial chunk.
    pub append_succeeded: bool,
    /// Independent host intervention requested at submission.
    pub intervention_status: Option<u16>,
    /// Cumulative bytes retained for subsequent processing.
    pub retained_len: usize,
}

/// Result of synchronously submitting one complete borrowed response body.
/// `intervention_status` is a status requested by the engine for the host to
/// return; it is not the host's actual response status or a phase-four result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponseBodySubmission {
    /// Engine intervention requested at submission, if any.
    pub intervention_status: Option<u16>,
    /// Number of submitted bytes retained for phase-four inspection.
    pub retained_len: usize,
}
/// A rule-associated message recorded by one transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleMessage {
    /// Identifier of the rule that emitted this record.
    pub rule_id: RuleId,
    /// Optional `msg` action argument.
    pub message: Option<String>,
    /// Optional `logdata` action argument.
    pub logdata: Option<String>,
    /// Ordered display projections of `tag` action values (duplicates retained).
    /// For lossless expanded octets on ordinary phase-1 records, use
    /// [`Transaction::message_tag_bytes`].
    pub tags: Vec<String>,
    /// Optional `ver` action value.
    pub version: Option<String>,
    /// Optional `rev` action value, associated with this rule's message.
    pub revision: Option<String>,
    /// Optional rule severity (textual name or numeric level).
    pub severity: Option<Severity>,
    /// Optional numeric rule accuracy metadata.
    pub accuracy: Option<i32>,
    /// Optional numeric rule maturity metadata.
    pub maturity: Option<i32>,
    /// Rule-level audit-log override (`true` for `auditlog`, `false` for
    /// `noauditlog`, `None` when neither action was present). This is a
    /// decision only; this engine does not write an audit sink.
    pub audit_logging: Option<bool>,
}

impl RuleMessage {
    /// Return the native-compatible numeric severity projection for this
    /// retained message. When no rule or phase-default severity was supplied,
    /// ModSecurity v3.0.17 reports severity zero on the message record. The
    /// [`severity`](Self::severity) field remains the optional supplied/effective
    /// action metadata and is not rewritten by this projection.
    pub fn message_severity(&self) -> Severity {
        self.severity.clone().unwrap_or(Severity::Numeric(0))
    }
}

/// An incomplete ordinary server text projection. No partial stream is returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerLogTextError {
    /// A retained record is missing required source or association facts.
    MissingFacts { occurrence: usize },
    /// The evaluator has not exposed a supported match explanation.
    UnsupportedMatch { occurrence: usize },
    /// Intervention/disruptive rendering is outside this ordinary projection.
    Disruptive { occurrence: usize },
}
impl std::fmt::Display for ServerLogTextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ordinary server text unavailable: {self:?}")
    }
}
impl std::error::Error for ServerLogTextError {}

/// Measured ordinary host-channel delivery and rule audit relevance.
/// This projection does not render log bytes or implement a host callback sink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleMessageVisibility {
    /// The ordered ordinary save gate is enabled (also true for `nolog,auditlog`).
    pub server_log: bool,
    /// Whether the rule's audit annotation allows audit logging. This is not
    /// a promise about retention in native save-message ordering.
    pub audit_logging_enabled: bool,
    /// Actual ordinary message retention, independent of the audit policy annotation.
    pub audit_retained: bool,
}

/// Effective action attribution for a retained rule message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleMessageDecision {
    /// A non-disruptive retained match.
    Ordinary,
    /// A match with an effective deny intervention.
    Deny,
    /// A match with an effective redirect intervention. The retained record is
    /// disruptive and is not delivered to the server-log callback.
    Redirect,
    /// A redirect update marked the message disruptive before a later pass
    /// canceled the intervention. No status or redirect is requested. Native
    /// retains this message but does not deliver it to the server-log callback.
    CanceledRedirect,
}

/// Reported source location of the declaration associated with a rule message.
///
/// This follows v3.0.17's scanner line counter, which can differ from physical
/// provenance after supported target-update declarations. [`RuleOrigin`] and
/// load diagnostics continue to use physical source locations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleMessageOrigin {
    pub path: std::path::PathBuf,
    pub line: usize,
}

/// Transaction-owned context for a retained message, parallel to `messages()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleMessageContext {
    /// Opaque identity of the transaction that recorded the message.
    pub transaction_id: u64,
    /// ModSecurity phase in which the rule ran (1–5).
    pub phase: u8,
    /// Effective decision attributable to this message.
    pub decision: RuleMessageDecision,
    /// Status requested by an effective deny action, if any.
    pub status: Option<u16>,
    /// Known declaration location, when available.
    pub origin: Option<RuleMessageOrigin>,
}

/// A byte-preserving occurrence delivered to the ordinary error/log channel.
/// The association fields are captured when the rule executes; consumers need
/// not parse rendered server-log text to correlate a record with its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrdinaryLogRecord<'a> {
    /// Transaction-local correlation token.
    pub transaction_id: u64,
    /// Rule evaluation phase.
    pub phase: u8,
    /// Rule identifier.
    pub rule_id: u64,
    /// Source location when known.
    pub origin: Option<&'a RuleMessageOrigin>,
    /// Expanded message bytes, without formatting or UTF-8 conversion.
    pub message: Option<&'a [u8]>,
    /// Expanded logdata bytes, without formatting or UTF-8 conversion.
    pub data: Option<&'a [u8]>,
}

/// A supported, byte-preserving explanation of a successful rule match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchReason {
    /// A single positive `REQUEST_METHOD @unconditionalMatch` leaf without
    /// transformations. The method is the evaluator's actual operator subject.
    RequestMethodUnconditional { method: Vec<u8> },
    /// An evaluated ordinary positive literal `@contains` on an automatically
    /// parsed query value. Offsets are byte counts in the operator subject and
    /// native request-line coordinate space, respectively. No reconstructed
    /// source lookup is performed. See [`ArgumentSubstringMatch`].
    ArgumentSubstring(ArgumentSubstringMatch),
    /// Multiple successful physical query occurrences in native reference order.
    /// Equal-valued neighbors remain distinct. This metadata order does not
    /// change evaluation, action replay, or the selected singular match context.
    /// Concatenate each candidate's [`ArgumentSubstringMatch::reference`] to
    /// render the native reference field.
    ArgumentSubstringMultiple {
        /// Authentic successful occurrences, including their individual origins.
        candidates: Vec<ArgumentSubstringMatch>,
    },
    /// `REQUEST_METHOD @streq` compared these method and operand bytes.
    RequestMethodEquals { method: Vec<u8>, expected: Vec<u8> },
    /// A successful ordinary literal `REQUEST_HEADERS:key @streq` match.
    /// `matched_name` is the engine's selected variable identity, `matched`
    /// is the actual compared field value, and `expected` is the literal
    /// operand. This carries no byte offsets or transformation/chain claims.
    RequestHeaderEquals {
        matched_name: Vec<u8>,
        matched: Vec<u8>,
        expected: Vec<u8>,
    },
    /// A successful positive literal `@streq` on a keyed request-header
    /// selector with multiple matching candidates. The candidates retain the
    /// evaluator's observed name/value facts in collection order; they do not
    /// identify physical offsets or a unique occurrence. A single matching
    /// candidate continues to use [`MatchReason::RequestHeaderEquals`].
    RequestHeaderEqualsMultiple {
        candidates: Vec<RequestHeaderMatchCandidate>,
        expected: Vec<u8>,
    },
    /// A successful method string comparison, retaining its subject identity,
    /// original and transformed bytes, operator spelling, and literal operand.
    RequestMethodMatch {
        subject_name: String,
        original: Vec<u8>,
        transformed: Vec<u8>,
        operator: String,
        operand: Vec<u8>,
    },
}

/// Authentic match and source facts for a single ordinary query-value match.
///
/// Currently restricted to phase 1, bare ARGS or one literal ARGS/ARGS_GET key, one
/// or multiple physical query occurrences, no chain, no multiMatch, and either no
/// transformations or one built-in `t:lowercase`. Offsets refer to the original
/// variable and the actual transformed operator subject separately. URL components
/// must remain unchanged in an origin-form URI. Host-supplied arguments carry no provenance.
/// No error-log prefix, escaping, or full line rendering is implied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentSubstringMatch {
    /// Selected variable identity from the evaluator.
    pub matched_name: Vec<u8>,
    /// Actual bytes passed to the operator.
    pub subject: Vec<u8>,
    /// First matching substring position in `subject` (native `o`).
    pub match_offset: usize,
    /// Matching literal operand length (native `o` length).
    pub match_length: usize,
    /// Original variable offset in `METHOD URI` request-line coordinates (native `v`).
    pub variable_offset: usize,
    /// Original variable byte length (native `v` length).
    pub variable_length: usize,
    /// Executed transformation names in source order, even when bytes did not
    /// change. Currently empty or a single `"t:lowercase"` entry.
    pub transformations: Vec<String>,
}

impl ArgumentSubstringMatch {
    /// Render the native reference field value, not an entire log line.
    pub fn reference(&self) -> String {
        format!(
            "o{},{}v{},{}{}",
            self.match_offset,
            self.match_length,
            self.variable_offset,
            self.variable_length,
            self.transformations.join(",")
        )
    }
}

/// One observed successful keyed request-header candidate for an ambiguous
/// literal equality explanation. This is not a physical occurrence ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestHeaderMatchCandidate {
    /// Selected variable identity reported by the evaluator.
    pub matched_name: Vec<u8>,
    /// Compared field value bytes.
    pub matched: Vec<u8>,
}

fn apply_audit_log_prefix(record: &mut Vec<u8>, prefix: &[u8]) {
    if prefix.is_empty() || record.is_empty() {
        return;
    }
    let mut prefixed = Vec::with_capacity(record.len() + prefix.len() * 4);
    for line in record.split_inclusive(|byte| *byte == b'\n') {
        prefixed.extend_from_slice(prefix);
        prefixed.extend_from_slice(line);
    }
    *record = prefixed;
}

impl<'s, 'r> Transaction<'s, 'r> {
    /// Opt this transaction into an explicit host-owned environment scope.
    /// Cloned handles may be attached to transactions created from any ruleset
    /// to share `setenv` updates. The host may also set or remove entries
    /// between processing calls. This never reads or mutates process environment.
    pub fn with_shared_environment(mut self, environment: state::SharedEnvironment) -> Self {
        self.state.shared_environment = Some(environment);
        self
    }

    /// Read a transaction-local GEO field populated by successful lookup.
    ///
    /// Field names are ASCII-case-insensitive. A lookup miss retains earlier
    /// fields in this transaction; a new transaction starts with none. Rule
    /// pattern/count selection does not mutate these host-visible field bytes.
    pub fn geo_value(&self, name: &str) -> Option<&[u8]> {
        self.state
            .geo_values
            .get(&name.to_ascii_uppercase())
            .map(Vec::as_slice)
    }

    /// Read the values currently committed for one exact extension key.
    ///
    /// This is a host-only, read-only view of transaction-local custom-action
    /// state. It does not install an observer, replay actions, emit events, or
    /// copy values. `None` means the byte key is absent; `Some(&[])` means it
    /// is present with no values, while `Some(&[b"".to_vec()])` is one empty
    /// value. The returned slice borrows this transaction and reflects the
    /// latest replacement committed by an action. A write remains committed
    /// even if that action subsequently returns an error. This is not native
    /// ModSecurity compatibility, history, or persistence.
    ///
    /// ```
    /// use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
    /// #[derive(Debug)] struct Label;
    /// impl Action for Label {
    ///     fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
    ///         c.set_extension_values(b"FRUIT", vec![b"pear".to_vec()]);
    ///         Ok(())
    ///     }
    /// }
    /// let mut actions = ActionRegistry::new();
    /// actions.register("label", Label)?;
    /// let rules = Engine.load_with_actions(
    ///     "SecRuleEngine On\nSecAction \"id:9001,phase:1,pass,label\"\n", &actions)?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.process_request_headers()?;
    /// assert_eq!(tx.extension_values(b"FRUIT"), Some(&[b"pear".to_vec()][..]));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn extension_values(&self, key: &[u8]) -> Option<&[Vec<u8>]> {
        self.extension_context.values(key)
    }

    /// Return the effective rule-engine mode currently owned by this transaction.
    ///
    /// This is read-only host readback: it does not change transaction or
    /// ruleset configuration. The value reflects startup configuration and any
    /// `ctl:ruleEngine=On`, `Off`, or `DetectionOnly` action applied so far.
    /// Controls execute before disruption on the matching rule. Switching Off
    /// does not stop the remaining rules in the current phase; subsequent phases
    /// skip evaluation. A newly created transaction reports its configured
    /// initial mode.
    pub fn rule_engine_mode(&self) -> RuleEngineMode {
        self.mode
    }

    /// Read the configuration provenance without changing effective mode.
    pub fn rule_engine_mode_setting(&self) -> RuleEngineModeSetting {
        self.ruleset.rule_engine_mode_setting()
    }

    /// Return this transaction's opaque process-local observer correlation token.
    /// It is stable during this transaction and must not be persisted or treated as
    /// a request identifier.
    pub fn observer_transaction_id(&self) -> u64 {
        self.observer_transaction_id
    }
    fn observe_host_state(&mut self, state: HostStateChange) {
        self.host_state_event_count += 1;
        let event = HostStateObservation {
            transaction_id: self.observer_transaction_id,
            ordinal: self.host_state_event_count,
            state,
        };
        if let Some(observer) = &self.ruleset.phase_observer {
            let _ = catch_unwind(AssertUnwindSafe(|| observer.on_host_state(event)));
        }
    }
    /// Attach response headers after request setup and before response-header processing.
    /// Borrowed bytes remain caller-owned and are read directly. `Some(&[])` is present-empty.
    pub fn attach_response_headers(
        &mut self,
        headers: &'r [Header<'r>],
    ) -> Result<(), ResponseAttachmentError> {
        if self.response_headers_processed {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        if self.request.response_headers().is_some() {
            return Err(ResponseAttachmentError::AlreadyAttached);
        }
        self.request = self.request.with_response_headers(headers);
        Ok(())
    }

    /// Attach a response status before response-header processing.
    pub fn attach_response_status(&mut self, status: u16) -> Result<(), ResponseAttachmentError> {
        if self.response_headers_processed {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        if self.request.response_status().is_some() {
            return Err(ResponseAttachmentError::AlreadyAttached);
        }
        self.request = self.request.with_response_status(status);
        self.observe_host_state(HostStateChange::ResponseStatus { status });
        Ok(())
    }

    /// Revise the host's response status after response headers have been processed.
    ///
    /// This models the v3.0.17 host `updateStatusCode` lifecycle: it is a distinct
    /// operation from initial status attachment. The new status is visible to phase 4,
    /// logging/audit selection and subsequent host reads, but cannot retroactively
    /// affect phase 3. It is accepted only after phase 3 and before phase 4 or logging
    /// starts. Failure leaves the previously observable status unchanged.
    pub fn update_response_status(&mut self, status: u16) -> Result<(), ResponseAttachmentError> {
        if !(100..=599).contains(&status) {
            return Err(ResponseAttachmentError::InvalidStatus);
        }
        if !self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
            || self.processing_failed
        {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        let previous = self.request.response_status();
        if previous == Some(status) {
            return Ok(());
        }
        self.request = self.request.with_response_status(status);
        self.observe_host_state(HostStateChange::ResponseStatusUpdated { previous, status });
        Ok(())
    }

    /// Attach response protocol/version bytes before response-header processing.
    /// The bytes are borrowed without copying; an empty slice is present-empty.
    pub fn attach_response_protocol(
        &mut self,
        protocol: &'r [u8],
    ) -> Result<(), ResponseAttachmentError> {
        if self.response_headers_processed {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        if self.request.response_protocol().is_some() {
            return Err(ResponseAttachmentError::AlreadyAttached);
        }
        self.request = self.request.with_response_protocol(protocol);
        Ok(())
    }

    /// Attach response body bytes before response-body processing. `Some(&[])` is present-empty.
    pub fn attach_response_body(&mut self, body: &'r [u8]) -> Result<(), ResponseAttachmentError> {
        if self.response_body_phase_entered {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        if self.logging_processed {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        if self.request.response_body().is_some() {
            return Err(ResponseAttachmentError::AlreadyAttached);
        }
        self.request = self.request.with_response_body(body);
        self.observe_host_state(HostStateChange::ResponseBody {
            present: true,
            byte_len: body.len(),
        });
        Ok(())
    }

    /// Submit one complete response body after response headers have been processed.
    ///
    /// Unlike [`attach_response_body`](Self::attach_response_body), this method
    /// synchronously applies response access, MIME selection, and the configured
    /// body limit. It does not run phase four. The returned intervention status is
    /// the engine's requested host action, not the actual HTTP status and not a
    /// later phase result. `response_body()` remains the caller's borrowed input;
    /// [`retained_response_body`](Self::retained_response_body) exposes the view
    /// the engine will inspect. The input remains borrowed, never modified or copied.
    ///
    /// Call exactly once after successful response-header processing and before
    /// phase four. Existing attachment callers keep their previous behavior.
    ///
    /// ```
    /// use modsec::{Engine, Header, Outcome, Request};
    /// let rules = Engine.load(concat!(
    ///     "SecRuleEngine On\nSecResponseBodyAccess On\n",
    ///     "SecResponseBodyMimeType text/plain\nSecResponseBodyLimit 5\n",
    ///     "SecResponseBodyLimitAction Reject\n",
    /// ))?;
    /// let headers = [Header { name: b"Content-Type", value: b"text/plain" }];
    /// let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    /// assert_eq!(tx.process_response_headers()?, Outcome::Continue);
    /// let body = *b"banana";
    /// let result = tx.submit_response_body(&body)?;
    /// assert_eq!(result.intervention_status, Some(403));
    /// assert_eq!(tx.response_body(), Some(&body[..]));
    /// assert_eq!(tx.retained_response_body(), Some(&b""[..]));
    /// assert_eq!(tx.process_response_body()?, Outcome::Continue);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn submit_response_body(
        &mut self,
        body: &'r [u8],
    ) -> Result<ResponseBodySubmission, ResponseAttachmentError> {
        self.validate_response_body_submission()?;
        self.request = self.request.with_response_body(body);
        let selected = self.response_body_is_selected();
        // A cleared list followed by explicit MIME entries has distinct native
        // response-limit behavior: body-size enforcement applies across media,
        // while phase-four inspection remains disabled by the clear directive.
        let limit_applies = selected
            || (self.ruleset.response_body_mime_types_cleared
                && !self.ruleset.response_body_mime_types.is_empty());
        let exceeds =
            self.ruleset.response_body_limit > 0 && body.len() > self.ruleset.response_body_limit;
        self.state.set_outbound_data_error(limit_applies && exceeds);
        let rejected = limit_applies
            && self.ruleset.response_body_access
            && exceeds
            && self.ruleset.response_body_limit_action == request_body::BodyLimitAction::Reject
            && self.mode == RuleEngineMode::On;
        let retained_len = if !limit_applies || !self.ruleset.response_body_access || rejected {
            0
        } else if exceeds
            && self.ruleset.response_body_limit_action
                == request_body::BodyLimitAction::ProcessPartial
        {
            self.ruleset.response_body_limit
        } else {
            body.len()
        };
        self.response_body_snapshot = Some(&body[..retained_len]);
        self.response_body_submitted = true;
        self.response_body_submission_selected = selected && self.ruleset.response_body_access;
        self.observe_host_state(HostStateChange::ResponseBodySubmitted {
            present: true,
            byte_len: body.len(),
        });
        Ok(ResponseBodySubmission {
            intervention_status: rejected.then_some(403),
            retained_len,
        })
    }

    fn validate_response_body_submission(&self) -> Result<(), ResponseAttachmentError> {
        if !self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
        {
            return Err(ResponseAttachmentError::PhaseAlreadyProcessed);
        }
        if self.request.response_body().is_some() {
            return Err(ResponseAttachmentError::AlreadyAttached);
        }
        Ok(())
    }

    /// Coalesce borrowed response fragments into caller-owned storage and submit
    /// the resulting complete body synchronously. This is not streaming parsing.
    /// Keep `storage` alive and immutable until this transaction is dropped.
    /// A single segment is borrowed directly; multiple segments are coalesced
    /// once into `storage`. An empty segment list is a present-empty body,
    /// distinct from not supplying a body. All response
    /// selection, limits, and phase-four behavior are identical to
    /// [`submit_response_body`](Self::submit_response_body).
    pub fn submit_response_body_segments(
        &mut self,
        segments: &'r RequestBodySegments<'r>,
        storage: &'r mut RequestBodyBuffer,
    ) -> Result<ResponseBodySubmission, ResponseSegmentError> {
        self.validate_response_body_submission()
            .map_err(ResponseSegmentError::Attachment)?;
        if let Some(body) = segments.single_segment() {
            return self
                .submit_response_body(body)
                .map_err(ResponseSegmentError::Attachment);
        }
        if segments.is_empty() {
            return self
                .submit_response_body(&[])
                .map_err(ResponseSegmentError::Attachment);
        }
        segments
            .finish_into(storage)
            .map_err(ResponseSegmentError::Buffer)?;
        self.submit_response_body(storage.as_slice())
            .map_err(ResponseSegmentError::Attachment)
    }

    /// Borrow the engine-retained response body view after submission or phase four.
    /// This is distinct from [`response_body`](Self::response_body), which always
    /// reports the original host-supplied borrowed input.
    pub fn retained_response_body(&self) -> Option<&'r [u8]> {
        self.response_body_snapshot
    }

    fn response_body_is_selected(&self) -> bool {
        if self.ruleset.response_body_mime_types_cleared {
            return false;
        }
        if !self.ruleset.response_body_mime_filter_enabled {
            return true;
        }
        let content_type = self
            .request
            .response_headers()
            .unwrap_or_default()
            .iter()
            .rev()
            .find(|header| header.name.eq_ignore_ascii_case(b"Content-Type"))
            .map(|header| {
                header
                    .value
                    .split(|byte| *byte == b';')
                    .next()
                    .unwrap_or_default()
            });
        content_type.is_some_and(|value| {
            let normalized = value.iter().map(u8::to_ascii_lowercase).collect::<Vec<_>>();
            self.ruleset
                .response_body_mime_types
                .iter()
                .any(|mime| mime.as_bytes() == normalized)
        })
    }
    /// Elapsed process CPU seconds since this transaction was created.
    ///
    /// This is process-wide CPU time (not wall time); precision is limited by
    /// the platform clock and `f64`. Clock read errors are returned as typed
    /// transaction errors.
    pub fn elapsed_cpu_seconds(&self) -> Result<f64, TransactionError> {
        let start = self
            .process_cpu_start
            .map_err(TransactionError::ProcessClock)?;
        let now =
            crate::process_clock::process_cpu_seconds().map_err(TransactionError::ProcessClock)?;
        Ok((now - start).max(0.0))
    }

    /// Read-only labels added by matched custom actions.
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Selected supported request body processor, or an empty string.
    pub fn request_body_processor(&self) -> &str {
        &self.request_body_processor
    }

    /// Whether the selected body processor reported an error in this transaction.
    pub fn request_body_error(&self) -> bool {
        self.request_body_error
    }

    /// The distinct request-body processor status for host readback.
    ///
    /// `None` represents the native empty value when no applicable processor
    /// status was written; `Some(false)` and `Some(true)` represent `0` and
    /// `1`, respectively. This is independent from [`Self::request_body_error`].
    pub fn request_body_processor_error(&self) -> Option<bool> {
        self.state.request_body_processor_error()
    }

    /// Diagnostic returned by the selected request-body parser, if any.
    pub fn request_body_error_message(&self) -> Option<&str> {
        self.request_body_error_message.as_deref()
    }

    /// Parsed request-body arguments, available after request body processing.
    ///
    /// This includes ordinary multipart text fields, not just URL-encoded fields.
    /// Each [`OwnedArgument`] exposes its name and value as bytes through
    /// [`ArgumentBytes::as_bytes`], retaining field order, repeated names, and
    /// empty values. For multipart text fields, these names also supply the
    /// rule-level `MULTIPART_NAME` collection. This slice is a Rust host view,
    /// not a general SecLang variable selector or a native host API guarantee.
    /// Returns `None` when no body arguments have been parsed.
    ///
    /// ```
    /// use modsec::{Engine, Header, Request};
    /// let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess On").unwrap();
    /// let headers = [Header {
    ///     name: b"Content-Type",
    ///     value: b"multipart/form-data; boundary=herbs",
    /// }];
    /// let body = b"--herbs\r\nContent-Disposition: form-data; name=\"mint\"\r\n\r\ngreen\r\n--herbs--\r\n";
    /// let mut tx = rules.transaction(
    ///     Request::new("POST").with_headers(&headers).with_request_body(body)
    /// );
    /// assert!(tx.request_body_arguments().is_none());
    /// tx.process_request_headers().unwrap();
    /// tx.process_request_body().unwrap();
    /// let fields = tx.request_body_arguments().unwrap();
    /// assert_eq!(fields[0].name.as_bytes(), b"mint");
    /// assert_eq!(fields[0].value.as_bytes(), b"green");
    /// ```
    pub fn request_body_arguments(&self) -> Option<&[OwnedArgument<'r>]> {
        self.request_body_arguments.as_deref()
    }

    /// Raw headers for a parsed multipart text field at its argument index,
    /// preserving bytes, order, and repeated lines. Returns None for other
    /// body argument sources, fields without headers, or an invalid index.
    pub fn request_body_argument_part_headers(&self, index: usize) -> Option<&'r [u8]> {
        self.request_body_part_headers
            .as_deref()?
            .get(index)
            .copied()
            .flatten()
    }
    /// Access this transaction's shared persistent collection store.
    /// The store is shared across transactions from this ruleset, but not
    /// across separately loaded rulesets; TX variables remain transaction-local.
    pub fn collections(&self) -> &collections::CollectionStore {
        &self.collections
    }
    /// Bind this transaction to a literal RESOURCE key in its ruleset's shared store.
    /// The handle is safe to retain for this transaction; other transactions from
    /// cloned rulesets share its values, while independently loaded rulesets do not.
    pub fn bind_resource(
        &self,
        key: impl Into<String>,
    ) -> Result<collections::ResourceBinding, collections::ResourceBindingError> {
        self.ruleset.resource_collection.bind(key)
    }
    /// The transaction-local RESOURCE collection key selected by `initcol:resource=...`.
    pub fn resource_collection_key(&self) -> Option<&str> {
        self.resource_collection_key.as_deref()
    }
    /// The transaction-local IP collection key selected by `initcol:ip=...`.
    pub fn ip_collection_key(&self) -> Option<&str> {
        self.ip_collection_display_key.as_deref()
    }
    /// Return the ordered rule-message records produced by this transaction.
    pub fn messages(&self) -> &[RuleMessage] {
        &self.messages
    }

    /// Return ordinary records saved for the native-compatible host channels.
    /// Both native retained-message and callback channels use the delivery gate
    /// at the record commit boundary. Standalone positive multiMatch request
    /// rounds commit before the final ordered log actions. Audit relevance is a separate policy flag. This trial covers only
    /// ordinary unchained records and logged chain completions/interior rounds,
    /// not disruptive messages or audit-only chain behavior.
    /// Legacy [`Self::messages`] remains a separate view. Its ordinary log-delivery
    /// callback honors the same commit-time delivery gate.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load(concat!(
    ///     "SecRuleEngine On\n",
    ///     "SecRule REQUEST_METHOD \"@streq GET\" \"id:991653,phase:1,pass,nolog,auditlog,msg:'apple'\"\n",
    /// )).unwrap();
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.process_request_headers().unwrap();
    /// assert!(tx.messages().is_empty());
    /// let (_, channels) = tx.message_visibility().next().unwrap();
    /// assert!(channels.server_log && channels.audit_retained);
    /// assert!(channels.audit_logging_enabled);
    /// ```
    pub fn message_visibility(
        &self,
    ) -> impl Iterator<Item = (&RuleMessage, RuleMessageVisibility)> {
        self.state
            .ordinary_retained
            .iter()
            .enumerate()
            .map(|(index, message)| {
                (
                    message,
                    RuleMessageVisibility {
                        server_log: self
                            .state
                            .ordinary_server_log
                            .get(index)
                            .copied()
                            .unwrap_or(false),
                        audit_logging_enabled: message.audit_logging != Some(false),
                        audit_retained: true,
                    },
                )
            })
    }

    /// Whether a retained occurrence was marked disruptive by a runtime action.
    ///
    /// The index is into [`Self::retained_messages`], not [`Self::messages`].
    /// A later `pass` update can cancel an intervention without clearing this
    /// marker. It does not imply a current intervention or server-log delivery.
    /// Returns `None` for an out-of-range index.
    pub fn retained_message_is_disruptive(&self, index: usize) -> Option<bool> {
        self.state
            .audit_message_facts
            .get(index)
            .map(|facts| facts.disruptive)
    }

    /// Ordered ordinary records saved for the native-compatible host channels.
    /// Unlike `messages()`, these include audit-only records and exclude records
    /// whose commit-time delivery gate disables saving. Positive standalone
    /// multiMatch request rounds may be saved before final log actions run.
    /// Non-disruptive unchained multiMatch records retain each successful round
    /// separately, including its local match/capture context and TX effects.
    pub fn retained_messages(&self) -> &[RuleMessage] {
        &self.state.ordinary_retained
    }

    /// Return original expanded bytes for a retained ordinary logdata value.
    /// Supports retained logdata from ordinary rules in any phase. Returns `None`
    /// for an invalid index, absent logdata, or unsupported message path.
    /// This is distinct from the display-oriented `RuleMessage::logdata` string.
    pub fn message_logdata_bytes(&self, index: usize) -> Option<&[u8]> {
        let retained = self.message_logdata_bytes.get(index)?.as_deref()?;
        if retained.is_empty() {
            self.messages
                .get(index)?
                .logdata
                .as_deref()
                .map(str::as_bytes)
        } else {
            Some(retained)
        }
    }
    /// Return original expanded bytes for a retained ordinary phase-1 `msg`, indexed by occurrence.
    /// Returns `None` when the message is absent, unsupported, or the index is invalid.
    /// The compatibility display string in [`RuleMessage::message`] is unchanged.
    pub fn message_text_bytes(&self, index: usize) -> Option<&[u8]> {
        self.message_text_bytes.get(index)?.as_deref()
    }

    /// Original expanded tag octets for an ordinary retained message in phases 1–5.
    ///
    /// Tag occurrences preserve rule order and duplicates. `Some(&[])` means
    /// that the message was retained with no tags; a tag expanding to empty
    /// bytes is represented by `Some(&[b""])`. `None` identifies an invalid
    /// occurrence or a phase-zero/unsupported message.
    /// The `RuleMessage::tags` strings remain display projections.
    ///
    /// # Examples
    /// ```
    /// use modsec::{Engine, Outcome, Request};
    /// let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:1,phase:1,pass,log,msg:'fruit',tag:'pear',tag:'pear'\"\n").unwrap();
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    /// assert_eq!(tx.message_tag_bytes(0), Some(&[b"pear".to_vec(), b"pear".to_vec()][..]));
    /// assert_eq!(tx.message_tag_bytes(1), None);
    /// ```
    /// The outer slice is in tag occurrence order (duplicates included). Returns
    /// `None` when no supported record exists; an empty tag list is `Some(&[])`.
    pub fn message_tag_bytes(&self, index: usize) -> Option<&[Vec<u8>]> {
        self.message_tag_bytes.get(index)?.as_deref()
    }

    /// Return the typed explanation associated with a recorded message.
    /// Unsupported explanations are `None`; index follows [`Transaction::messages`].
    ///
    /// ```
    /// use modsec::{Engine, MatchReason, Request};
    /// let rules = Engine.load("SecRuleEngine On\nSecRule ARGS:fruit \"@contains pear\" \"id:42,phase:1,pass,log\"\n")?;
    /// let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?fruit=ripepearpear"));
    /// tx.process_request_headers()?;
    /// if let Some(MatchReason::ArgumentSubstring(facts)) = tx.message_match_reason(0) {
    ///     assert_eq!(facts.reference(), "o4,4v18,12");
    /// } else { panic!("expected supported argument match"); }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn message_match_reason(&self, index: usize) -> Option<&MatchReason> {
        self.message_match_reasons
            .get(index)
            .and_then(Option::as_ref)
    }

    /// Return transaction-owned attribution parallel to [`Self::messages`].
    pub fn message_contexts(&self) -> &[RuleMessageContext] {
        &self.message_contexts
    }

    /// Final host-side audit selection after `process_logging`; this engine
    /// does not write files or invoke an audit sink.
    pub fn audit_decision(&self) -> Option<bool> {
        self.audit_decision
    }

    /// Return the selected audit section view after logging processing.
    /// Parts A and Z are mandatory. B, C, E, F, and H expose available
    /// request headers/body, response body/headers, and matched-rule messages.
    /// Body sections borrow the host-attached body, independently of body
    /// processing access settings. An unattached body is `None`; empty attached
    /// bodies are `Some(&[])`. No audit sink is written.
    pub fn audit_sections(&self) -> Option<Vec<AuditLogSection<'_>>> {
        if self.audit_decision != Some(true) {
            return None;
        }
        let requested = self
            .audit_parts
            .as_ref()
            .unwrap_or(&self.ruleset.audit_log_parts);
        // v3.0.17 serial output is canonical regardless of directive order;
        // preserve that observable ordering in this host-side projection.
        let parts = [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::C,
            AuditLogPart::D,
            AuditLogPart::E,
            AuditLogPart::F,
            AuditLogPart::G,
            AuditLogPart::H,
            AuditLogPart::I,
            AuditLogPart::J,
            AuditLogPart::K,
            AuditLogPart::Z,
        ]
        .into_iter()
        .filter(|part| {
            matches!(part, AuditLogPart::A | AuditLogPart::Z) || requested.contains(part)
        })
        .collect::<Vec<_>>();
        Some(
            parts
                .into_iter()
                .map(|part| AuditLogSection {
                    part,
                    request_headers: (part == AuditLogPart::B).then_some(self.request.headers()),
                    response_headers: (part == AuditLogPart::F)
                        .then(|| self.request.response_headers())
                        .flatten(),
                    request_body: (part == AuditLogPart::C)
                        .then(|| self.request_body())
                        .flatten(),
                    response_body: (part == AuditLogPart::E)
                        .then(|| self.response_body())
                        .flatten(),
                    request_method: (part == AuditLogPart::B).then(|| self.method()),
                    request_uri: (part == AuditLogPart::B).then(|| self.request_uri()),
                    request_protocol: (part == AuditLogPart::B).then(|| self.protocol()).flatten(),
                    response_protocol: (part == AuditLogPart::F)
                        .then(|| self.response_protocol())
                        .flatten(),
                    response_status: (part == AuditLogPart::F)
                        .then(|| self.response_status())
                        .flatten(),
                    messages: (part == AuditLogPart::H).then_some(self.retained_messages()),
                    message_logdata_bytes: (part == AuditLogPart::H)
                        .then_some(self.state.ordinary_logdata.as_slice()),
                    producer_components: (part == AuditLogPart::H)
                        .then_some(self.ruleset.component_signatures.as_slice()),
                })
                .collect(),
        )
    }

    /// Return an engine-materialized view of the selected ordinary audit facts.
    ///
    /// The view becomes available only after [`Transaction::process_logging`]
    /// has finalized an eligible decision. Only selected, currently supported
    /// sections are present; unsupported sections are omitted, not fabricated.
    /// This does not serialize bytes or change audit routing. All fact data is
    /// borrowed from this transaction. Selected H exposes occurrence-aligned
    /// phase context and original expanded message/logdata/tag bytes; unavailable
    /// values remain distinct from available empty bytes, and repeated tags stay ordered.
    ///
    /// ```
    /// let rules = modsec::Engine
    ///     .load("SecAuditEngine On\nSecAuditLogParts BF\nSecRuleEngine On\n")
    ///     .unwrap();
    /// let mut tx = rules.transaction(
    ///     modsec::Request::with_uri(b"GET", b"/fruit")
    ///         .with_protocol(b"HTTP/1.1")
    ///         .with_response_protocol(b"HTTP/2")
    ///         .with_response_status(200),
    /// );
    /// assert!(tx.finalized_audit_record().is_none());
    /// tx.process_request_headers().unwrap();
    /// tx.process_logging().unwrap();
    /// let view = tx.finalized_audit_record().unwrap();
    /// let request = view.sections.iter().find(|s| s.part == modsec::AuditLogPart::B).unwrap();
    /// assert_eq!(request.request_method, Some(&b"GET"[..]));
    /// assert_eq!(request.request_uri, Some(&b"/fruit"[..]));
    /// assert_eq!(request.request_protocol, Some(&b"HTTP/1.1"[..]));
    /// let response = view.sections.iter().find(|s| s.part == modsec::AuditLogPart::F).unwrap();
    /// assert_eq!(response.response_protocol, Some(&b"HTTP/2"[..]));
    /// assert_eq!(response.response_status, Some(200));
    /// ```
    pub fn finalized_audit_record(&self) -> Option<FinalizedAuditRecord<'_>> {
        let sections = self.audit_sections()?;
        Some(FinalizedAuditRecord {
            sections,
            request_headers_processed: self.processed,
            response_headers_processed: self.response_headers_processed,
            logging_processed: self.logging_processed,
        })
    }

    /// Serialize a finalized ordinary transaction as a compact native-shaped JSON object in memory.
    /// This bounded API supports ordinary A/B/C/E/F/H/Z projections;
    /// D/G/I/J/K select no JSON fields, matching native JSON. No destination
    /// is opened and no sink is called. `transaction_id` supplies `unique_id`,
    /// `boundary` supplies deployment `server_id`, and `timestamp` supplies
    /// `time_stamp`; mandatory request/response and connection facts come from
    /// this transaction. JSON strings use standard escaping.
    ///
    /// ```
    /// use modsec::{AuditTextContext, Engine, Header, Request};
    /// let rules = Engine.load("SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AZ\n")?;
    /// let headers = [Header { name: b"Host", value: b"basket.invalid" }];
    /// let request = Request::with_uri(b"GET", b"/fruit").with_headers(&headers)
    ///     .with_protocol(b"HTTP/1.1").with_response_status(200)
    ///     .with_remote_addr(b"192.0.2.1")
    ///     .with_remote_port(b"1234").with_server_addr(b"192.0.2.2")
    ///     .with_server_port(b"80");
    /// let mut tx = rules.transaction(request);
    /// tx.process_request_headers()?;
    /// tx.process_logging()?;
    /// let json = tx.serialize_audit_json(AuditTextContext {
    ///     transaction_id: "fruit-1", boundary: "unused", timestamp: "20261217-120000",
    /// })?.unwrap();
    /// assert!(json.starts_with(b"{\"transaction\":{\"client_ip\":\"192.0.2.1\""));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn serialize_audit_json(
        &self,
        context: AuditTextContext<'_>,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        self.serialize_audit_json_inner(context, self.protocol(), false)
    }

    pub(crate) fn serialize_configured_audit_json(
        &self,
        context: AuditTextContext<'_>,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        self.serialize_audit_json_inner(
            context,
            self.protocol()
                .map(|p| p.strip_prefix(b"HTTP/").unwrap_or(p)),
            true,
        )
    }

    fn serialize_audit_json_inner(
        &self,
        context: AuditTextContext<'_>,
        protocol: Option<&[u8]>,
        native_initial_facts: bool,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        if self.ruleset.audit_log_format != AuditLogFormat::Json {
            return Err(AuditTextError::UnsupportedFormatSelection(
                self.ruleset.audit_log_format,
            ));
        }
        if self.processing_failed || self.finalized_audit_record().is_none() {
            return Ok(None);
        }
        let Some(facts) = self.finalized_audit_record() else {
            return Ok(None);
        };
        // Native JSON has no fields for D/G/I/J/K. These selections are
        // intentionally inert, unlike Native's framed empty sections.
        // Configured writers mirror v3.0.17's constructor state when the host
        // omitted processConnection: empty addresses and zero ports. Do not
        // replace present (even invalid) facts or relax the explicit-context API.
        let (Some(remote_addr), Some(remote_port), Some(server_addr), Some(server_port)) = (
            self.remote_addr().or(native_initial_facts.then_some(b"")),
            self.remote_port().or(native_initial_facts.then_some(b"0")),
            self.server_addr().or(native_initial_facts.then_some(b"")),
            self.server_port().or(native_initial_facts.then_some(b"0")),
        ) else {
            return Err(AuditTextError::IncompleteConnectionFacts);
        };
        // Native v3 JSON serializes its current transaction fields even when
        // the connector has not supplied response metadata. Its constructor
        // state is an empty request protocol, server address as hostname, and
        // HTTP status 200; mirror those defaults only for configured logging.
        let (Some(protocol), Some(hostname), Some(status)) = (
            protocol.or(native_initial_facts.then_some(b"".as_slice())),
            self.server_name()
                .or(native_initial_facts.then_some(server_addr)),
            self.response_status()
                .or(native_initial_facts.then_some(200)),
        ) else {
            return Err(AuditTextError::MissingSectionFacts(AuditLogPart::A));
        };
        let method = self.method();
        let uri = self.request_uri();
        if context.transaction_id.is_empty()
            || context.timestamp.is_empty()
            || [remote_addr, remote_port, server_addr, server_port]
                .iter()
                .any(|v| std::str::from_utf8(v).is_err())
        {
            return Err(AuditTextError::InvalidContext);
        }
        fn quoted(out: &mut String, value: &str) {
            out.push('"');
            for c in value.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if c.is_control() => {
                        use std::fmt::Write;
                        let _ = write!(out, "\\u{:04x}", c as u32);
                    }
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        let values = [
            std::str::from_utf8(remote_addr).map_err(|_| AuditTextError::InvalidContext)?,
            std::str::from_utf8(remote_port).map_err(|_| AuditTextError::InvalidContext)?,
            std::str::from_utf8(server_addr).map_err(|_| AuditTextError::InvalidContext)?,
            std::str::from_utf8(server_port).map_err(|_| AuditTextError::InvalidContext)?,
        ];
        if context.boundary.is_empty()
            || context.transaction_id.is_empty()
            || context.timestamp.is_empty()
        {
            return Err(AuditTextError::InvalidContext);
        }
        let client_port = values[1]
            .parse::<u16>()
            .map_err(|_| AuditTextError::InvalidContext)?;
        let host_port = values[3]
            .parse::<u16>()
            .map_err(|_| AuditTextError::InvalidContext)?;
        let method = std::str::from_utf8(method).map_err(|_| AuditTextError::InvalidContext)?;
        let uri = std::str::from_utf8(uri).map_err(|_| AuditTextError::InvalidContext)?;
        let protocol = std::str::from_utf8(protocol).map_err(|_| AuditTextError::InvalidContext)?;
        let hostname = std::str::from_utf8(hostname).map_err(|_| AuditTextError::InvalidContext)?;
        let mut out = String::from("{\"transaction\":{\"client_ip\":");
        quoted(&mut out, values[0]);
        out.push_str(",\"time_stamp\":");
        quoted(&mut out, context.timestamp);
        out.push_str(",\"server_id\":");
        quoted(&mut out, context.boundary);
        out.push_str(&format!(",\"client_port\":{client_port},\"host_ip\":"));
        quoted(&mut out, values[2]);
        out.push_str(&format!(",\"host_port\":{host_port},\"unique_id\":"));
        quoted(&mut out, context.transaction_id);
        out.push_str(if self.request_headers_intervened {
            ",\"is_interrupted\":true,\"request\":{\"method\":"
        } else {
            ",\"is_interrupted\":false,\"request\":{\"method\":"
        });
        quoted(&mut out, method);
        out.push_str(",\"http_version\":");
        quoted(&mut out, protocol);
        out.push_str(",\"hostname\":");
        quoted(&mut out, hostname);
        out.push_str(",\"uri\":");
        quoted(&mut out, uri);
        if facts.sections.iter().any(|s| s.part == AuditLogPart::C) {
            let body = facts
                .sections
                .iter()
                .find(|s| s.part == AuditLogPart::C)
                .and_then(|s| s.request_body)
                .unwrap_or_default();
            let body = self
                .request_body_decision
                .filter(|decision| {
                    decision.inspection_enabled()
                        && decision.exceeds_limit()
                        && self.ruleset.request_body_policy.action
                            == request_body::BodyLimitAction::ProcessPartial
                })
                .map_or(body, |decision| decision.inspected_body());
            let body = std::str::from_utf8(body).map_err(|_| AuditTextError::InvalidContext)?;
            // Native JSON decodes request bodies as text and writes line breaks
            // using visible hexadecimal escapes, unlike response bodies.
            let body = body.replace("\r", "\\x0d").replace("\n", "\\x0a");
            out.push_str(",\"body\":");
            quoted(&mut out, &body);
        }
        if facts.sections.iter().any(|s| s.part == AuditLogPart::B) {
            out.push_str(",\"headers\":{");
            for (index, header) in native_header_order(self.request.headers())
                .iter()
                .enumerate()
            {
                if index != 0 {
                    out.push(',');
                }
                // Request headers use native's printable-ASCII projection,
                // including visible hexadecimal escapes for non-ASCII octets.
                fn printable(bytes: &[u8]) -> String {
                    use std::fmt::Write;
                    let mut text = String::new();
                    for &byte in bytes {
                        if (32..=126).contains(&byte) {
                            text.push(char::from(byte));
                        } else {
                            let _ = write!(text, "\\x{byte:02x}");
                        }
                    }
                    text
                }
                quoted(&mut out, &printable(header.name));
                out.push(':');
                quoted(&mut out, &printable(header.value));
            }
            out.push('}');
        }
        out.push_str("},\"response\":{");
        if facts.sections.iter().any(|s| s.part == AuditLogPart::E) {
            let body = facts
                .sections
                .iter()
                .find(|s| s.part == AuditLogPart::E)
                .and_then(|s| s.response_body)
                .unwrap_or_default();
            // Native audit JSON reflects ModSecurity's selected response-media
            // projection, not the host's complete response bytes. An unselected
            // Content-Type still serializes the response body field as empty.
            let body = if !self.response_body_is_selected() {
                &body[..0]
            } else if self.ruleset.response_body_access
                && self.ruleset.response_body_limit > 0
                && body.len() > self.ruleset.response_body_limit
                && self.ruleset.response_body_limit_action
                    == request_body::BodyLimitAction::ProcessPartial
            {
                self.retained_response_body()
                    .filter(|retained| retained.len() < body.len())
                    .unwrap_or(body)
            } else {
                body
            };
            let body = std::str::from_utf8(body).map_err(|_| AuditTextError::InvalidContext)?;
            out.push_str("\"body\":");
            quoted(&mut out, body);
        }
        if facts.sections.iter().any(|s| s.part == AuditLogPart::E) {
            out.push(',');
        }
        out.push_str("\"http_code\":");
        out.push_str(&status.to_string());
        if facts.sections.iter().any(|s| s.part == AuditLogPart::F) {
            let headers = self
                .request
                .response_headers()
                // Native's response-header collection starts empty, even when
                // the host never adds a header. Explicit-context calls remain strict.
                .or(native_initial_facts.then_some(&[]))
                .ok_or(AuditTextError::MissingSectionFacts(AuditLogPart::F))?;
            out.push_str(",\"headers\":{");
            for (index, header) in native_header_order(headers).iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                let name =
                    std::str::from_utf8(header.name).map_err(|_| AuditTextError::InvalidContext)?;
                let value = std::str::from_utf8(header.value)
                    .map_err(|_| AuditTextError::InvalidContext)?;
                quoted(&mut out, name);
                out.push(':');
                quoted(&mut out, value);
            }
            out.push('}');
        }
        out.push('}');
        if facts.sections.iter().any(|s| s.part == AuditLogPart::H) {
            self.append_audit_json_h(&mut out)?;
        }
        out.push_str("}}\n");
        Ok(Some(out.into_bytes()))
    }

    /// Return finalized per-occurrence message evidence without extending
    /// `AuditLogSection`'s public struct-literal requirements.
    ///
    /// The result is available only after logging finalized an eligible record.
    /// H selection is explicit; all slices borrow retained transaction storage.
    /// Repeated calls return the same occurrence ordering and values. `None`
    /// means H was not selected; selected H with no messages has `Some(&[])`.
    /// Per-occurrence optional byte values retain unavailable versus available
    /// empty data.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load(concat!(
    ///     "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\n",
    ///     "SecAuditLogParts H\n",
    ///     "SecRule REQUEST_METHOD \"@streq GET\" \"id:991,phase:1,pass,log,msg:'pear',tag:'ripe'\"\n",
    /// )).unwrap();
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.process_request_headers().unwrap();
    /// tx.process_logging().unwrap();
    /// let messages = tx.finalized_audit_messages().unwrap();
    /// assert!(messages.selected);
    /// assert_eq!(messages.contexts.unwrap()[0].phase, 1);
    /// assert_eq!(messages.text_bytes.unwrap()[0].as_deref(), Some(b"pear".as_slice()));
    /// assert_eq!(messages.tag_bytes.unwrap()[0].as_deref(), Some(&[b"ripe".to_vec()][..]));
    /// ```
    pub fn finalized_audit_messages(&self) -> Option<FinalizedAuditMessages<'_>> {
        self.finalized_audit_record()?;
        let selected = self
            .audit_parts
            .as_ref()
            .unwrap_or(&self.ruleset.audit_log_parts)
            .contains(&AuditLogPart::H);
        Some(FinalizedAuditMessages {
            selected,
            messages: selected.then_some(self.retained_messages()),
            contexts: selected.then_some(self.message_contexts.as_slice()),
            text_bytes: selected.then_some(self.message_text_bytes.as_slice()),
            tag_bytes: selected.then_some(self.message_tag_bytes.as_slice()),
            logdata_bytes: selected.then_some(self.state.ordinary_logdata.as_slice()),
        })
    }

    /// Return byte-preserving ordinary error/log occurrences with explicit
    /// transaction, phase, rule, and source association. Records are in delivery
    /// order. Unlike [`Transaction::ordinary_server_log_text`], this API does
    /// not attempt to emulate a particular logger's wording and supports every
    /// retained message for which the ordinary channel was actually delivered.
    /// Missing optional message/data bytes remain `None`; no values are inferred.
    pub fn ordinary_log_records(&self) -> Vec<OrdinaryLogRecord<'_>> {
        self.retained_messages()
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                self.state
                    .ordinary_server_log
                    .get(*i)
                    .copied()
                    .unwrap_or(false)
            })
            .map(|(i, message)| {
                let context = self.message_contexts.get(i);
                let facts = self.state.audit_message_facts.get(i);
                OrdinaryLogRecord {
                    transaction_id: context
                        .map_or_else(|| self.observer_transaction_id(), |c| c.transaction_id),
                    phase: context.map_or_else(|| facts.map_or(0, |f| f.phase), |c| c.phase),
                    rule_id: message.rule_id,
                    origin: facts.and_then(|f| f.origin.as_ref()),
                    message: self.message_text_bytes.get(i).and_then(Option::as_deref),
                    data: self
                        .state
                        .ordinary_logdata
                        .get(i)
                        .and_then(Option::as_deref),
                }
            })
            .collect()
    }

    /// Failed public phase calls in invocation order. Existing observer callbacks
    /// are delivered synchronously; this owned copy remains available afterward.
    pub fn transaction_errors(&self) -> &[TransactionErrorEvent] {
        &self.transaction_errors
    }

    /// Serialize the selected record as in-memory bytes, without routing or I/O.
    /// This bounded increment supports selected A/Z framing, B/F headers, and
    /// C/E host-attached body bytes. Other selected parts remain explicit errors.
    /// Invoke after logging finalization. It deliberately does not claim
    /// the complete v3 serial A-section metadata layout. Context identifiers
    /// and boundary are limited to 128 ASCII graphic bytes each, bounding
    /// context-derived output allocation (apart from engine facts).
    pub fn serialize_audit_text(
        &self,
        context: AuditTextContext<'_>,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        self.serialize_audit_text_with_native_f_protocol(context, false, false)
    }

    /// Serialize the same bounded in-memory record while matching Native v3's
    /// response start-line protocol selection: use the supplied request
    /// protocol for F. The legacy serializer remains available unchanged.
    /// This path requires a known request protocol when F is selected; it does
    /// not infer a protocol from response metadata.
    pub fn serialize_audit_text_native(
        &self,
        context: AuditTextContext<'_>,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        self.serialize_audit_text_with_native_f_protocol(context, true, false)
    }

    fn serialize_audit_text_with_native_f_protocol(
        &self,
        context: AuditTextContext<'_>,
        native_f_protocol: bool,
        serial_parts: bool,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        // The legacy text view retains its ordinary-only contract. Native
        // Serial logging also records intervened transactions once the host has
        // supplied the selected section facts; intervention is not a failure.
        if (self.request_headers_intervened && !serial_parts) || self.processing_failed {
            return Ok(None);
        }
        let Some(facts) = self.finalized_audit_record() else {
            return Ok(None);
        };
        let valid_id =
            |s: &str| !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_graphic());
        let valid_boundary = valid_id(context.boundary) && !context.boundary.contains("--");
        if !valid_boundary
            || !valid_id(context.transaction_id)
            || context.timestamp.len() != 15
            || !context.timestamp.bytes().enumerate().all(|(i, b)| {
                if i == 8 {
                    b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            })
        {
            return Err(AuditTextError::InvalidContext);
        }
        if let Some(part) = facts.sections.iter().map(|s| s.part).find(|p| {
            !matches!(
                p,
                AuditLogPart::A
                    | AuditLogPart::B
                    | AuditLogPart::F
                    | AuditLogPart::H
                    | AuditLogPart::Z
            ) && !serial_parts
        }) {
            return Err(AuditTextError::UnsupportedSection(part));
        }
        let (Some(remote_addr), Some(remote_port), Some(server_addr), Some(server_port)) = (
            self.remote_addr(),
            self.remote_port(),
            self.server_addr(),
            self.server_port(),
        ) else {
            return Err(AuditTextError::IncompleteConnectionFacts);
        };
        let fields = [remote_addr, remote_port, server_addr, server_port];
        if fields
            .iter()
            .any(|value| value.is_empty() || !value.iter().all(u8::is_ascii_graphic))
        {
            return Err(AuditTextError::InvalidContext);
        }
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"--");
        bytes.extend_from_slice(context.boundary.as_bytes());
        bytes.extend_from_slice(b"-A--\n");
        bytes.extend_from_slice(context.timestamp.as_bytes());
        bytes.push(b' ');
        bytes.extend_from_slice(context.transaction_id.as_bytes());
        if let Some(unique_id) = self.unique_id() {
            if unique_id.is_empty() || !unique_id.iter().all(u8::is_ascii_graphic) {
                return Err(AuditTextError::InvalidContext);
            }
            bytes.push(b' ');
            bytes.extend_from_slice(unique_id);
        }
        for field in fields {
            bytes.push(b' ');
            bytes.extend_from_slice(field);
        }
        bytes.push(b'\n');
        for section in &facts.sections {
            match section.part {
                AuditLogPart::B => {
                    let (Some(method), Some(uri), Some(protocol), Some(headers)) = (
                        section.request_method,
                        section.request_uri,
                        section.request_protocol,
                        section.request_headers,
                    ) else {
                        return Err(AuditTextError::MissingSectionFacts(AuditLogPart::B));
                    };
                    bytes.extend_from_slice(method);
                    bytes.push(b' ');
                    bytes.extend_from_slice(uri);
                    bytes.push(b' ');
                    bytes.extend_from_slice(protocol);
                    bytes.push(b'\n');
                    for header in native_header_order(headers) {
                        bytes.extend_from_slice(header.name);
                        bytes.extend_from_slice(b": ");
                        bytes.extend_from_slice(header.value);
                        bytes.push(b'\n');
                    }
                    bytes.push(b'\n');
                }
                AuditLogPart::C | AuditLogPart::E => {
                    let body = if section.part == AuditLogPart::C {
                        section.request_body
                    } else {
                        section.response_body
                    };
                    let Some(body) = body else { continue };
                    if body.is_empty() {
                        continue;
                    }
                    bytes.extend_from_slice(body);
                    bytes.push(b'\n');
                }
                AuditLogPart::F => {
                    let (Some(protocol), Some(status), Some(headers)) = (
                        if native_f_protocol {
                            self.protocol()
                        } else {
                            section.response_protocol
                        },
                        section.response_status,
                        section.response_headers,
                    ) else {
                        return Err(AuditTextError::MissingSectionFacts(AuditLogPart::F));
                    };
                    let protocol = if native_f_protocol {
                        self.protocol()
                            .ok_or(AuditTextError::MissingSectionFacts(AuditLogPart::F))?
                    } else {
                        protocol
                    };
                    bytes.extend_from_slice(protocol);
                    bytes.push(b' ');
                    bytes.extend_from_slice(status.to_string().as_bytes());
                    bytes.push(b'\n');
                    for header in native_header_order(headers) {
                        bytes.extend_from_slice(header.name);
                        bytes.extend_from_slice(b": ");
                        bytes.extend_from_slice(header.value);
                        bytes.push(b'\n');
                    }
                    bytes.push(b'\n');
                }
                AuditLogPart::H => {
                    bytes.extend_from_slice(b"--");
                    bytes.extend_from_slice(context.boundary.as_bytes());
                    bytes.extend_from_slice(b"-H--\n");
                    bytes.extend_from_slice(&self.audit_h_text(context.transaction_id));
                    bytes.push(b'\n');
                }
                _ => {}
            }
        }
        bytes.extend_from_slice(b"--");
        bytes.extend_from_slice(context.boundary.as_bytes());
        bytes.extend_from_slice(b"-Z--\n");
        apply_audit_log_prefix(&mut bytes, &self.ruleset.audit_log_prefix);
        Ok(Some(bytes))
    }

    /// Serialize supported selected Native Serial sections, including nonempty
    /// request/response body sections C/E and framing A/Z. Native D/G/I/J/K
    /// are emitted as empty framed sections, matching v3.0.17 placeholders.
    /// Body bytes are emitted
    /// only when selected and attached; empty or absent bodies are omitted. The
    /// legacy text adapter remains separate and keeps its typed unsupported
    /// section contract. Uses this transaction's effective identity, never a
    /// separately supplied mutable ID. An explicitly supplied unique ID takes
    /// precedence; otherwise use `transaction_with_correlation`.
    /// Finalized selected records remain available after a header intervention;
    /// the host must still supply every required selected section fact. F uses
    /// the request protocol bytes, matching Native v3, not response protocol.
    /// This does not resume rules or alter the intervention. Legacy text and
    /// JSON serializer eligibility remain unchanged.
    /// The timestamp and offset remain explicit host facts. No clock is sampled
    /// and no timezone is guessed. Native-shaped delimiters and blank lines
    /// follow the bounded native observation; the boundary is caller supplied.
    ///
    /// ```
    /// use modsec::{AuditSerialContext, AuditTimeProvenance, Engine, Request};
    /// let rules = Engine.load("SecAuditEngine On\nSecAuditLogParts AZ\n")?;
    /// let request = Request::new("GET")
    ///     .with_remote_addr(b"192.0.2.1").with_remote_port(b"1234")
    ///     .with_server_addr(b"192.0.2.2").with_server_port(b"80");
    /// let mut tx = rules.transaction_with_correlation(request)?;
    /// tx.process_request_headers()?;
    /// tx.process_logging()?;
    /// let record = tx.serialize_audit_serial(AuditSerialContext {
    ///     boundary: "fruitbnd", timestamp: "17/Dec/2026:12:00:00",
    ///     utc_offset_minutes: 0, time_provenance: AuditTimeProvenance::Synthetic,
    /// })?.expect("eligible record");
    /// assert!(record.windows(5).any(|bytes| bytes == b"+0000"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn serialize_audit_serial(
        &self,
        context: AuditSerialContext<'_>,
    ) -> Result<Option<Vec<u8>>, AuditTextError> {
        if self.processing_failed || self.finalized_audit_record().is_none() {
            return Ok(None);
        }
        let Some(identity) = self.correlation_id() else {
            return Err(AuditTextError::MissingTransactionIdentity);
        };
        if context.utc_offset_minutes.unsigned_abs() > 14 * 60 {
            return Err(AuditTextError::InvalidContext);
        }
        let identity = std::str::from_utf8(identity).map_err(|_| AuditTextError::InvalidContext)?;
        let iso_timestamp =
            audit_timestamp_to_iso(context.timestamp).ok_or(AuditTextError::InvalidContext)?;
        let base = self.serialize_audit_text_with_native_f_protocol(
            AuditTextContext {
                transaction_id: identity,
                boundary: context.boundary,
                timestamp: &iso_timestamp,
            },
            true,
            true,
        )?;
        let Some(_validated_legacy_projection) = base else {
            return Ok(None);
        };
        let sign = if context.utc_offset_minutes < 0 {
            b'-'
        } else {
            b'+'
        };
        let offset = context.utc_offset_minutes.unsigned_abs();
        let suffix = format!("{}{:02}{:02}", char::from(sign), offset / 60, offset % 60);
        let (Some(remote_addr), Some(remote_port), Some(server_addr), Some(server_port)) = (
            self.remote_addr(),
            self.remote_port(),
            self.server_addr(),
            self.server_port(),
        ) else {
            return Err(AuditTextError::IncompleteConnectionFacts);
        };
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"---");
        bytes.extend_from_slice(context.boundary.as_bytes());
        bytes.extend_from_slice(b"---A--\n[");
        bytes.extend_from_slice(context.timestamp.as_bytes());
        bytes.push(b' ');
        bytes.extend_from_slice(suffix.as_bytes());
        bytes.extend_from_slice(b"] ");
        bytes.extend_from_slice(identity.as_bytes());
        for field in [remote_addr, remote_port, server_addr, server_port] {
            bytes.push(b' ');
            bytes.extend_from_slice(field);
        }
        // Preserve selected B/F ordering from the finalized view. The public
        // text serializer above validates that each section has the facts
        // required by its bounded implementation before we emit any bytes.
        let facts = self
            .finalized_audit_record()
            .ok_or(AuditTextError::MissingSectionFacts(AuditLogPart::A))?;
        bytes.push(b'\n');
        // Native inserts a separator after the F slot even when F is absent.
        let mut separated = false;
        for section in &facts.sections {
            if !separated
                && matches!(
                    section.part,
                    AuditLogPart::G
                        | AuditLogPart::H
                        | AuditLogPart::I
                        | AuditLogPart::J
                        | AuditLogPart::K
                        | AuditLogPart::Z
                )
            {
                bytes.push(b'\n');
                separated = true;
            }
            if matches!(section.part, AuditLogPart::C | AuditLogPart::E) {
                let body = if section.part == AuditLogPart::C {
                    section.request_body
                } else {
                    section.response_body
                };
                // Native Serial omits body parts without bytes; an attached empty
                // body is distinct from a nonempty section but has no wire section.
                if body.is_none_or(|body| body.is_empty()) {
                    continue;
                }
            }
            let marker = match section.part {
                AuditLogPart::B => b"B".as_slice(),
                AuditLogPart::C => b"C".as_slice(),
                AuditLogPart::D => b"D".as_slice(),
                AuditLogPart::E => b"E".as_slice(),
                AuditLogPart::F => b"F".as_slice(),
                AuditLogPart::G => b"G".as_slice(),
                AuditLogPart::H => b"H".as_slice(),
                AuditLogPart::I => b"I".as_slice(),
                AuditLogPart::J => b"J".as_slice(),
                AuditLogPart::K => b"K".as_slice(),
                _ => continue,
            };
            bytes.extend_from_slice(b"---");
            bytes.extend_from_slice(context.boundary.as_bytes());
            bytes.extend_from_slice(b"---");
            bytes.extend_from_slice(marker);
            bytes.extend_from_slice(b"--\n");
            match section.part {
                AuditLogPart::B => {
                    let (Some(method), Some(uri), Some(protocol), Some(headers)) = (
                        section.request_method,
                        section.request_uri,
                        section.request_protocol,
                        section.request_headers,
                    ) else {
                        return Err(AuditTextError::MissingSectionFacts(AuditLogPart::B));
                    };
                    bytes.extend_from_slice(method);
                    bytes.push(b' ');
                    bytes.extend_from_slice(uri);
                    bytes.push(b' ');
                    bytes.extend_from_slice(protocol);
                    bytes.push(b'\n');
                    for header in native_header_order(headers) {
                        bytes.extend_from_slice(header.name);
                        bytes.extend_from_slice(b": ");
                        bytes.extend_from_slice(header.value);
                        bytes.push(b'\n');
                    }
                }
                AuditLogPart::C | AuditLogPart::E => {
                    let host_body = if section.part == AuditLogPart::C {
                        section.request_body
                    } else {
                        section.response_body
                    };
                    let body = host_body.map(|body| {
                        if section.part == AuditLogPart::C {
                            self.request_body_decision
                                .filter(|decision| {
                                    decision.inspection_enabled()
                                        && decision.exceeds_limit()
                                        && self.ruleset.request_body_policy.action
                                            == request_body::BodyLimitAction::ProcessPartial
                                })
                                .map_or(body, |decision| decision.inspected_body())
                        } else if self.ruleset.response_body_access
                            && self.ruleset.response_body_limit > 0
                            && body.len() > self.ruleset.response_body_limit
                            && self.ruleset.response_body_limit_action
                                == request_body::BodyLimitAction::ProcessPartial
                        {
                            self.retained_response_body()
                                .filter(|retained| retained.len() < body.len())
                                .unwrap_or(body)
                        } else {
                            body
                        }
                    });
                    let Some(body) = body else { continue };
                    if body.is_empty() {
                        continue;
                    }
                    if section.part == AuditLogPart::E {
                        for &byte in body {
                            match byte {
                                b'\n' => bytes.extend_from_slice(b"\\x0a"),
                                b'\r' => bytes.extend_from_slice(b"\\x0d"),
                                _ => bytes.push(byte),
                            }
                        }
                    } else {
                        bytes.extend_from_slice(body);
                    }
                    bytes.push(b'\n');
                }
                AuditLogPart::F => {
                    let (Some(protocol), Some(status), Some(headers)) = (
                        self.protocol(),
                        section.response_status,
                        section.response_headers,
                    ) else {
                        return Err(AuditTextError::MissingSectionFacts(AuditLogPart::F));
                    };
                    bytes.extend_from_slice(protocol);
                    bytes.push(b' ');
                    bytes.extend_from_slice(status.to_string().as_bytes());
                    bytes.push(b'\n');
                    for header in native_header_order(headers) {
                        bytes.extend_from_slice(header.name);
                        bytes.extend_from_slice(b": ");
                        bytes.extend_from_slice(header.value);
                        bytes.push(b'\n');
                    }
                }
                AuditLogPart::H => bytes.extend_from_slice(&self.audit_h_text(identity)),
                _ => {} // Native D/G/I/J/K are framed, empty placeholders.
            }
            if section.part != AuditLogPart::F {
                bytes.push(b'\n');
            }
        }
        bytes.extend_from_slice(b"---");
        bytes.extend_from_slice(context.boundary.as_bytes());
        bytes.extend_from_slice(b"---Z--\n\n");
        apply_audit_log_prefix(&mut bytes, &self.ruleset.audit_log_prefix);
        Ok(Some(bytes))
    }

    /// Serialize this transaction's selected ordinary Serial record and synchronously
    /// offer it to the caller's sink. This method performs no filesystem or network
    /// access. `None` means no eligible record (or no configured destination);
    /// serialization failures are returned separately from sink failures. A failed
    /// sink call may be retried by the host, but delivery is not deduplicated and a
    /// retry can therefore produce duplicate records if the sink committed before
    /// reporting failure.
    pub fn deliver_audit_text<S: AuditSink>(
        &self,
        context: AuditTextContext<'_>,
        sink: &mut S,
    ) -> Result<Option<Result<(), S::Error>>, AuditTextError> {
        let Some(destination) = self.ruleset.audit_destination.as_ref() else {
            return Ok(None);
        };
        if destination.log_type != AuditLogType::Serial {
            return Ok(None);
        }
        let Some(record) = self.serialize_audit_text(context)? else {
            return Ok(None);
        };
        Ok(Some(sink.write_record(destination, &record)))
    }

    /// Synchronously hand selected engine facts to a host sink. Returns `None`
    /// until logging finalized an eligible decision or when no destination is configured.
    /// The borrowed view is valid only during this call (and while this transaction
    /// remains borrowed); the sink must copy any facts it needs to retain.
    ///
    /// ```
    /// use modsec::{AuditFactsSink, AuditDestination, Engine, FinalizedAuditRecord, Request};
    /// struct Host(Vec<Vec<u8>>);
    /// impl AuditFactsSink for Host {
    ///     type Error = &'static str;
    ///     fn write_facts(&mut self, destination: &AuditDestination,
    ///         facts: &FinalizedAuditRecord<'_>) -> Result<(), Self::Error> {
    ///         assert_eq!(destination.path, "fruit.log");
    ///         // Copy selected bytes because `facts` is borrowed only for this call.
    ///         self.0.extend(facts.sections.iter().filter_map(|s| s.request_uri.map(<[u8]>::to_vec)));
    ///         Ok(())
    ///     }
    /// }
    /// let rules = Engine.load("SecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts B\nSecRuleEngine On").unwrap();
    /// let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    /// tx.process_request_headers().unwrap();
    /// tx.process_logging().unwrap();
    /// let mut host = Host(Vec::new());
    /// assert_eq!(tx.dispatch_audit_facts(&mut host), Some(Ok(())));
    /// assert_eq!(host.0, [b"/fruit".to_vec()]);
    /// ```
    pub fn dispatch_audit_facts<S: AuditFactsSink>(
        &self,
        sink: &mut S,
    ) -> Option<Result<(), S::Error>> {
        let facts = self.finalized_audit_record()?;
        let destination = self.ruleset.audit_destination.as_ref()?;
        Some(sink.write_facts(destination, &facts))
    }

    /// Dispatch a caller-produced record when audit selection is eligible.
    /// Serialization is deliberately caller-owned; no filesystem or network access occurs.
    pub fn dispatch_audit_record<S: AuditSink>(
        &self,
        record: &[u8],
        sink: &mut S,
    ) -> Option<Result<(), S::Error>> {
        if self.audit_decision != Some(true) {
            return None;
        }
        self.ruleset
            .audit_destination
            .as_ref()
            .map(|destination| sink.write_record(destination, record))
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

    /// Attach host-owned request bytes after header processing and before phase two.
    ///
    /// Unlike [`set_request_body`](Self::set_request_body), this attachment also
    /// accepts a disabled engine or an earlier header intervention. Attaching
    /// bytes does not resume skipped rules, clear an intervention, parse the body,
    /// or apply body limits. The subsequent phase calls retain their normal
    /// semantics. A failed execution or an already entered later phase still
    /// prevents attachment. Errors leave the transaction unchanged.
    ///
    /// The slice is borrowed without copying for the transaction lifetime;
    /// present-empty is distinct from absent. A construction-time body counts as
    /// already attached. Use this method for hosts that continue supplying input
    /// after an intervention, and `set_request_body` for the stricter enabled,
    /// uninterrupted host lifecycle.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load("SecRuleEngine Off\n")?;
    /// let bytes = [0, 0xff, b'p'];
    /// let mut tx = rules.transaction(Request::new("POST"));
    /// tx.process_request_headers()?;
    /// tx.attach_request_body(&bytes)?;
    /// assert_eq!(tx.request_body(), Some(bytes.as_slice()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn attach_request_body(&mut self, body: &'r [u8]) -> Result<(), TransactionError> {
        let error = if self.request.request_body().is_some() {
            Some(RequestBodyAttachError::AlreadyPresent)
        } else if self.processing_failed
            || self.request_body_call_count != 0
            || self.response_headers_call_count != 0
            || self.response_body_call_count != 0
            || self.logging_call_count != 0
            || self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
        {
            Some(RequestBodyAttachError::TooLate)
        } else if !self.processed {
            Some(RequestBodyAttachError::HeadersNotProcessed)
        } else {
            None
        };
        if let Some(error) = error {
            return Err(TransactionError::RequestBodyUnavailable(error));
        }
        self.request = self.request.with_request_body(body);
        self.observe_host_state(HostStateChange::RequestBody {
            present: true,
            byte_len: body.len(),
        });
        Ok(())
    }

    /// Attach the complete borrowed body after successful header processing and before phase two.
    ///
    /// The slice is retained without copying for the transaction lifetime. The host
    /// must keep it alive and immutable until the transaction is dropped. This API
    /// accepts one complete body. For chunked host input, stage ordinary chunks in
    /// [`RequestBodyBuffer`] and attach its slice once; this does not stream processing.
    /// A body supplied to [`Request`] at construction counts as already present.
    ///
    /// # Example
    /// ```
    /// use modsec::{Argument, Engine, Request};
    /// let rules = Engine.load("SecRuleEngine On\n").unwrap();
    /// let bytes = [b'f', b'r', b'u', b'i', b't', 0, 0xff];
    /// let mut tx = rules.transaction(Request::new("POST"));
    /// tx.process_request_headers().unwrap();
    /// tx.set_request_body(&bytes).unwrap();
    /// assert_eq!(tx.request_body(), Some(bytes.as_slice()));
    /// ```
    /// A body cannot be attached after an early intervention or when the engine
    /// is disabled. The failed call leaves the absent body unchanged.
    /// ```compile_fail
    /// use modsec::{Argument, Engine, Request};
    /// fn return_transaction<'s>(rules: &'s modsec::RuleSet) -> modsec::Transaction<'s, 's> {
    ///     let bytes = *b"pear";
    ///     let mut tx = rules.transaction(Request::new("POST"));
    ///     tx.process_request_headers().unwrap();
    ///     tx.set_request_body(&bytes).unwrap();
    ///     tx
    /// }
    /// ```
    pub fn set_request_body(&mut self, body: &'r [u8]) -> Result<(), TransactionError> {
        let error = if self.request.request_body().is_some() {
            Some(RequestBodyAttachError::AlreadyPresent)
        } else if self.processing_failed
            || self.request_headers_intervened
            || self.mode == RuleEngineMode::Off
        {
            Some(RequestBodyAttachError::TooLate)
        } else if !self.processed {
            Some(RequestBodyAttachError::HeadersNotProcessed)
        } else if self.body_processed
            || self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
            || self.request_body_decision.is_some()
        {
            Some(RequestBodyAttachError::TooLate)
        } else {
            None
        };
        if let Some(error) = error {
            return Err(TransactionError::RequestBodyUnavailable(error));
        }
        self.request = self.request.with_request_body(body);
        self.observe_host_state(HostStateChange::RequestBody {
            present: true,
            byte_len: body.len(),
        });
        Ok(())
    }

    /// Open an exclusive multi-chunk host-input session before phase two.
    ///
    /// The first retained chunk is borrowed; additional bytes use reusable caller
    /// storage. Opening a session clears storage only after lifecycle validation.
    /// Dropping or finishing the session attaches retained bytes, but does not run
    /// phase two. No append leaves the body absent and permits another session.
    /// Existing whole-body attachment and single-submission semantics are unchanged.
    ///
    /// ```
    /// use modsec::{Engine, Request, RequestBodyBuffer};
    /// let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 8\nSecRequestBodyLimitAction Reject\n")?;
    /// let mut storage = RequestBodyBuffer::new();
    /// let mut tx = rules.transaction(Request::new("POST"));
    /// tx.process_request_headers()?;
    /// let mut input = tx.begin_request_body_append(&mut storage)?;
    /// input.append(b"bana")?;
    /// let crossing = input.append(b"naaaa")?;
    /// assert_eq!(crossing.intervention_status, Some(403));
    /// assert_eq!(input.body(), Some(b"bana".as_slice()));
    /// input.finish();
    /// // Stop on intervention unless intentionally continuing for retained readback.
    /// assert_eq!(tx.request_body(), Some(b"bana".as_slice()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns a typed attachment error for a present body, unprocessed headers,
    /// a phase-one intervention, a failed transaction, or any body/later phase call.
    /// Engine Off is allowed, as with [`Self::submit_request_body`].
    pub fn begin_request_body_append<'t>(
        &'t mut self,
        storage: &'r mut RequestBodyBuffer,
    ) -> Result<RequestBodyAppend<'t, 's, 'r>, TransactionError> {
        let error = if self.request.request_body().is_some() {
            Some(RequestBodyAttachError::AlreadyPresent)
        } else if !self.processed {
            Some(RequestBodyAttachError::HeadersNotProcessed)
        } else if self.processing_failed
            || self.request_body_call_count != 0
            || self.response_headers_call_count != 0
            || self.response_body_call_count != 0
            || self.logging_call_count != 0
            || self.request_headers_intervened
            || self.body_processed
            || self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
            || self.request_body_decision.is_some()
        {
            Some(RequestBodyAttachError::TooLate)
        } else {
            None
        };
        if let Some(error) = error {
            return Err(TransactionError::RequestBodyUnavailable(error));
        }
        storage.clear();
        Ok(RequestBodyAppend {
            tx: self,
            storage: Some(storage),
            first: None,
            coalesced: false,
        })
    }

    /// Submit one complete borrowed request-body chunk, separating append policy
    /// from phase-two evaluation. Unlike [`Self::set_request_body`], this applies
    /// the ordinary size limit immediately. Reject and an omitted action discard
    /// the entire oversized chunk; only explicit Reject requests intervention.
    /// ProcessPartial retains the bounded prefix. No rules execute here.
    ///
    /// The host must honor `intervention_status`. If it explicitly elects to
    /// continue, [`Self::process_request_body`] processes the retained bytes and
    /// preserves INBOUND_DATA_ERROR independently of processor errors. This API
    /// accepts exactly one chunk, not a streaming sequence. Off mode still applies
    /// append retention policy but requests no intervention and executes no rules.
    ///
    /// # Example
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\n")?;
    /// let mut tx = rules.transaction(Request::new("POST"));
    /// tx.process_request_headers()?;
    /// let append = tx.submit_request_body(b"pear")?;
    /// assert_eq!(append.intervention_status, Some(403));
    /// assert_eq!(append.retained_len, 0);
    /// // The host should stop here unless it intentionally elects to continue.
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns a typed attachment error if a body is already present, headers have
    /// not run, or processing has failed or advanced beyond body attachment.
    pub fn submit_request_body(
        &mut self,
        body: &'r [u8],
    ) -> Result<RequestBodySubmission, TransactionError> {
        let error = if self.request.request_body().is_some() {
            Some(RequestBodyAttachError::AlreadyPresent)
        } else if !self.processed {
            Some(RequestBodyAttachError::HeadersNotProcessed)
        } else if self.processing_failed
            || self.request_body_call_count != 0
            || self.response_headers_call_count != 0
            || self.response_body_call_count != 0
            || self.logging_call_count != 0
            || self.request_headers_intervened
            || self.body_processed
            || self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
            || self.request_body_decision.is_some()
        {
            Some(RequestBodyAttachError::TooLate)
        } else {
            None
        };
        if let Some(error) = error {
            return Err(TransactionError::RequestBodyUnavailable(error));
        }
        Ok(self.apply_request_body_submission(body))
    }

    /// Apply append policy to a complete body already borrowed by this transaction.
    ///
    /// Bodies supplied at construction or through attachment APIs remain untouched
    /// until this explicit call (or the legacy combined phase call). This method
    /// separates host submission from phase two without copying or reattaching the
    /// bytes. Reject discards the oversized chunk and returns its typed intervention;
    /// no rules or processors run. A host that intentionally continues may then call
    /// [`Self::process_request_body`] on the retained bytes. Omitting this method
    /// preserves the legacy combined rejection behavior.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load("SecRuleEngine On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\n")?;
    /// let bytes = Vec::from(&b"pear"[..]);
    /// let mut tx = rules.transaction(Request::new("POST").with_request_body(&bytes));
    /// tx.process_request_headers()?;
    /// let submission = tx.submit_attached_request_body()?;
    /// assert_eq!(submission.intervention_status, Some(403));
    /// assert_eq!(tx.request_body(), Some(b"".as_slice()));
    /// // Stop here unless the host explicitly chooses to continue into phase two.
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// Returns [`RequestBodyAttachError::NotPresent`] for an absent body,
    /// [`RequestBodyAttachError::HeadersNotProcessed`] before header processing,
    /// [`RequestBodyAttachError::AlreadySubmitted`] after append policy was applied,
    /// or [`RequestBodyAttachError::TooLate`] after an intervention, failure, or any
    /// body/later phase call. Errors leave the body and policy state unchanged.
    /// Engine Off is allowed; no intervention is requested in that mode.
    pub fn submit_attached_request_body(
        &mut self,
    ) -> Result<RequestBodySubmission, TransactionError> {
        let body = self
            .request
            .request_body()
            .ok_or(TransactionError::RequestBodyUnavailable(
                RequestBodyAttachError::NotPresent,
            ))?;
        let error = if !self.processed {
            Some(RequestBodyAttachError::HeadersNotProcessed)
        } else if self.processing_failed
            || self.request_body_call_count != 0
            || self.response_headers_call_count != 0
            || self.response_body_call_count != 0
            || self.logging_call_count != 0
            || self.request_headers_intervened
            || self.body_processed
            || self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
            || self.request_body_decision.is_some()
        {
            Some(RequestBodyAttachError::TooLate)
        } else if self.request_body_submitted {
            Some(RequestBodyAttachError::AlreadySubmitted)
        } else {
            None
        };
        if let Some(error) = error {
            return Err(TransactionError::RequestBodyUnavailable(error));
        }
        Ok(self.apply_request_body_submission(body))
    }

    fn apply_request_body_submission(&mut self, body: &'r [u8]) -> RequestBodySubmission {
        let policy = self.ruleset.request_body_policy;
        let exceeds = policy.limit > 0 && body.len() > policy.limit;
        let partial = policy.action == request_body::BodyLimitAction::ProcessPartial;
        let retained_len = if exceeds {
            if partial { policy.limit } else { 0 }
        } else {
            body.len()
        };
        self.request = self.request.with_request_body(&body[..retained_len]);
        self.request_body_submitted = true;
        self.request_body_submission_error = exceeds;
        self.state.set_inbound_data_error(exceeds);
        self.observe_host_state(HostStateChange::RequestBody {
            present: true,
            byte_len: retained_len,
        });
        RequestBodySubmission {
            append_succeeded: !exceeds || !partial,
            intervention_status: (exceeds
                && policy.action == request_body::BodyLimitAction::Reject
                && self.mode == RuleEngineMode::On)
                .then_some(403),
            retained_len,
        }
    }

    /// Complete borrowed segments into caller-owned storage and attach them in this
    /// transaction. Call after successful header processing and before phase two.
    /// Storage is borrowed for the transaction lifetime and must remain immutable
    /// until it is dropped. On failure the body remains unattached and may be retried.
    pub fn set_request_body_segments(
        &mut self,
        segments: &RequestBodySegments<'_>,
        storage: &'r mut RequestBodyBuffer,
    ) -> Result<(), TransactionError> {
        let attach_error = if self.request.request_body().is_some() {
            Some(RequestBodyAttachError::AlreadyPresent)
        } else if self.processing_failed
            || self.request_headers_intervened
            || self.mode == RuleEngineMode::Off
        {
            Some(RequestBodyAttachError::TooLate)
        } else if !self.processed {
            Some(RequestBodyAttachError::HeadersNotProcessed)
        } else if self.body_processed
            || self.response_headers_processed
            || self.response_body_phase_entered
            || self.logging_processed
            || self.request_body_decision.is_some()
        {
            Some(RequestBodyAttachError::TooLate)
        } else {
            None
        };
        if let Some(error) = attach_error {
            return Err(TransactionError::RequestBodyUnavailable(error));
        }
        segments
            .finish_into(storage)
            .map_err(TransactionError::RequestBodyBuffer)?;
        self.set_request_body(storage.as_slice())
    }

    /// Return the body-policy result after request-body processing has begun.
    /// The result borrows the original request bytes and reports inspected bytes,
    /// size errors, and any host rejection decision without copying the body.
    pub fn request_body_decision(&self) -> Option<request_body::BodyDecision<'r>> {
        self.request_body_decision
    }

    /// Borrow the transaction's response headers, if attached.
    pub fn response_headers(&self) -> Option<&'r [Header<'r>]> {
        self.request.response_headers()
    }

    /// Return the number of attached response-header entries, including duplicate
    /// names and entries with empty values. `None` means headers have not been
    /// supplied; an attached empty slice returns `Some(0)`. This is a Rust host
    /// readback and does not run a phase. This host accessor is not a
    /// rule-facing selector: public native ModSecurity v3.0.17 rejects both
    /// `RESPONSE_HEADERS_COUNT` and `&RESPONSE_HEADERS_COUNT` in rules. The
    /// Rust engine currently accepts the former bare spelling, so that load
    /// behavior is a known compatibility difference, not a parity guarantee.
    ///
    /// ```
    /// use modsec::{Engine, Header, Request};
    /// let rules = Engine.load("")?;
    /// let headers = [
    ///     Header { name: b"X-Fruit", value: b"pear" },
    ///     Header { name: b"X-Fruit", value: b"" },
    /// ];
    /// let tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    /// assert_eq!(tx.response_headers_count(), Some(2));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn response_headers_count(&self) -> Option<usize> {
        self.request.response_headers().map(<[_]>::len)
    }

    /// Borrow the transaction's response body, if attached.
    pub fn response_body(&self) -> Option<&'r [u8]> {
        self.request.response_body()
    }

    /// Borrow the request protocol/version bytes, if supplied.
    pub fn protocol(&self) -> Option<&'r [u8]> {
        self.request.protocol()
    }

    /// Borrow the complete host-supplied request line, when available.
    pub fn request_line(&self) -> Option<&'r [u8]> {
        self.request.request_line()
    }

    /// Response status supplied by the host, if available.
    pub fn response_status(&self) -> Option<u16> {
        self.request.response_status()
    }

    /// Borrow the response protocol/version bytes, if supplied.
    pub fn response_protocol(&self) -> Option<&'r [u8]> {
        self.request.response_protocol()
    }

    /// Borrow the host-supplied client address, if available.
    pub fn remote_addr(&self) -> Option<&'r [u8]> {
        self.request.remote_addr()
    }
    /// Borrow the host-supplied client port, if available.
    pub fn remote_port(&self) -> Option<&'r [u8]> {
        self.request.remote_port()
    }
    /// Borrow the host-supplied server address, if available.
    pub fn server_addr(&self) -> Option<&'r [u8]> {
        self.request.server_addr()
    }
    /// Borrow the host-supplied server port, if available.
    pub fn server_port(&self) -> Option<&'r [u8]> {
        self.request.server_port()
    }
    /// Borrow the host-supplied server name, if available.
    pub fn server_name(&self) -> Option<&'r [u8]> {
        self.request.server_name()
    }
    /// Borrow the host-supplied per-transaction identity, if available.
    pub fn unique_id(&self) -> Option<&'r [u8]> {
        self.request.effective_unique_id()
    }

    /// Return the effective correlation label, including an automatically
    /// generated label owned by this transaction. On the opt-in
    /// `transaction_with_correlation` path, ordinary `UNIQUE_ID` reads and
    /// retained rule text use that generated value. The raw request
    /// `unique_id()` remains unchanged; ordinary transaction creation remains
    /// unchanged as well.
    pub fn correlation_id(&self) -> Option<&[u8]> {
        self.request.effective_unique_id().or_else(|| {
            self.generated_unique_id
                .as_ref()
                .map(EffectiveUniqueId::as_bytes)
        })
    }

    /// Read a transaction-local TX value as bytes.
    ///
    /// Names may be provided as `TX.name` or `name`, case-insensitively.
    /// The returned slice is borrowed from this transaction.
    pub fn tx_get(&self, name: &str) -> Result<Option<&[u8]>, state::StateError> {
        self.state.get(name)
    }

    /// Remove a transaction-local TX label and return its former bytes, if any.
    ///
    /// The name accepts the same `TX.name` or bare `name` forms as [`Self::tx_get`]
    /// and is normalized case-insensitively. `Some(Vec::new())` means an assigned
    /// empty value was removed; `None` means the label was absent. The change is
    /// immediately visible to subsequent rule phases and [`Self::readback`], but
    /// does not execute a phase or synthesize a rule-originated observer event.
    /// This operates only on this transaction's local TX labels, not persistent
    /// collections or other request data.
    ///
    /// # Errors
    /// Returns the same typed name-validation errors as [`Self::tx_set`]. Invalid
    /// names are rejected without changing transaction state.
    ///
    /// ```
    /// use modsec::{Engine, Request};
    /// let rules = Engine.load("SecRuleEngine On\n")?;
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.tx_set("Fruit", b"apple")?;
    /// assert_eq!(tx.tx_remove("TX.fruit")?.as_deref(), Some(b"apple".as_slice()));
    /// assert_eq!(tx.tx_get("fruit")?, None);
    /// assert_eq!(tx.tx_remove("fruit")?, None);
    /// tx.tx_set("fruit", b"")?;
    /// assert_eq!(tx.tx_remove("fruit")?, Some(Vec::new()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn tx_remove(&mut self, name: &str) -> Result<Option<Vec<u8>>, state::StateError> {
        self.state.remove(name)
    }

    /// Read one explicitly selected effective transaction variable without
    /// executing a phase or changing transaction state. Collection values keep
    /// their original keys, order, multiplicity, and empty-value distinction.
    /// Supported selectors are `TX`/`TX:name`, `ARGS`/`ARGS:name`,
    /// `ARGS_GET[:name]`, `ARGS_POST[:name]`, `REQUEST_LINE`,
    /// `REQUEST_FILENAME`, `REQUEST_BASENAME`, `REQUEST_HEADERS[:name]`,
    /// `REQUEST_BODY`, `RESPONSE_BODY`, `URLENCODED_ERROR`,
    /// `RESPONSE_CONTENT_TYPE`, `RESPONSE_STATUS`, `RESPONSE_PROTOCOL`, and
    /// `RESPONSE_HEADERS[:name]` /
    /// `RESPONSE_HEADERS_NAMES[:name]`.
    /// Selector matching is ASCII case-insensitive; returned key bytes are not.
    /// `URLENCODED_ERROR` is always one ASCII `0` or `1`: query decoding status
    /// is available on transaction creation; form-body processing (even with
    /// body-rule inspection Off) can set it to `1` at phase 2. Once set, it persists for this transaction.
    /// Keys and pattern selectors are not supported for this scalar.
    ///
    /// # Errors
    /// Returns [`TransactionReadError::UnsupportedSelector`] for other selectors.
    /// Bare `TX` returns every currently assigned label as keyed values in
    /// normalized ASCII case-insensitive key order. Keys are lowercase normalized
    /// bytes; overwriting a key replaces its value. Keyed `TX:name` remains an
    /// unkeyed single-value lookup.
    /// A supported but unavailable selector returns `None`; an available empty
    /// collection returns `Some(vec![])`. Response headers are available only
    /// after response headers have been attached; `RESPONSE_CONTENT_TYPE`
    /// returns the effective content-type token (before `;`), including an
    /// empty borrowed value when the attached headers have no Content-Type.
    /// The response scalar selectors yield one unkeyed value when the field
    /// is supplied; status is decimal ASCII and protocol preserves its raw
    /// bytes. An empty supplied protocol is present, unlike `None`. These are
    /// host-field readbacks, not a claim that native ModSecurity exposes an
    /// equivalent Rust host API. `STATUS` and `STATUS_LINE` are not aliases.
    /// Body selectors always return one unkeyed borrowed scalar: empty before
    /// publication, then the inspected request or retained response bytes after
    /// its body phase. Disabled/rejected processing exposes an empty scalar,
    /// and partial processing exposes only the retained prefix. Keyed body
    /// selectors are unsupported. The original attachments remain available
    /// separately through [`Self::request_body`] and [`Self::response_body`].
    /// This readback does not run a
    /// phase. Header values and names retain caller-provided bytes and order.
    /// `ARGS_NAMES`, `ARGS_GET_NAMES`, and `ARGS_POST_NAMES` project effective
    /// argument keys as borrowed byte values; `:literal` filters by key. They
    /// share the ordinary argument source's host precedence and phase
    /// availability and do not imply native host-API parity. Missing or
    /// unprepared sources return `None`; prepared empty sources return
    /// `Some(vec![])`; present empty-name entries yield an empty byte value.
    ///
    /// ```
    /// use modsec::{Argument, Engine, Request};
    /// let rules = Engine.load("SecRuleEngine On\n")?;
    /// let path_tx = rules.transaction(
    ///     Request::with_uri(b"GET", b"/fruit?x=1").with_protocol(b"1.1"),
    /// );
    /// assert_eq!(path_tx.readback(b"REQUEST_FILENAME")?.unwrap()[0].bytes.as_ref(), b"/fruit");
    /// assert_eq!(path_tx.readback(b"REQUEST_BASENAME")?.unwrap()[0].bytes.as_ref(), b"fruit");
    /// assert_eq!(path_tx.readback(b"REQUEST_LINE")?.unwrap()[0].bytes.as_ref(), b"GET /fruit?x=1 HTTP/1.1");
    /// assert!(path_tx.readback(b"REQUEST_FILENAME:fruit").is_err());
    /// let args = [Argument { name: b"q", value: b"fruit" }];
    /// let tx = rules.transaction(Request::new("GET").with_arguments(&args));
    /// let values = tx.readback(b"ARGS:q")?.unwrap();
    /// assert_eq!(values[0].bytes.as_ref(), b"fruit");
    /// let named = tx.readback(b"ARGS_NAMES:q")?.unwrap();
    /// assert_eq!(named[0].bytes.as_ref(), b"q");
    /// let mut tx = rules.transaction(Request::new("GET"));
    /// tx.tx_set("Fruit", b"apple")?;
    /// tx.tx_set("fruit", &[0xff, 0])?;
    /// let all = tx.readback(b"TX")?.unwrap();
    /// assert_eq!(all.len(), 1);
    /// assert_eq!(all[0].key, Some(b"fruit".as_slice()));
    /// assert_eq!(all[0].bytes.as_ref(), &[0xff, 0]);
    /// let headers = [modsec::Header { name: b"X-Fruit", value: b"pear" }];
    /// let tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    /// assert_eq!(tx.readback(b"RESPONSE_HEADERS:x-fruit")?.unwrap()[0].bytes.as_ref(), b"pear");
    /// let content_type = [modsec::Header { name: b"Content-Type", value: b"text/plain; charset=utf-8" }];
    /// let tx = rules.transaction(Request::new("GET").with_response_headers(&content_type));
    /// let media_type = tx.readback(b"RESPONSE_CONTENT_TYPE")?.unwrap();
    /// assert_eq!(media_type.len(), 1);
    /// assert_eq!(media_type[0].key, None);
    /// assert_eq!(media_type[0].bytes.as_ref(), b"text/plain");
    /// let scalars = rules.transaction(
    ///     Request::new("GET")
    ///         .with_response_status(201)
    ///         .with_response_protocol(&[0xff, b'2']),
    /// );
    /// assert_eq!(scalars.readback(b"RESPONSE_STATUS")?.unwrap()[0].bytes.as_ref(), b"201");
    /// assert_eq!(scalars.readback(b"RESPONSE_PROTOCOL")?.unwrap()[0].bytes.as_ref(), &[0xff, b'2']);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn readback(
        &self,
        selector: &[u8],
    ) -> Result<Option<Vec<VariableValue<'_>>>, TransactionReadError> {
        let upper: Vec<u8> = selector.iter().map(u8::to_ascii_uppercase).collect();
        // Project keys from the same effective ordinary argument source.
        // This preserves host-source precedence, phase availability,
        // duplicate order, and the existing literal keyed filter.
        let name_source: Option<&[u8]> =
            if upper == b"ARGS_NAMES" || upper.starts_with(b"ARGS_NAMES:") {
                Some(b"ARGS")
            } else if upper == b"ARGS_GET_NAMES" || upper.starts_with(b"ARGS_GET_NAMES:") {
                Some(b"ARGS_GET")
            } else if upper == b"ARGS_POST_NAMES" || upper.starts_with(b"ARGS_POST_NAMES:") {
                Some(b"ARGS_POST")
            } else {
                None
            };
        if let Some(source) = name_source {
            let mut value_selector = source.to_vec();
            if let Some(colon) = selector.iter().position(|byte| *byte == b':') {
                value_selector.push(b':');
                value_selector.extend_from_slice(&selector[colon + 1..]);
            }
            return Ok(self.readback(&value_selector)?.map(|values| {
                values
                    .into_iter()
                    .filter_map(|value| {
                        value.key.map(|key| VariableValue {
                            key: None,
                            bytes: std::borrow::Cow::Borrowed(key),
                        })
                    })
                    .collect()
            }));
        }
        // Scalar response metadata follows the same presence semantics as the
        // typed field accessors: None is unavailable, while an empty protocol
        // is a present value. Status is exposed as decimal ASCII for the
        // ordinary SecLang scalar representation; protocol remains raw bytes.
        // Body readback is the published rule-facing scalar, not the host
        // attachment. Before the body phase it is present but empty; processing
        // publishes only the inspected/retained view, without copying bytes.
        if upper == b"REQUEST_BODY" || upper == b"RESPONSE_BODY" {
            let body = if upper == b"REQUEST_BODY" {
                self.request_body_decision
                    .filter(|_| self.body_processed)
                    .map_or(b"".as_slice(), |decision| decision.inspected_body())
            } else if self.response_body_processed {
                self.response_body_snapshot.unwrap_or_default()
            } else {
                b""
            };
            return Ok(Some(vec![VariableValue {
                key: None,
                bytes: std::borrow::Cow::Borrowed(body),
            }]));
        }
        if upper == b"URLENCODED_ERROR" {
            return Ok(Some(vec![VariableValue {
                key: None,
                bytes: std::borrow::Cow::Borrowed(if self.state.urlencoded_error() {
                    b"1"
                } else {
                    b"0"
                }),
            }]));
        }
        if upper == b"OUTBOUND_DATA_ERROR" {
            return Ok(Some(vec![VariableValue {
                key: None,
                bytes: std::borrow::Cow::Borrowed(
                    if self.state.outbound_data_error().unwrap_or(false) {
                        b"1"
                    } else {
                        b"0"
                    },
                ),
            }]));
        }
        if upper == b"RESPONSE_STATUS" {
            return Ok(self.request.response_status().map(|status| {
                vec![VariableValue {
                    key: None,
                    bytes: std::borrow::Cow::Owned(status.to_string().into_bytes()),
                }]
            }));
        }
        if upper == b"RESPONSE_PROTOCOL" {
            return Ok(self.request.response_protocol().map(|protocol| {
                vec![VariableValue {
                    key: None,
                    bytes: std::borrow::Cow::Borrowed(protocol),
                }]
            }));
        }
        if upper == b"USERID" {
            return Ok(self.state.user_id.as_deref().map(|value| {
                vec![VariableValue {
                    key: None,
                    bytes: std::borrow::Cow::Borrowed(value),
                }]
            }));
        }
        if upper == b"RESPONSE_CONTENT_TYPE" {
            let Some(_headers) = self.request.response_headers() else {
                return Ok(None);
            };
            let value = self.request.response_content_type().unwrap_or_default();
            return Ok(Some(vec![VariableValue {
                key: None,
                bytes: std::borrow::Cow::Borrowed(value),
            }]));
        }
        if upper == b"TX" {
            return Ok(Some(
                self.state
                    .entries()
                    .map(|(name, bytes)| VariableValue {
                        key: Some(name.as_bytes()),
                        bytes: std::borrow::Cow::Borrowed(bytes),
                    })
                    .collect(),
            ));
        }
        if upper.starts_with(b"TX:") {
            let key = &selector[3..];
            let name = std::str::from_utf8(key)
                .map_err(|_| TransactionReadError::UnsupportedSelector(selector.to_vec()))?;
            let value = self
                .state
                .get(name)
                .map_err(|_| TransactionReadError::UnsupportedSelector(selector.to_vec()))?;
            return Ok(value.map(|bytes| {
                vec![VariableValue {
                    key: None,
                    bytes: std::borrow::Cow::Borrowed(bytes),
                }]
            }));
        }
        if [
            b"REQUEST_LINE".as_slice(),
            b"REQUEST_FILENAME",
            b"REQUEST_BASENAME",
        ]
        .iter()
        .any(|name| upper == *name)
        {
            return Ok(crate::RequestVariables::resolve(&self.request, selector));
        }
        if ![
            b"ARGS".as_slice(),
            b"ARGS_GET",
            b"ARGS_POST",
            b"REQUEST_HEADERS",
            b"RESPONSE_HEADERS",
            b"RESPONSE_HEADERS_NAMES",
            b"UNIQUE_ID",
            b"REMOTE_USER",
            // These scalar request labels already have rule-engine projections;
            // expose those same projections through the host readback API.
            b"REQUEST_METHOD",
            b"REQUEST_PROTOCOL",
            b"REQUEST_URI",
            b"REQUEST_URI_RAW",
            b"QUERY_STRING",
        ]
        .iter()
        .any(|family| {
            upper == *family
                || (upper.starts_with(family) && upper.get(family.len()) == Some(&b':'))
        }) {
            return Err(TransactionReadError::UnsupportedSelector(selector.to_vec()));
        }
        if [
            b"REQUEST_METHOD".as_slice(),
            b"REQUEST_PROTOCOL",
            b"REQUEST_URI",
            b"REQUEST_URI_RAW",
            b"QUERY_STRING",
        ]
        .iter()
        .any(|family| upper.starts_with(family) && upper.get(family.len()) == Some(&b':'))
        {
            return Err(TransactionReadError::UnsupportedSelector(selector.to_vec()));
        }
        let is_post = upper == b"ARGS_POST" || upper.starts_with(b"ARGS_POST:");
        let is_args = upper == b"ARGS" || upper.starts_with(b"ARGS:");
        let is_response = upper == b"RESPONSE_HEADERS" || upper.starts_with(b"RESPONSE_HEADERS:");
        let is_response_name =
            upper == b"RESPONSE_HEADERS_NAMES" || upper.starts_with(b"RESPONSE_HEADERS_NAMES:");
        let name = selector
            .iter()
            .position(|byte| *byte == b':')
            .map(|index| &selector[index + 1..]);
        if is_post && self.request.form_arguments().is_some() {
            let arguments = self.request.form_arguments().unwrap_or_default();
            return Ok(Some(
                arguments
                    .iter()
                    .filter(|argument| {
                        name.is_none_or(|name| argument.name.eq_ignore_ascii_case(name))
                    })
                    .map(|argument| VariableValue {
                        key: Some(argument.name),
                        bytes: std::borrow::Cow::Borrowed(argument.value),
                    })
                    .collect(),
            ));
        }
        if is_post
            && self.request_body_argument_origin != Some(ParsedArgumentOrigin::Xml)
            && let Some(arguments) = self.request_body_arguments.as_deref()
        {
            return Ok(Some(
                arguments
                    .iter()
                    .filter(|argument| {
                        name.is_none_or(|name| argument.name.as_bytes().eq_ignore_ascii_case(name))
                    })
                    .map(|argument| VariableValue {
                        key: Some(argument.name.as_bytes()),
                        bytes: std::borrow::Cow::Borrowed(argument.value.as_bytes()),
                    })
                    .collect(),
            ));
        }
        // Phase 1 parses the URI query into transaction-owned arguments for
        // evaluation. Readback must expose that same parsed source (including
        // decoded bytes and duplicates), rather than only host-injected values.
        // Before phase 1, do not parse implicitly: explicit host sources remain
        // readable and absent query input remains distinguishable from `?`.
        let parsed_query: Option<Vec<VariableValue<'_>>> =
            self.query_arguments.as_deref().map(|arguments| {
                arguments
                    .iter()
                    .filter(|argument| {
                        name.is_none_or(|name| argument.name.as_bytes().eq_ignore_ascii_case(name))
                    })
                    .map(|argument| VariableValue {
                        key: Some(argument.name.as_bytes()),
                        bytes: std::borrow::Cow::Borrowed(argument.value.as_bytes()),
                    })
                    .collect()
            });
        let mut values = if upper == b"ARGS_GET" || upper.starts_with(b"ARGS_GET:") {
            if self.request.query_arguments().is_some() || self.request.has_legacy_arguments() {
                RequestVariables::resolve(&self.request, selector)
            } else {
                parsed_query
            }
        } else if is_args {
            let mut query = if self.request.query_arguments().is_some()
                || self.request.has_legacy_arguments()
            {
                RequestVariables::resolve(&self.request, selector)
            } else if self.request_body_argument_origin == Some(ParsedArgumentOrigin::Xml) {
                // XML supplements, rather than replaces, explicit host form input.
                let mut values = parsed_query.unwrap_or_default();
                values
                    .extend(RequestVariables::resolve(&self.request, selector).unwrap_or_default());
                Some(values)
            } else {
                parsed_query
            };
            if query.is_none() && self.request.form_arguments().is_some() {
                query = Some(Vec::new());
            }
            query
        } else if is_response || is_response_name {
            let Some(headers) = self.request.response_headers() else {
                return Ok(None);
            };
            // Response collection selectors accept the same slash-delimited
            // name patterns as rule evaluation. Compile once per readback and
            // apply it to header names (not values); exact selectors retain
            // their historical ASCII-case-insensitive comparison.
            let name_pattern = name
                .filter(|name| name.starts_with(b"/") && name.ends_with(b"/") && name.len() >= 2)
                .map(|name| {
                    std::str::from_utf8(&name[1..name.len() - 1])
                        .ok()
                        .and_then(|pattern| crate::regex::Regex::new(pattern).ok())
                });
            if name_pattern.as_ref().is_some_and(Option::is_none) {
                return Err(TransactionReadError::UnsupportedSelector(selector.to_vec()));
            }
            let mut selected = Vec::new();
            for header in headers {
                let matches = match (name, name_pattern.as_ref()) {
                    (None, _) => true,
                    (Some(_), Some(Some(regex))) => regex.is_match(header.name).map_err(|_| {
                        TransactionReadError::UnsupportedSelector(selector.to_vec())
                    })?,
                    (Some(name), _) => header.name.eq_ignore_ascii_case(name),
                };
                if matches {
                    selected.push(VariableValue {
                        key: Some(header.name),
                        bytes: std::borrow::Cow::Borrowed(if is_response_name {
                            header.name
                        } else {
                            header.value
                        }),
                    });
                }
            }
            return Ok(Some(selected));
        } else {
            RequestVariables::resolve(&self.request, selector)
        };
        // Native keyed ordinary query lookups traverse duplicate members in
        // reverse arrival order. Bare collection reads preserve source order.
        if upper.starts_with(b"ARGS_GET:")
            && let Some(values) = values.as_mut()
        {
            values.reverse();
        }
        // The native bare query collection exposes equal-name members as a
        // group at the position of their first occurrence. Keep group order
        // by first-seen key and member order within each group; do not impose
        // an order on storage or on distinct-key groups beyond this behavior.
        if upper == b"ARGS_GET"
            && let Some(values) = values.as_mut()
        {
            let mut grouped = Vec::with_capacity(values.len());
            let mut emitted_keys: Vec<&[u8]> = Vec::new();
            for value in values.iter() {
                let Some(key) = value.key else {
                    grouped.push(value.clone());
                    continue;
                };
                if emitted_keys.contains(&key) {
                    continue;
                }
                emitted_keys.push(key);
                grouped.extend(
                    values
                        .iter()
                        .filter(|member| member.key == Some(key))
                        .cloned(),
                );
            }
            *values = grouped;
        }
        // The automatically prepared correlation value is transaction-owned;
        // project it only when the request has no explicit effective value.
        // This leaves the raw Request getter unchanged while making ordinary
        // selector reads consistent with retained transaction messages.
        if upper == b"UNIQUE_ID"
            && self.request.effective_unique_id().is_none()
            && let Some(id) = self.generated_unique_id.as_ref()
        {
            values = Some(vec![VariableValue {
                key: None,
                bytes: std::borrow::Cow::Borrowed(id.as_bytes()),
            }]);
        }
        // Explicit host form descriptors are the effective ordinary form source.
        // Add them to aggregate ARGS alongside the URI query, but never append
        // transaction-parsed URL-encoded/multipart values when they override it.
        let host_form_is_authoritative = self.request.form_arguments().is_some()
            && matches!(
                self.request_body_processor.as_str(),
                "URLENCODED" | "MULTIPART"
            );
        if is_args
            && !host_form_is_authoritative
            && let Some(arguments) = self.request_body_arguments.as_deref()
        {
            let selected = arguments
                .iter()
                .filter(|argument| {
                    name.is_none_or(|name| argument.name.as_bytes().eq_ignore_ascii_case(name))
                })
                .map(|argument| VariableValue {
                    key: Some(argument.name.as_bytes()),
                    bytes: std::borrow::Cow::Borrowed(argument.value.as_bytes()),
                });
            values.get_or_insert_with(Vec::new).extend(selected);
        }
        if is_args && host_form_is_authoritative {
            // `values` above already resolves the effective host aggregate when
            // both sources are explicit. Only synthesize a missing aggregate
            // for a form-only request; re-resolving ARGS would append query and
            // form together a second time.
            if self.request.query_arguments().is_none()
                && !self.request.has_legacy_arguments()
                && let Some(host_values) = RequestVariables::resolve(&self.request, selector)
            {
                values.get_or_insert_with(Vec::new).extend(host_values);
            }
        }
        Ok(values)
    }

    /// Set a transaction-local TX value without converting bytes to UTF-8.
    pub fn tx_set(&mut self, name: &str, value: &[u8]) -> Result<(), state::StateError> {
        self.state.set_bytes(name, value)
    }

    /// Evaluate connection-phase SecAction rules before request-header processing.
    ///
    /// Call this explicitly after creating a transaction and before
    /// [`Transaction::process_request_headers`]. It is optional, preserving the
    /// historical request-header-first lifecycle. A repeated call is idempotent.
    /// Connection actions use the same transaction-local state and observers as
    /// other phases; the ruleset remains shareable and immutable.
    pub fn process_connection(&mut self) -> Result<Outcome, TransactionError> {
        self.observe_phase_number(0, PhaseBoundary::Started, None);
        if self.processing_failed {
            self.observe_phase_number(0, PhaseBoundary::Finished, Some(PhaseResult::Error));
            return Err(TransactionError::State(
                state::StateError::PreviousExecutionFailed,
            ));
        }
        if self.processed {
            self.observe_phase_number(0, PhaseBoundary::Finished, Some(PhaseResult::Error));
            return Err(TransactionError::State(
                state::StateError::ConnectionPhaseOutOfOrder,
            ));
        }
        if self.connection_processed {
            self.observe_phase_number(0, PhaseBoundary::Finished, Some(PhaseResult::Continue));
            return Ok(Outcome::Continue);
        }
        self.connection_processed = true;
        if self.mode == RuleEngineMode::Off {
            self.observe_phase_number(0, PhaseBoundary::Finished, Some(PhaseResult::Continue));
            return Ok(Outcome::Continue);
        }
        let request = self
            .generated_unique_id
            .as_ref()
            .map_or(self.request, |id| {
                self.request.with_effective_unique_id(id.as_bytes())
            });
        let evaluated = evaluate::request_headers(
            evaluate::EvaluationStage {
                phase: 0,
                mode: &mut self.mode,
            },
            &self.ruleset.rules,
            &request,
            &mut self.state,
            &mut self.extension_context,
            &mut self.removed_rule_tags,
            &mut self.removed_rule_ids,
            &mut self.removed_targets,
            &mut self.ip_collection_key,
            &mut self.ip_collection_display_key,
            &mut self.resource_collection_key,
            &mut self.global_collection_key,
            &mut self.request_body_processor,
            self.ruleset.parse_xml_into_args,
            &self.ruleset.web_app_id,
            self.request_body_error,
            self.request_body_error_message.as_deref(),
            self.request_body_processor_error_message.as_deref(),
            &mut self.audit_override,
            &mut self.audit_parts,
            &self.collections,
            &self.ruleset.resource_collection,
            &self.global_binding,
            self.ruleset.unicode_map.as_ref(),
            &mut self.labels,
            self.ruleset.phase_observer.as_deref(),
            self.observer_transaction_id,
            &mut self.messages,
            &mut self.message_contexts,
            &mut self.message_logdata_bytes,
            &mut self.message_text_bytes,
            &mut self.message_tag_bytes,
            &mut self.message_match_reasons,
            self.process_cpu_start,
            None,
        );
        match evaluated {
            Ok(outcome) => {
                self.observe_phase_number(
                    0,
                    PhaseBoundary::Finished,
                    Some(if outcome == Outcome::Continue {
                        PhaseResult::Continue
                    } else {
                        PhaseResult::Intervene
                    }),
                );
                Ok(outcome)
            }
            Err(error) => {
                self.processing_failed = true;
                self.observe_phase_number(0, PhaseBoundary::Finished, Some(PhaseResult::Error));
                Err(error)
            }
        }
    }

    /// Evaluate request-header rules once and return the observable decision.
    ///
    /// Every invocation emits phase start and finish observations when an
    /// observer is configured. Repeated calls return [`Outcome::Continue`]
    /// without evaluating rules again, including after an earlier deny. If a
    /// previous evaluation failed, a later call returns
    /// [`TransactionError::State`] (`PreviousExecutionFailed`) and observes an
    /// error completion; neither path republishes rule-level observations.
    pub fn process_request_headers(&mut self) -> Result<Outcome, TransactionError> {
        self.request_headers_call_count = self.request_headers_call_count.saturating_add(1);
        let invocation = self.request_headers_call_count;
        let result = self.process_request_headers_inner();
        self.observe_request_phase_call(1, invocation, &result);
        result
    }

    fn process_request_headers_inner(&mut self) -> Result<Outcome, TransactionError> {
        self.observe_phase(PhaseBoundary::Started, None);
        self.write_debug_event("phase_started:1")?;
        if self.processing_failed {
            self.observe_phase(PhaseBoundary::Finished, Some(PhaseResult::Error));
            return Err(TransactionError::State(
                state::StateError::PreviousExecutionFailed,
            ));
        }
        if self.processed && !self.replay_request_headers_after_logging {
            // Header evaluation is idempotent. The established repeat-call API
            // result is Continue, even when the first invocation denied.
            self.observe_phase(PhaseBoundary::Finished, Some(PhaseResult::Continue));
            return Ok(Outcome::Continue);
        }
        self.replay_request_headers_after_logging = false;
        self.processed = true;
        if self.mode == RuleEngineMode::Off {
            self.observe_phase(PhaseBoundary::Finished, Some(PhaseResult::Continue));
            return Ok(Outcome::Continue);
        }
        // URI-derived arguments are transaction-local: decoded bytes are owned
        // only for this evaluation, while unchanged components stay borrowed.
        // Explicit host-provided source/legacy arguments take precedence.
        if self.request.query_arguments().is_none()
            && !self.request.has_legacy_arguments()
            && self.query_arguments.is_none()
        {
            self.query_arguments = match fields::parse_query_with_origins(
                self.request.uri(),
                FormLimits {
                    max_bytes: 1_048_576,
                    max_fields: usize::MAX,
                },
                self.ruleset.argument_separator,
                self.request.method().len(),
            ) {
                Ok((arguments, mut origins)) => {
                    origins.truncate(self.ruleset.arguments_limit);
                    self.query_origins = origins;
                    arguments.map(|mut arguments| {
                        // Native v3.0.17 skips arguments after the cap without failing
                        // request processing. Keep the earliest arguments, in order.
                        arguments.truncate(self.ruleset.arguments_limit);
                        arguments
                    })
                }
                Err(_) => {
                    self.processing_failed = true;
                    self.observe_phase(PhaseBoundary::Finished, Some(PhaseResult::Error));
                    return Err(TransactionError::State(
                        state::StateError::PreviousExecutionFailed,
                    ));
                }
            };
        }
        let query_arguments: Vec<Argument<'_>> = self
            .query_arguments
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|argument| Argument {
                name: argument.name.as_bytes(),
                value: argument.value.as_bytes(),
            })
            .collect();
        let evaluation_request = if self.query_arguments.is_some() {
            self.request
                .with_argument_sources(Some(&query_arguments), self.request.form_arguments())
                .with_query_origins(&self.query_origins)
        } else {
            self.request
        };
        let evaluation_request = if evaluation_request.request_body().is_some() {
            evaluation_request.with_request_body(&[])
        } else {
            evaluation_request
        };
        let evaluation_request = evaluation_request
            .with_full_request_publication(false)
            .without_response_status()
            .without_response_status_protocol_and_body();
        let first_new_message = self.messages.len();
        let evaluation_request = self
            .generated_unique_id
            .as_ref()
            .map_or(evaluation_request, |id| {
                evaluation_request.with_effective_unique_id(id.as_bytes())
            });
        let mut rule_outcomes = (self.ruleset.debug_log.is_some()
            || (self.ruleset.phase_observer.is_some()
                && self.ruleset.debug_observation_level >= DebugObservationLevel::Execution))
            .then(|| evaluate::RuleDebugTrace::new(self.ruleset, self.observer_transaction_id, 1));
        let evaluated = evaluate::request_headers(
            evaluate::EvaluationStage {
                phase: 1,
                mode: &mut self.mode,
            },
            &self.ruleset.rules,
            &evaluation_request,
            &mut self.state,
            &mut self.extension_context,
            &mut self.removed_rule_tags,
            &mut self.removed_rule_ids,
            &mut self.removed_targets,
            &mut self.ip_collection_key,
            &mut self.ip_collection_display_key,
            &mut self.resource_collection_key,
            &mut self.global_collection_key,
            &mut self.request_body_processor,
            self.ruleset.parse_xml_into_args,
            &self.ruleset.web_app_id,
            self.request_body_error,
            self.request_body_error_message.as_deref(),
            self.request_body_processor_error_message.as_deref(),
            &mut self.audit_override,
            &mut self.audit_parts,
            &self.collections,
            &self.ruleset.resource_collection,
            &self.global_binding,
            self.ruleset.unicode_map.as_ref(),
            &mut self.labels,
            self.ruleset.phase_observer.as_deref(),
            self.observer_transaction_id,
            &mut self.messages,
            &mut self.message_contexts,
            &mut self.message_logdata_bytes,
            &mut self.message_text_bytes,
            &mut self.message_tag_bytes,
            &mut self.message_match_reasons,
            self.process_cpu_start,
            rule_outcomes.as_mut(),
        );
        let mut debug_write_error = rule_outcomes.and_then(|trace| trace.error);
        // Emit only records the evaluator actually retained. This gives the
        // diagnostic sink a stable association without inventing a match,
        // policy outcome, or rendering rule-controlled message text.
        for occurrence in first_new_message..self.messages.len() {
            let message = &self.messages[occurrence];
            let context = &self.message_contexts[occurrence];
            if let Err(error) = self.write_debug_event(&format!(
                "message_retained:phase:{}:rule:{}:occurrence:{}",
                context.phase, message.rule_id, occurrence
            )) {
                debug_write_error.get_or_insert(error);
            }
        }
        let outcome = match evaluated {
            Ok(result) => result,
            Err(error) => {
                self.processing_failed = true;
                self.observe_phase(PhaseBoundary::Finished, Some(PhaseResult::Error));
                return Err(error);
            }
        };
        if let Some(error) = debug_write_error {
            self.processing_failed = true;
            self.observe_phase(PhaseBoundary::Finished, Some(PhaseResult::Error));
            return Err(error);
        }
        self.request_headers_intervened = !matches!(outcome, Outcome::Continue);
        self.observe_phase(
            PhaseBoundary::Finished,
            Some(match outcome {
                Outcome::Continue => PhaseResult::Continue,
                _ => PhaseResult::Intervene,
            }),
        );
        self.write_debug_event("phase_finished:1")?;
        Ok(outcome)
    }

    fn write_debug_event(&self, event: &str) -> Result<(), TransactionError> {
        self.write_debug_event_at(4, event)
    }

    fn write_debug_event_at(&self, level: u8, event: &str) -> Result<(), TransactionError> {
        write_debug_event_at(self.ruleset, self.observer_transaction_id, level, event)
    }

    fn observe_phase(&self, boundary: PhaseBoundary, result: Option<PhaseResult>) {
        self.observe_phase_number(1, boundary, result);
    }

    fn observe_phase_number(
        &self,
        phase: u8,
        boundary: PhaseBoundary,
        result: Option<PhaseResult>,
    ) {
        if let Some(observer) = &self.ruleset.phase_observer {
            // Observer failures must not influence engine behavior. Catch only ordinary
            // Rust unwinding; panic=abort terminates before this handler can run.
            let _ = catch_unwind(AssertUnwindSafe(|| {
                observer.on_phase_context(PhaseObservation {
                    transaction_id: self.observer_transaction_id,
                    phase: PhaseEvent {
                        phase,
                        boundary,
                        result,
                    },
                })
            }));
        }
    }

    /// Re-evaluate ordinary request-header rules after logging in this transaction.
    ///
    /// This is an explicit host opt-in for native-style late phase-1 re-entry.
    /// The same request, TX state, collections, and retained records are reused;
    /// rule actions therefore run again. The default `process_request_headers`
    /// lifecycle remains idempotent. Call only after `process_logging`.
    /// After a successful replay, RelevantOnly audit selection is refreshed
    /// from all retained messages, just as it is after late phase-five replay.
    pub fn re_evaluate_request_headers_after_logging(
        &mut self,
    ) -> Result<Outcome, TransactionError> {
        if !self.processed || !self.logging_processed {
            return Err(TransactionError::State(
                state::StateError::ConnectionPhaseOutOfOrder,
            ));
        }
        if self.processing_failed {
            return Err(TransactionError::State(
                state::StateError::PreviousExecutionFailed,
            ));
        }
        self.replay_request_headers_after_logging = true;
        let outcome = self.process_request_headers()?;
        self.refresh_audit_decision()?;
        Ok(outcome)
    }

    /// Evaluate request-body phase rules once. Request data remains borrowed.
    ///
    /// Each invocation emits a level-4 `phase_started:2` diagnostic before
    /// processing, including repeated calls and calls with no body. Host debug
    /// delivery requires an enabled [`DebugObservationLevel`] and observer.
    pub fn process_request_body(&mut self) -> Result<Outcome, TransactionError> {
        self.request_body_call_count = self.request_body_call_count.saturating_add(1);
        let invocation = self.request_body_call_count;
        let result = self.process_request_body_inner();
        self.observe_request_phase_call(2, invocation, &result);
        result
    }

    fn process_request_body_inner(&mut self) -> Result<Outcome, TransactionError> {
        self.observe_phase_number(2, PhaseBoundary::Started, None);
        // Native 3.0.17 announces REQUEST_BODY at public API entry, even
        // with no body or on repeated calls. Do not infer this from messages
        // or rule evaluations: neither is required to enter this phase.
        let result = self
            .write_debug_event("phase_started:2")
            .and_then(|()| self.process_request_body_evaluate());
        self.observe_result(2, &result);
        result
    }

    /// Paths to parser-owned uploads, valid until cleanup or transaction drop.
    /// After an I/O failure an owned file may contain a partial payload.
    /// The configured upload directory must be host-controlled and must not be
    /// renamed or modified by untrusted parties while a transaction lives.
    /// Files contain raw payload bytes, not framing or client filenames. Do not
    /// rename these files or replace directory entries while the transaction lives.
    pub fn uploaded_file_paths(&self) -> impl Iterator<Item = &std::path::Path> {
        self.uploaded_files.paths()
    }

    /// Remove upload files synchronously, reporting filesystem errors. Failed
    /// removals remain owned and are retried on later cleanup and on drop.
    /// Drop itself is best effort because destructors cannot return errors.
    pub fn cleanup_uploaded_files(&mut self) -> Result<(), TransactionError> {
        self.uploaded_files
            .cleanup()
            .map_err(TransactionError::UploadedFile)
    }

    fn extract_uploaded_files(
        &mut self,
        parsed: &multipart::MultipartParse<'_>,
    ) -> Result<(), TransactionError> {
        if !self.ruleset.tmp_save_uploaded_files && !self.ruleset.upload_keep_files {
            return Ok(());
        }
        if self.upload_extraction_attempted {
            return self
                .uploaded_files
                .save(&self.ruleset.upload_dir, &[], self.ruleset.upload_file_mode)
                .map_err(TransactionError::UploadedFile);
        }
        // A failed attempt must not produce duplicate files on phase retry.
        self.upload_extraction_attempted = true;
        let result = self.uploaded_files.save(
            &self.ruleset.upload_dir,
            &parsed.file_payloads,
            self.ruleset.upload_file_mode,
        );
        if let Err(error) = &result {
            self.request_body_error = true;
            self.request_body_error_message = Some(error.to_string());
            self.request_body_processor_error_message = Some(error.to_string());
            self.state.set_request_body_error(true);
            self.state.set_request_body_processor_error(true);
        }
        result.map_err(TransactionError::UploadedFile)
    }

    // Apply the multipart no-files cap only after accounting for parsed headers.
    fn record_multipart_no_files_limit(
        &mut self,
        parsed: &multipart::MultipartParse<'_>,
    ) -> Result<(), TransactionError> {
        if self.mode == RuleEngineMode::Off || parsed.error.is_some() {
            return Ok(());
        }
        if self
            .ruleset
            .request_body_policy
            .declared_no_files_limit
            .is_some_and(|limit| parsed.no_files_length > limit)
        {
            self.request_body_error = true;
            self.request_body_error_message =
                Some("Request body excluding files is bigger than the maximum expected.".into());
            self.state.set_request_body_error(true);
            self.state.set_inbound_data_error(true);
            self.write_debug_event(
                "Request body excluding files is bigger than the maximum expected.",
            )?;
        } else {
            self.state.set_request_body_processor_error(false);
        }
        Ok(())
    }

    fn process_request_body_evaluate(&mut self) -> Result<Outcome, TransactionError> {
        // A phase-one ctl changes this transaction's policy, not the shared
        // ruleset's configured initial mode.
        let policy = request_body::BodyPolicy {
            access: self
                .state
                .request_body_access
                .unwrap_or(self.ruleset.request_body_policy.access),
            engine: match self.mode {
                RuleEngineMode::On => request_body::EngineMode::On,
                RuleEngineMode::Off => request_body::EngineMode::Off,
                RuleEngineMode::DetectionOnly => request_body::EngineMode::DetectionOnly,
            },
            ..self.ruleset.request_body_policy
        };
        let decision = policy.inspect_with_no_files_limit(
            self.request.request_body().unwrap_or_default(),
            self.request_body_supports_no_files_limit
                || matches!(self.request_body_processor.as_str(), "JSON" | "XML"),
        );
        self.request_body_decision = Some(decision);
        // Multipart finalization applies its cap after parsing and retains
        // that status on repeated phase calls, even with body access Off.
        if !self.body_processed || self.request_body_processor != "MULTIPART" {
            self.state.set_inbound_data_error(
                decision.inbound_data_error() || self.request_body_submission_error,
            );
        }
        // Native form extraction does not assign a success status. Preserve
        // its present-empty scalar instead of fabricating numeric zero; policy
        // failures still publish an explicit error independently of the processor.
        if (!self.body_processed || self.request_body_processor != "MULTIPART")
            && (self.request_body_processor != "URLENCODED" || decision.inbound_data_error())
        {
            self.state
                .set_request_body_error(decision.inbound_data_error());
        }
        if decision.inbound_data_error() {
            self.request_body_error = true;
            self.request_body_error_message =
                Some("Request body excluding files is bigger than the maximum expected.".into());
        }
        if decision.rejected() {
            self.body_processed = true;
            return Ok(Outcome::RequestBodyRejected { status: 403 });
        }
        if !decision.inspection_enabled() {
            // Native form decoding still updates this marker when body-rule
            // inspection is Off, just as multipart finalization below still
            // publishes metadata. Do not run phase-2 rules or expose body data.
            if !self.body_processed
                && self.mode != RuleEngineMode::Off
                && !decision.inbound_data_error()
                && self.request_body_processor == "URLENCODED"
            {
                self.state.record_urlencoded_error(fields::urlencoded_error(
                    self.request.request_body().unwrap_or_default(),
                    self.ruleset.argument_separator,
                ));
            }
            // Native multipart finalization still publishes FILES for later
            // phases when request-body rule inspection is disabled. Keep the
            // original borrowed body; the disabled inspected view is empty.
            if !self.body_processed
                && self.request_body_processor == "MULTIPART"
                && let Some(body) = self.request.request_body()
            {
                let content_type = self
                    .request
                    .headers()
                    .iter()
                    .find(|header| header.name.eq_ignore_ascii_case(b"Content-Type"))
                    .map(|header| header.value)
                    .unwrap_or_default();
                let parsed = multipart::parse_with_headers(body, content_type);
                self.extract_uploaded_files(&parsed)?;
                self.record_multipart_no_files_limit(&parsed)?;
                self.request_body_file_sizes = Some(parsed.data.4);
                self.request_body_file_metadata = Some(parsed.data.6);
                self.request_body_filename_parameters = Some(parsed.data.8);
                if let Some(error) = parsed.error {
                    // No phase-2 rules run, but parser failure remains
                    // observable to the host and subsequent phases.
                    self.request_body_error = true;
                    let message = format!("multipart: {error:?}");
                    self.request_body_processor_error_message = Some(message.clone());
                    self.request_body_error_message = Some(message);
                    self.state.set_request_body_error(true);
                    self.state.set_request_body_processor_error(true);
                }
            }
            self.body_processed = true;
            return Ok(Outcome::Continue);
        }
        if !decision.inbound_data_error()
            && !self.body_processed
            && self.request_body_processor == "XML"
            && self.ruleset.parse_xml_into_args != request_body::XmlArgsMode::Off
            && self.request.request_body().is_some()
        {
            match std::str::from_utf8(decision.inspected_body())
                .map_err(|error| error.to_string())
                .and_then(|body| {
                    crate::xml::leaf_arguments(body).map_err(|error| error.to_string())
                }) {
                Ok(values) => {
                    self.request_body_argument_origin = Some(ParsedArgumentOrigin::Xml);
                    // XML-derived leaves share SecArgumentsLimit with the
                    // query arguments already accepted for this transaction.
                    // The XML processor keeps the accepted prefix, but marks
                    // processing failed when further leaves exceed the
                    // combined query/body argument limit.
                    let query_count = self.query_arguments.as_ref().map_or_else(
                        || self.request.query_arguments().map_or(0, <[_]>::len),
                        Vec::len,
                    );
                    let remaining = self.ruleset.arguments_limit.saturating_sub(query_count);
                    let exceeded = values.len() > remaining;
                    self.request_body_arguments = Some(
                        values
                            .into_iter()
                            .take(remaining)
                            .map(|value| OwnedArgument {
                                name: crate::fields::ArgumentBytes::Decoded(
                                    format!("xml.{}", value.element_path.unwrap_or_default())
                                        .into_bytes(),
                                ),
                                value: crate::fields::ArgumentBytes::Decoded(
                                    value.value.into_bytes(),
                                ),
                            })
                            .collect(),
                    );
                    if exceeded {
                        self.request_body_error = true;
                        self.request_body_error_message =
                            Some("XML argument count exceeds SecArgumentsLimit".to_owned());
                    }
                }
                Err(error) => {
                    self.request_body_error = true;
                    self.request_body_error_message = Some(error);
                }
            }
        }
        if !decision.inbound_data_error()
            && !self.body_processed
            && self.request_body_processor == "URLENCODED"
            && self.request.request_body().is_some()
        {
            self.state.record_urlencoded_error(fields::urlencoded_error(
                decision.inspected_body(),
                self.ruleset.argument_separator,
            ));
            match crate::fields::parse_form_with_separator(
                decision.inspected_body(),
                FormLimits {
                    max_bytes: 1_048_576,
                    max_fields: 10_000,
                },
                self.ruleset.argument_separator,
            ) {
                Ok(mut arguments) => {
                    // ModSecurity applies SecArgumentsLimit to the combined
                    // argument collection: query arguments consume the same
                    // allowance before URLENCODED body fields are added.
                    // Do not alter host-supplied argument sources.
                    let query_count = self.query_arguments.as_ref().map_or_else(
                        || self.request.query_arguments().map_or(0, <[_]>::len),
                        Vec::len,
                    );
                    let remaining = self.ruleset.arguments_limit.saturating_sub(query_count);
                    arguments.truncate(remaining);
                    self.request_body_arguments = Some(arguments);
                    self.request_body_argument_origin = Some(ParsedArgumentOrigin::Form);
                }
                Err(error) => {
                    self.request_body_error = true;
                    self.request_body_error_message = Some(error.to_string());
                }
            }
        }
        if !decision.inbound_data_error()
            && !self.body_processed
            && self.request_body_processor == "JSON"
            && !decision.inbound_data_error()
            && self.request.request_body().is_some()
        {
            let inspected_body = decision.inspected_body();
            // ModSecurity's JSON processor accepts a present zero-byte body as
            // an empty document rather than a JSON parser failure.
            let parsed = if inspected_body.is_empty() {
                Ok(Vec::new())
            } else {
                request_body::parse_json_arguments(
                    inspected_body,
                    self.ruleset.request_body_json_depth_limit,
                )
            };
            match parsed {
                Ok(mut arguments) => {
                    // The configured limit applies to the combined query+JSON
                    // argument collection. Retain the permitted prefix while
                    // reporting the same processor failure as the reference.
                    let query_count = self.query_arguments.as_ref().map_or_else(
                        || self.request.query_arguments().map_or(0, <[_]>::len),
                        Vec::len,
                    );
                    let remaining = self.ruleset.arguments_limit.saturating_sub(query_count);
                    let exceeded = arguments.len() > remaining;
                    self.state.set_request_body_processor_error(exceeded);
                    arguments.truncate(remaining);
                    self.request_body_arguments = Some(arguments);
                    self.request_body_argument_origin = Some(ParsedArgumentOrigin::Json);
                    if exceeded {
                        self.state.set_request_body_processor_error(true);
                        self.request_body_error = true;
                        self.request_body_error_message =
                            Some("JSON argument count exceeds SecArgumentsLimit".to_owned());
                    }
                }
                Err(error) => {
                    self.state.set_request_body_processor_error(true);
                    self.request_body_error = true;
                    // serde_json labels incomplete input differently from the
                    // native parser. Preserve the measured v3.0.17 diagnostic
                    // for its EOF class without conflating it with policy errors.
                    let parser_message = if error.ends_with("Unexpected end of file") {
                        "parse error: premature EOF".to_owned()
                    } else {
                        error.to_string()
                    };
                    let message = format!("JSON parsing error: {parser_message}\n");
                    self.request_body_processor_error_message = Some(message.clone());
                    self.request_body_error_message = Some(message);
                }
            }
        }
        // The native UnknownFormat processor path writes explicit zero status
        // after body inspection; unlike URLENCODED extraction it is not empty.
        if self.request_body_processor.is_empty()
            && self.request.request_body().is_some()
            && self
                .request
                .headers()
                .iter()
                .any(|header| header.name.eq_ignore_ascii_case(b"Content-Type"))
        {
            self.state.set_request_body_processor_error(false);
        }
        if !self.body_processed
            && self.request_body_processor == "MULTIPART"
            && self.request.request_body().is_some()
        {
            let content_type = self
                .request
                .headers()
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(b"Content-Type"))
                .map(|h| h.value)
                .unwrap_or_default();
            let parsed = multipart::parse_with_headers(decision.inspected_body(), content_type);
            self.request_body_multipart_lf_line = Some(parsed.lf_line);
            self.request_body_multipart_crlf_lf_lines = Some(parsed.crlf_lf_lines);
            self.extract_uploaded_files(&parsed)?;
            self.record_multipart_no_files_limit(&parsed)?;
            let data = match parsed.error {
                // A local extraction bound is not malformed syntax. Native
                // v3.0.17 completes body processing and exposes earlier fields
                // at and beyond this bound, so retain all completed parts.
                None | Some(multipart::MultipartError::TooManyFields) => parsed.data,
                // Preserve the measured malformed-body completion behavior;
                // syntax failures do not abort phase-two evaluation.
                Some(
                    multipart::MultipartError::MissingBoundary
                    | multipart::MultipartError::InvalidBoundary
                    | multipart::MultipartError::MalformedPart,
                ) => Default::default(),
            };
            let (
                arguments,
                headers,
                quoted_boundary,
                _,
                file_sizes,
                unmatched_boundary,
                file_metadata,
                strict_error,
                filename_parameters,
            ) = data;
            self.request_body_arguments = Some(arguments);
            self.request_body_argument_origin = Some(ParsedArgumentOrigin::Form);
            self.request_body_part_headers = Some(headers);
            self.request_body_multipart_boundary_quoted = Some(quoted_boundary);
            self.request_body_multipart_strict_error = Some(strict_error);
            self.request_body_multipart_invalid_quoting = Some(parsed.invalid_quoting);
            self.request_body_multipart_unmatched_boundary = Some(unmatched_boundary);
            self.request_body_file_sizes = Some(file_sizes);
            self.request_body_file_metadata = Some(file_metadata);
            self.request_body_filename_parameters = Some(filename_parameters);
        }
        let request = if self.request.request_body().is_some() {
            self.request.with_request_body(decision.inspected_body())
        } else {
            self.request
        };
        let owned_body_arguments = self
            .request_body_arguments
            .as_deref()
            .filter(|_| {
                matches!(
                    self.request_body_processor.as_str(),
                    "JSON" | "URLENCODED" | "MULTIPART" | "XML"
                )
            })
            .map(<[_]>::to_vec);
        let body_arguments = owned_body_arguments.as_deref().map(|args| {
            args.iter()
                .map(|arg| Argument {
                    name: arg.name.as_bytes(),
                    value: arg.value.as_bytes(),
                })
                .collect::<Vec<_>>()
        });
        // Preserve URI-derived query arguments from phase 1 in the phase-2
        // combined ARGS view. The transaction owns decoded URI components;
        // explicit host-supplied query arguments still take precedence.
        let owned_query_arguments = self.query_arguments.as_deref().map(<[_]>::to_vec);
        let query_arguments = owned_query_arguments.as_deref().map(|args| {
            args.iter()
                .map(|arg| Argument {
                    name: arg.name.as_bytes(),
                    value: arg.value.as_bytes(),
                })
                .collect::<Vec<_>>()
        });
        let query_arguments = query_arguments
            .as_deref()
            .or(self.request.query_arguments());
        let is_json = self.request_body_processor == "JSON";
        let request = if self.request_body_argument_origin == Some(ParsedArgumentOrigin::Xml) {
            // XML is combined-only; explicit form and legacy host inputs survive.
            let request = if let Some(query) = query_arguments {
                request.with_argument_sources(Some(query), request.form_arguments())
            } else {
                request
            };
            body_arguments
                .as_deref()
                .map_or(request, |body| request.with_xml_arguments(body))
        } else if is_json {
            match (query_arguments, body_arguments.as_deref()) {
                (Some(query), Some(body)) => request
                    .with_argument_sources(Some(query), None)
                    .with_json_arguments(body),
                (Some(query), None) => {
                    request.with_argument_sources(Some(query), self.request.form_arguments())
                }
                (None, Some(body)) => request
                    .with_argument_sources(None, None)
                    .with_json_arguments(body),
                (None, None) => request,
            }
        } else {
            match (query_arguments, body_arguments.as_deref()) {
                // Explicit host descriptors are authoritative, even when the
                // supplied slice is empty. Raw body parsing remains available
                // as a fallback when no host form source was supplied.
                (Some(query), Some(body)) if request.form_arguments().is_none() => {
                    request.with_argument_sources(Some(query), Some(body))
                }
                (Some(query), Some(_body)) => {
                    request.with_argument_sources(Some(query), request.form_arguments())
                }
                (Some(query), None) => {
                    request.with_argument_sources(Some(query), self.request.form_arguments())
                }
                (None, Some(body)) if request.form_arguments().is_none() => {
                    request.with_argument_sources(None, Some(body))
                }
                (None, Some(_body)) => {
                    request.with_argument_sources(None, request.form_arguments())
                }
                (None, None) => request,
            }
        };
        let multipart_arguments = (self.request_body_processor == "MULTIPART")
            .then(|| self.request_body_arguments.as_deref().map(<[_]>::to_vec))
            .flatten();
        let request = if let Some(args) = multipart_arguments.as_deref() {
            request.with_multipart_arguments(args)
        } else {
            request
        };
        let part_headers = self.request_body_part_headers.as_deref().map(<[_]>::to_vec);
        let request = if let Some(headers) = part_headers.as_deref() {
            request.with_multipart_part_headers(headers)
        } else {
            request
        };
        let request = self
            .request_body_multipart_boundary_quoted
            .map(|quoted| request.with_multipart_boundary_quoted(quoted))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_strict_error
            .map(|value| request.with_multipart_strict_error(value))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_invalid_quoting
            .map(|value| request.with_multipart_invalid_quoting(value))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_unmatched_boundary
            .map(|status| request.with_multipart_unmatched_boundary(status))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_lf_line
            .map(|v| request.with_multipart_lf_line(v))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_crlf_lf_lines
            .map(|v| request.with_multipart_crlf_lf_lines(v))
            .unwrap_or(request);
        let file_metadata = self.request_body_file_metadata.clone();
        let request = if let Some(labels) = file_metadata.as_deref() {
            request.with_multipart_file_metadata(labels)
        } else {
            request
        };
        let filename_parameters = self.request_body_filename_parameters.clone();
        let request = if let Some(values) = filename_parameters.as_deref() {
            request.with_multipart_filename_parameters(values)
        } else {
            request
        };
        let owned_file_sizes = self.request_body_file_sizes.as_deref().map(<[_]>::to_vec);
        let file_sizes = owned_file_sizes.as_deref();
        let request = if let Some(sizes) = file_sizes {
            request.with_multipart_file_sizes(sizes)
        } else {
            request
        };
        if self.request_body_processor != "URLENCODED" || self.request_body_error {
            self.state.set_request_body_error(self.request_body_error);
        }
        self.process_phase_once_with_request(2, request)
    }

    /// Evaluate response-header phase rules once.
    pub fn process_response_headers(&mut self) -> Result<Outcome, TransactionError> {
        // Native phase 3 runs before response-body inspection: attached body bytes
        // and their derived length are not yet visible to response-header rules.
        self.response_headers_call_count = self.response_headers_call_count.saturating_add(1);
        let result = self.process_phase_once(3);
        if let Some(observer) = &self.ruleset.phase_observer {
            let classification = match &result {
                Ok(Outcome::Continue) => PhaseCallResult::Continue,
                Ok(Outcome::Deny { .. }) => PhaseCallResult::Deny,
                Ok(Outcome::Redirect { .. }) => PhaseCallResult::Redirect,
                Ok(Outcome::RequestBodyRejected { .. }) => PhaseCallResult::RequestBodyRejected,
                Ok(Outcome::ResponseBodyRejected { .. }) => PhaseCallResult::ResponseBodyRejected,
                Err(error) => PhaseCallResult::Error(match error {
                    TransactionError::RequestBodyUnavailable(_) => {
                        PhaseCallFailure::RequestBodyUnavailable
                    }
                    TransactionError::RequestBodyBuffer(_) => {
                        PhaseCallFailure::RequestBodyProcessing
                    }
                    TransactionError::State(_) => PhaseCallFailure::State,
                    TransactionError::Regex(_) => PhaseCallFailure::Regex,
                    TransactionError::InvalidTxSelector(_) => PhaseCallFailure::InvalidTxSelector,
                    TransactionError::InvalidAuditRelevantStatus(_) => {
                        PhaseCallFailure::InvalidAuditRelevantStatus
                    }
                    TransactionError::RequestBodyProcessing(_) => {
                        PhaseCallFailure::RequestBodyProcessing
                    }
                    TransactionError::Operator(_) => PhaseCallFailure::Operator,
                    TransactionError::OperatorFailure(_) => PhaseCallFailure::OperatorFailure,
                    TransactionError::DetectorBackend(_) => PhaseCallFailure::DetectorBackend,
                    TransactionError::Geo(_) => PhaseCallFailure::Geo,
                    TransactionError::Transformation(_) => PhaseCallFailure::Transformation,
                    TransactionError::TransformationFailure(_) => {
                        PhaseCallFailure::TransformationFailure
                    }
                    TransactionError::Variable(_) => PhaseCallFailure::Variable,
                    TransactionError::Action(_) => PhaseCallFailure::Action,
                    TransactionError::ActionFailure(_) => PhaseCallFailure::ActionFailure,
                    TransactionError::VariableResolution(_) => PhaseCallFailure::VariableResolution,
                    TransactionError::ProcessClock(_) => PhaseCallFailure::ProcessClock,
                    TransactionError::UploadedFile(_) => PhaseCallFailure::UploadedFile,
                    TransactionError::DebugLog(_) => PhaseCallFailure::DebugLog,
                    TransactionError::ConfiguredAudit(_) => PhaseCallFailure::ConfiguredAudit,
                }),
            };
            let event = PhaseCallObservation {
                transaction_id: self.observer_transaction_id,
                phase: PhaseCall::ResponseHeaders,
                invocation: self.response_headers_call_count,
                result: classification,
            };
            let _ = catch_unwind(AssertUnwindSafe(|| observer.on_phase_call(event)));
        }
        result
    }

    /// Explicitly re-evaluate response-header rules against the transaction's
    /// existing immutable response inputs. Ordinary phase calls remain once-only;
    /// this opt-in is useful when a host intentionally invokes the native phase
    /// API more than once. Response attachment remains closed after the first call.
    pub fn reprocess_response_headers(&mut self) -> Result<Outcome, TransactionError> {
        let was_processed = self.response_headers_processed;
        self.response_headers_processed = false;
        let result = self.process_response_headers();
        self.response_headers_processed |= was_processed;
        result
    }

    /// Evaluate response-body phase rules once.
    pub fn process_response_body(&mut self) -> Result<Outcome, TransactionError> {
        self.response_body_call_count = self.response_body_call_count.saturating_add(1);
        self.observe_phase_number(4, PhaseBoundary::Started, None);
        let result = self.process_response_body_inner();
        self.response_body_phase_entered = true;
        self.observe_result(4, &result);
        self.observe_phase_call(
            PhaseCall::ResponseBody,
            self.response_body_call_count,
            &result,
        );
        result
    }

    /// Explicitly re-evaluate phase 4 against the transaction's existing
    /// immutable response inputs. Ordinary phase calls remain once-only.
    /// This is intended for hosts that deliberately invoke the corresponding
    /// native phase entry point more than once; response attachments stay closed.
    pub fn reprocess_response_body(&mut self) -> Result<Outcome, TransactionError> {
        let was_processed = self.response_body_processed;
        self.response_body_processed = false;
        let result = self.process_response_body();
        self.response_body_processed |= was_processed;
        result
    }

    fn process_response_body_inner(&mut self) -> Result<Outcome, TransactionError> {
        if self.processing_failed {
            return Err(TransactionError::State(
                state::StateError::PreviousExecutionFailed,
            ));
        }
        let host_body = self.request.response_body().unwrap_or_default();
        let body = if self.response_body_submitted {
            self.response_body_snapshot.unwrap_or_default()
        } else {
            host_body
        };
        let size_checked = if self.response_body_submitted {
            host_body
        } else {
            body
        };
        let exceeds = self.ruleset.response_body_limit > 0
            && size_checked.len() > self.ruleset.response_body_limit;
        // Submission records bytes independently of whether response-body
        // inspection is configured for this media type. Keep phase four's
        // observable limit result eligibility-aware; submission is not itself
        // evidence that the configured response-body limit applies.
        let limit_applies = self.response_body_is_selected()
            || (self.response_body_submitted
                && self.ruleset.response_body_mime_types_cleared
                && !self.ruleset.response_body_mime_types.is_empty());
        self.state.set_outbound_data_error(limit_applies && exceeds);
        // The legacy attachment path decides Reject here, during explicit phase four.
        // The additive submission path made its independent decision before entering P4.
        if !self.response_body_submitted
            && exceeds
            && self.ruleset.response_body_limit_action == request_body::BodyLimitAction::Reject
            && self.mode == RuleEngineMode::On
        {
            self.response_body_processed = true;
            // Phase five is allowed to inspect only the body retained by phase
            // four. Reject retains none, even though the caller's bytes remain
            // borrowed for the transaction lifetime.
            self.response_body_snapshot = Some(&body[..0]);
            return Ok(Outcome::ResponseBodyRejected { status: 403 });
        }
        if !self.ruleset.response_body_access
            || (!self.response_body_submitted && self.ruleset.response_body_mime_types_cleared)
            || (self.response_body_submitted && !self.response_body_submission_selected)
        {
            return Ok(Outcome::Continue);
        }
        if self.ruleset.response_body_mime_filter_enabled {
            let content_type = self
                .request
                .response_headers()
                .unwrap_or_default()
                .iter()
                .rev()
                .find(|header| header.name.eq_ignore_ascii_case(b"Content-Type"))
                .map(|header| {
                    header
                        .value
                        .split(|byte| *byte == b';')
                        .next()
                        .unwrap_or_default()
                });
            let allowed = content_type.is_some_and(|value| {
                let normalized = value.iter().map(u8::to_ascii_lowercase).collect::<Vec<_>>();
                self.ruleset
                    .response_body_mime_types
                    .iter()
                    .any(|mime| mime.as_bytes() == normalized)
            });
            if !allowed {
                return Ok(Outcome::Continue);
            }
        }
        self.response_body_projection_selected = true;
        let retained_len = if exceeds
            && self.ruleset.response_body_limit_action
                == request_body::BodyLimitAction::ProcessPartial
        {
            self.ruleset.response_body_limit
        } else {
            body.len()
        };
        self.response_body_snapshot = if self.response_body_submitted {
            Some(&body[..retained_len])
        } else {
            self.request
                .response_body()
                .map(|body| &body[..retained_len])
        };
        let request = if exceeds
            && self.ruleset.response_body_limit_action
                == request_body::BodyLimitAction::ProcessPartial
        {
            self.request
                .with_response_body(&body[..self.ruleset.response_body_limit])
        } else if self.response_body_submitted {
            self.request.with_response_body(&body[..retained_len])
        } else if self.request.response_body().is_none() {
            // Native phase-four evaluation treats an absent, selected response
            // body as an empty value. Keep the public host attachment absent;
            // this temporary request view is only the evaluator's phase input.
            self.request.with_phase4_empty_response_body()
        } else {
            self.request
        };
        self.process_phase_once_with_request(4, request)
    }

    /// Evaluate logging phase rules once.
    pub fn process_logging(&mut self) -> Result<Outcome, TransactionError> {
        self.logging_call_count = self.logging_call_count.saturating_add(1);
        self.observe_phase_number(5, PhaseBoundary::Started, None);
        let result = self.process_logging_inner();
        self.observe_result(5, &result);
        self.observe_phase_call(PhaseCall::Logging, self.logging_call_count, &result);
        result
    }

    /// Evaluate ordinary phase-five rules without finalizing logging.
    ///
    /// This opt-in call may be repeated before [`process_logging`](Self::process_logging).
    /// It runs the same phase-five evaluator against the transaction's retained
    /// borrowed request, response-header and response-body projections and current
    /// transaction state; it does not reattach or reopen inputs. The normal
    /// attachment boundaries remain in force (in particular, finalization closes
    /// phase processing). This call does not select audit eligibility or publish
    /// finalized audit facts. The ordinary final call remains once-only and
    /// determines eligibility/facts, but does not dispatch them to a sink.
    ///
    /// Every invocation, including an out-of-order error, is reported to the phase
    /// observer. A real evaluator error follows the usual transaction failure
    /// semantics and prevents subsequent execution; calling this method again
    /// does not clear or recover that failure. After `process_logging` has
    /// finalized the transaction, this method returns the typed out-of-order
    /// state error and never reopens attachments. Rule messages and effects are
    /// produced by the ordinary evaluator, not synthesized. This Rust call
    /// sequence does not assert parity with all native repeated-finalization
    /// behavior.
    pub fn evaluate_logging(&mut self) -> Result<Outcome, TransactionError> {
        self.logging_call_count = self.logging_call_count.saturating_add(1);
        self.observe_phase_number(5, PhaseBoundary::Started, None);
        let result = if self.logging_processed {
            Err(TransactionError::State(
                state::StateError::ConnectionPhaseOutOfOrder,
            ))
        } else {
            let outcome = self.process_logging_evaluation();
            self.logging_processed = false;
            outcome
        };
        self.observe_result(5, &result);
        self.observe_phase_call(PhaseCall::Logging, self.logging_call_count, &result);
        result
    }

    /// Re-evaluate phase-five rules after logging has been finalized.
    ///
    /// Unlike [`process_logging`](Self::process_logging), which intentionally
    /// finalizes a transaction only once, this explicit opt-in reruns the full
    /// phase-five evaluator against the transaction's retained inputs and state.
    /// Matching rules therefore append messages and apply their actions again
    /// (including transaction-variable updates). The transaction remains
    /// finalized afterward: this does not reopen request/response attachments.
    /// Audit selection is refreshed after successful reevaluation, making late
    /// relevance available through the existing host-facing audit view. Finalized audit inspection and serialization
    /// are observational and do not themselves rerun rules.
    ///
    /// This preserves the legacy idempotent behavior of repeated
    /// `process_logging` calls while making intentional repeated phase execution
    /// available to ordinary hosts. Each invocation is reported to phase
    /// observers as phase 5. Evaluator failures retain the usual failed-transaction
    /// semantics. Calls before the first successful finalization return a typed
    /// state error.
    pub fn re_evaluate_logging(&mut self) -> Result<Outcome, TransactionError> {
        self.logging_call_count = self.logging_call_count.saturating_add(1);
        self.observe_phase_number(5, PhaseBoundary::Started, None);
        let result = if !self.logging_processed {
            Err(TransactionError::State(
                state::StateError::ConnectionPhaseOutOfOrder,
            ))
        } else {
            self.logging_processed = false;
            let outcome = self.process_logging_evaluation();
            self.logging_processed = true;
            if outcome.is_ok() {
                self.refresh_audit_decision()?;
            }
            outcome
        };
        self.observe_result(5, &result);
        self.observe_phase_call(PhaseCall::Logging, self.logging_call_count, &result);
        result
    }

    fn process_logging_evaluation(&mut self) -> Result<Outcome, TransactionError> {
        let request = self
            .response_body_snapshot
            .map_or(self.request, |body| self.request.with_response_body(body));
        self.process_phase_once_with_request(5, request)
    }

    fn observe_phase_call(
        &self,
        phase: PhaseCall,
        invocation: u64,
        result: &Result<Outcome, TransactionError>,
    ) {
        let Some(observer) = &self.ruleset.phase_observer else {
            return;
        };
        let classification = match result {
            Ok(Outcome::Continue) => PhaseCallResult::Continue,
            Ok(Outcome::Deny { .. }) => PhaseCallResult::Deny,
            Ok(Outcome::Redirect { .. }) => PhaseCallResult::Redirect,
            Ok(Outcome::RequestBodyRejected { .. }) => PhaseCallResult::RequestBodyRejected,
            Ok(Outcome::ResponseBodyRejected { .. }) => PhaseCallResult::ResponseBodyRejected,
            Err(error) => PhaseCallResult::Error(match error {
                TransactionError::RequestBodyUnavailable(_) => {
                    PhaseCallFailure::RequestBodyUnavailable
                }
                TransactionError::RequestBodyBuffer(_) => PhaseCallFailure::RequestBodyProcessing,
                TransactionError::State(_) => PhaseCallFailure::State,
                TransactionError::Regex(_) => PhaseCallFailure::Regex,
                TransactionError::InvalidTxSelector(_) => PhaseCallFailure::InvalidTxSelector,
                TransactionError::InvalidAuditRelevantStatus(_) => {
                    PhaseCallFailure::InvalidAuditRelevantStatus
                }
                TransactionError::RequestBodyProcessing(_) => {
                    PhaseCallFailure::RequestBodyProcessing
                }
                TransactionError::Operator(_) => PhaseCallFailure::Operator,
                TransactionError::OperatorFailure(_) => PhaseCallFailure::OperatorFailure,
                TransactionError::Transformation(_) => PhaseCallFailure::Transformation,
                TransactionError::TransformationFailure(_) => {
                    PhaseCallFailure::TransformationFailure
                }
                TransactionError::Variable(_) => PhaseCallFailure::Variable,
                TransactionError::Action(_) => PhaseCallFailure::Action,
                TransactionError::ActionFailure(_) => PhaseCallFailure::ActionFailure,
                TransactionError::DetectorBackend(_) => PhaseCallFailure::DetectorBackend,
                TransactionError::Geo(_) => PhaseCallFailure::Geo,
                TransactionError::VariableResolution(_) => PhaseCallFailure::VariableResolution,
                TransactionError::ProcessClock(_) => PhaseCallFailure::ProcessClock,
                TransactionError::UploadedFile(_) => PhaseCallFailure::UploadedFile,
                TransactionError::DebugLog(_) => PhaseCallFailure::DebugLog,
                TransactionError::ConfiguredAudit(_) => PhaseCallFailure::ConfiguredAudit,
            }),
        };
        let event = PhaseCallObservation {
            transaction_id: self.observer_transaction_id,
            phase,
            invocation,
            result: classification,
        };
        let _ = catch_unwind(AssertUnwindSafe(|| observer.on_phase_call(event)));
    }

    fn observe_request_phase_call(
        &self,
        phase: u8,
        invocation: u64,
        result: &Result<Outcome, TransactionError>,
    ) {
        let Some(observer) = &self.ruleset.phase_observer else {
            return;
        };
        let classification = match result {
            Ok(Outcome::Continue) => PhaseCallResult::Continue,
            Ok(Outcome::Deny { .. }) => PhaseCallResult::Deny,
            Ok(Outcome::Redirect { .. }) => PhaseCallResult::Redirect,
            Ok(Outcome::RequestBodyRejected { .. }) => PhaseCallResult::RequestBodyRejected,
            Ok(Outcome::ResponseBodyRejected { .. }) => PhaseCallResult::ResponseBodyRejected,
            Err(error) => PhaseCallResult::Error(match error {
                TransactionError::RequestBodyUnavailable(_) => {
                    PhaseCallFailure::RequestBodyUnavailable
                }
                TransactionError::RequestBodyBuffer(_)
                | TransactionError::RequestBodyProcessing(_) => {
                    PhaseCallFailure::RequestBodyProcessing
                }
                TransactionError::State(_) => PhaseCallFailure::State,
                TransactionError::Regex(_) => PhaseCallFailure::Regex,
                TransactionError::InvalidTxSelector(_) => PhaseCallFailure::InvalidTxSelector,
                TransactionError::InvalidAuditRelevantStatus(_) => {
                    PhaseCallFailure::InvalidAuditRelevantStatus
                }
                TransactionError::Operator(_) => PhaseCallFailure::Operator,
                TransactionError::OperatorFailure(_) => PhaseCallFailure::OperatorFailure,
                TransactionError::DetectorBackend(_) => PhaseCallFailure::DetectorBackend,
                TransactionError::Geo(_) => PhaseCallFailure::Geo,
                TransactionError::Transformation(_) => PhaseCallFailure::Transformation,
                TransactionError::TransformationFailure(_) => {
                    PhaseCallFailure::TransformationFailure
                }
                TransactionError::Variable(_) => PhaseCallFailure::Variable,
                TransactionError::Action(_) => PhaseCallFailure::Action,
                TransactionError::ActionFailure(_) => PhaseCallFailure::ActionFailure,
                TransactionError::VariableResolution(_) => PhaseCallFailure::VariableResolution,
                TransactionError::ProcessClock(_) => PhaseCallFailure::ProcessClock,
                TransactionError::UploadedFile(_) => PhaseCallFailure::UploadedFile,
                TransactionError::DebugLog(_) => PhaseCallFailure::DebugLog,
                TransactionError::ConfiguredAudit(_) => PhaseCallFailure::ConfiguredAudit,
            }),
        };
        let event = RequestPhaseCallObservation {
            transaction_id: self.observer_transaction_id,
            phase,
            invocation,
            result: classification,
        };
        let _ = catch_unwind(AssertUnwindSafe(|| observer.on_request_phase_call(event)));
    }

    fn process_logging_inner(&mut self) -> Result<Outcome, TransactionError> {
        let request = self
            .response_body_snapshot
            .map_or(self.request, |body| self.request.with_response_body(body));
        let outcome = self.process_phase_once_with_request(5, request)?;
        if (self.ruleset.debug_log_level >= 5
            || self.ruleset.debug_observation_level >= DebugObservationLevel::Audit)
            && !self.debug_audit_engine_notice_written
            && self.audit_override.unwrap_or(self.ruleset.audit_engine) == AuditEngineMode::Off
        {
            self.write_debug_event_at(5, "Audit log engine was not set.")?;
            self.debug_audit_engine_notice_written = true;
        }
        self.refresh_audit_decision()?;
        if self.audit_decision == Some(true)
            && !self.configured_audit_delivered
            && let Some(store) = &self.ruleset.configured_audit
        {
            // Mark before I/O: a failed append may already have committed bytes.
            // Repeated logging must never blindly retry a partial delivery.
            if self.configured_audit_attempted {
                if !self.configured_audit_runtime_diagnostics.is_empty() {
                    return Ok(outcome);
                }
                return Err(TransactionError::ConfiguredAudit(
                    concurrent_audit::ConfiguredAuditError::PreviousFailure,
                ));
            }
            self.configured_audit_attempted = true;
            match store.persist(self) {
                Ok(()) => self.configured_audit_delivered = true,
                Err(concurrent_audit::ConfiguredAuditError::Storage(
                    error @ concurrent_audit::ConcurrentAuditError::Io {
                        operation: "create record directory" | "create record",
                        ..
                    },
                )) => {
                    // Native reports these pre-delivery filesystem failures as
                    // diagnostics, not phase failures. Preserve the typed cause;
                    // the shared writer remains available to later transactions.
                    let event = format!("Cannot save the audit log: {error}");
                    self.configured_audit_runtime_diagnostics.push(error);
                    self.write_debug_event_at(1, &event)?;
                }
                Err(error) => return Err(TransactionError::ConfiguredAudit(error)),
            }
        }
        Ok(outcome)
    }

    fn refresh_audit_decision(&mut self) -> Result<(), TransactionError> {
        let selected = match self.audit_override.unwrap_or(self.ruleset.audit_engine) {
            AuditEngineMode::Off => false,
            AuditEngineMode::On => true,
            AuditEngineMode::RelevantOnly => {
                // v3.0.17 saves a RelevantOnly transaction when either its
                // response status is selected or it has a rule message not
                // suppressed by `noauditlog`. This is independent of a
                // message's `audit_logging` policy annotation.
                let rule_event = self.state.ordinary_relevant;
                if rule_event {
                    true
                } else if let Some(status) = self.request.response_status() {
                    let regex = self
                        .ruleset
                        .audit_relevant_status
                        .as_ref()
                        .map_err(|error| {
                            TransactionError::InvalidAuditRelevantStatus(error.clone())
                        })?;
                    regex
                        .is_match(status.to_string().as_bytes())
                        .map_err(|error| {
                            TransactionError::InvalidAuditRelevantStatus(error.to_string())
                        })?
                } else {
                    false
                }
            }
        };
        self.audit_decision = Some(self.audit_decision.unwrap_or(false) || selected);
        Ok(())
    }

    fn observe_result(&self, phase: u8, result: &Result<Outcome, TransactionError>) {
        self.observe_phase_number(
            phase,
            PhaseBoundary::Finished,
            Some(match result {
                Err(_) => PhaseResult::Error,
                Ok(Outcome::Continue) => PhaseResult::Continue,
                Ok(_) => PhaseResult::Intervene,
            }),
        );
    }

    fn process_phase_once(&mut self, phase: u8) -> Result<Outcome, TransactionError> {
        // URI-derived arguments are owned once by the transaction. Rebuild only
        // the borrowed field descriptors for this evaluation; never decode or
        // copy the argument bytes again. Explicit caller-provided sources remain
        // on the original Request and take precedence.
        let owned_query_arguments = self.query_arguments.take();
        let query_arguments: Vec<Argument<'_>> = owned_query_arguments
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|argument| Argument {
                name: argument.name.as_bytes(),
                value: argument.value.as_bytes(),
            })
            .collect();
        let request = if owned_query_arguments.is_some() {
            self.request
                .with_argument_sources(Some(&query_arguments), self.request.form_arguments())
        } else {
            self.request
        };
        let request = if phase == 3 {
            request.without_response_body()
        } else {
            request
        };
        let result = self.process_phase_once_with_request(phase, request);
        self.query_arguments = owned_query_arguments;
        result
    }

    fn process_phase_once_with_request(
        &mut self,
        phase: u8,
        request: Request<'_>,
    ) -> Result<Outcome, TransactionError> {
        // Query arguments parsed from the URI are transaction-owned, so make
        // borrowed descriptors only for the duration of this evaluation. This
        // common boundary also covers phase 5 (logging), whose caller supplies
        // a response snapshot rather than going through process_phase_once.
        let owned_query_arguments = self.query_arguments.take();
        let project_query = request.query_arguments().is_none()
            && !request.has_legacy_arguments()
            && owned_query_arguments.is_some();
        let result = if project_query {
            let query_arguments: Vec<Argument<'_>> = owned_query_arguments
                .as_deref()
                .unwrap_or_default()
                .iter()
                .map(|argument| Argument {
                    name: argument.name.as_bytes(),
                    value: argument.value.as_bytes(),
                })
                .collect();
            let request =
                request.with_argument_sources(Some(&query_arguments), request.form_arguments());
            self.process_phase_once_with_request_inner(phase, request)
        } else {
            self.process_phase_once_with_request_inner(phase, request)
        };
        self.query_arguments = owned_query_arguments;
        if let Err(error) = &result {
            let event = TransactionErrorEvent {
                phase,
                transaction_id: self.observer_transaction_id,
                error_kind: std::any::type_name_of_val(error),
                message: error.to_string(),
                source: std::error::Error::source(error).map(ToString::to_string),
            };
            self.transaction_errors.push(event.clone());
            if let Some(observer) = &self.ruleset.phase_observer {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    observer.on_transaction_error(event);
                }));
            }
        }
        result
    }

    fn process_phase_once_with_request_inner(
        &mut self,
        phase: u8,
        request: Request<'_>,
    ) -> Result<Outcome, TransactionError> {
        if self.processing_failed {
            return Err(TransactionError::State(
                state::StateError::PreviousExecutionFailed,
            ));
        }
        // Entering phase two publishes a complete request-body snapshot even
        // when the host supplied no body bytes. Keep the phase-one view absent.
        let request = if phase == 2 && request.request_body().is_none() {
            request.with_request_body(b"")
        } else {
            request
        };
        let request = request.with_full_request_publication(phase == 2 || self.body_processed);
        // Multipart parse facts belong to the transaction, not just the temporary
        // phase-2 request view. Reapply them to every phase-specific request so
        // rules and macro expansion observe the same retained status.
        // Successfully parsed request-body arguments are transaction state, not
        // a phase-2-only view. Re-project their borrowed byte slices for every
        // later phase; never parse the body again. Host-supplied form arguments
        // remain authoritative when present.
        let body_arguments = if phase > 2
            && (self.request_body_argument_origin == Some(ParsedArgumentOrigin::Xml)
                || (request.form_arguments().is_none()
                    && matches!(
                        self.request_body_processor.as_str(),
                        "JSON" | "URLENCODED" | "MULTIPART" | "XML"
                    ))) {
            self.request_body_arguments.as_deref().map(|args| {
                args.iter()
                    .map(|arg| Argument {
                        name: arg.name.as_bytes(),
                        value: arg.value.as_bytes(),
                    })
                    .collect::<Vec<_>>()
            })
        } else {
            None
        };
        let request = if let Some(arguments) = body_arguments.as_deref() {
            if self.request_body_argument_origin == Some(ParsedArgumentOrigin::Xml) {
                request.with_xml_arguments(arguments)
            } else if self.request_body_processor == "JSON" {
                request.with_json_arguments(arguments)
            } else {
                request.with_argument_sources(request.query_arguments(), Some(arguments))
            }
        } else {
            request
        };
        let multipart_arguments =
            (phase > 2 && self.body_processed && self.request_body_processor == "MULTIPART")
                .then(|| self.request_body_arguments.as_deref().map(<[_]>::to_vec))
                .flatten();
        let request = if let Some(arguments) = multipart_arguments.as_deref() {
            request.with_multipart_arguments(arguments)
        } else {
            request
        };
        let part_headers = (phase > 2 && self.body_processed)
            .then(|| self.request_body_part_headers.as_deref().map(<[_]>::to_vec))
            .flatten();
        let request = if let Some(headers) = part_headers.as_deref() {
            request.with_multipart_part_headers(headers)
        } else {
            request
        };
        let request = self
            .request_body_multipart_boundary_quoted
            .map(|quoted| request.with_multipart_boundary_quoted(quoted))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_strict_error
            .map(|value| request.with_multipart_strict_error(value))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_invalid_quoting
            .map(|value| request.with_multipart_invalid_quoting(value))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_unmatched_boundary
            .map(|status| request.with_multipart_unmatched_boundary(status))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_lf_line
            .map(|v| request.with_multipart_lf_line(v))
            .unwrap_or(request);
        let request = self
            .request_body_multipart_crlf_lf_lines
            .map(|v| request.with_multipart_crlf_lf_lines(v))
            .unwrap_or(request);
        // Parsed metadata stays transaction-local and remains visible after phase 2.
        let file_metadata = (phase > 2 && self.body_processed)
            .then(|| self.request_body_file_metadata.clone())
            .flatten();
        let request = if let Some(labels) = file_metadata.as_deref() {
            request.with_multipart_file_metadata(labels)
        } else {
            request
        };
        let filename_parameters = (phase > 2 && self.body_processed)
            .then(|| self.request_body_filename_parameters.clone())
            .flatten();
        let request = if let Some(values) = filename_parameters.as_deref() {
            request.with_multipart_filename_parameters(values)
        } else {
            request
        };
        let file_sizes = (phase > 2 && self.body_processed)
            .then(|| self.request_body_file_sizes.clone())
            .flatten();
        let request = if let Some(sizes) = file_sizes.as_deref() {
            request.with_multipart_file_sizes(sizes)
        } else {
            request
        };
        // Phase 2 computes a bounded inspected view retained by the transaction.
        // Rebind only this rule-facing snapshot in subsequent stages; the public
        // request and caller-owned bytes continue to borrow the original input.
        let request = if phase > 2 {
            let body = self
                .request_body_decision
                .filter(|_| self.body_processed)
                .map_or(b"".as_slice(), |decision| decision.inspected_body());
            request.with_request_body(body)
        } else {
            request
        };
        let processed = match phase {
            0 => &mut self.connection_processed,
            2 => &mut self.body_processed,
            3 => &mut self.response_headers_processed,
            4 => &mut self.response_body_processed,
            _ => &mut self.logging_processed,
        };
        if *processed {
            return Ok(Outcome::Continue);
        }
        *processed = true;
        if phase != 2 && phase < 4 {
            self.observe_phase_number(phase, PhaseBoundary::Started, None);
        }
        let request = if phase < 3 {
            request.without_response_status_protocol_and_body()
        } else if phase == 3 {
            request.without_response_body()
        } else if phase == 5
            && (!self.response_body_processed
                || (self.response_body_snapshot.is_none()
                    && !self.response_body_projection_selected))
        {
            // A phase-five body with no selected phase-four projection is
            // unavailable, even though RESPONSE_BODY's late-phase view is empty.
            request.with_unavailable_response_body()
        } else if phase == 5 {
            // Carry the selected phase-four projection into phase five. In
            // particular, a selected-but-absent body is an observable empty
            // body (length zero), while the host attachment remains absent.
            match self.response_body_snapshot {
                Some(body) => request.with_response_body(body),
                None => request.with_phase4_empty_response_body(),
            }
        } else {
            request
        };
        let request = self.generated_unique_id.as_ref().map_or(request, |id| {
            request.with_effective_unique_id(id.as_bytes())
        });
        // Level-four diagnostics report evaluator outcomes for ordinary rules
        // in every transaction phase. The evaluator owns this record: do not
        // infer a match from retained messages (nolog rules have none).
        let mut rule_outcomes = (self.ruleset.debug_log.is_some()
            || (self.ruleset.phase_observer.is_some()
                && self.ruleset.debug_observation_level >= DebugObservationLevel::Execution))
            .then(|| {
                evaluate::RuleDebugTrace::new(self.ruleset, self.observer_transaction_id, phase)
            });
        let evaluated = evaluate::request_headers(
            evaluate::EvaluationStage {
                phase,
                mode: &mut self.mode,
            },
            &self.ruleset.rules,
            &request,
            &mut self.state,
            &mut self.extension_context,
            &mut self.removed_rule_tags,
            &mut self.removed_rule_ids,
            &mut self.removed_targets,
            &mut self.ip_collection_key,
            &mut self.ip_collection_display_key,
            &mut self.resource_collection_key,
            &mut self.global_collection_key,
            &mut self.request_body_processor,
            self.ruleset.parse_xml_into_args,
            &self.ruleset.web_app_id,
            self.request_body_error,
            self.request_body_error_message.as_deref(),
            self.request_body_processor_error_message.as_deref(),
            &mut self.audit_override,
            &mut self.audit_parts,
            &self.collections,
            &self.ruleset.resource_collection,
            &self.global_binding,
            self.ruleset.unicode_map.as_ref(),
            &mut self.labels,
            self.ruleset.phase_observer.as_deref(),
            self.observer_transaction_id,
            &mut self.messages,
            &mut self.message_contexts,
            &mut self.message_logdata_bytes,
            &mut self.message_text_bytes,
            &mut self.message_tag_bytes,
            &mut self.message_match_reasons,
            self.process_cpu_start,
            rule_outcomes.as_mut(),
        );
        let debug_write_error = rule_outcomes.and_then(|trace| trace.error);
        match evaluated {
            Ok(outcome) => {
                if let Some(error) = debug_write_error {
                    self.processing_failed = true;
                    return Err(error);
                }
                if phase != 2 && phase < 4 {
                    self.observe_phase_number(
                        phase,
                        PhaseBoundary::Finished,
                        Some(if outcome == Outcome::Continue {
                            PhaseResult::Continue
                        } else {
                            PhaseResult::Intervene
                        }),
                    );
                }
                Ok(outcome)
            }
            Err(error) => {
                self.processing_failed = true;
                if phase != 2 && phase < 4 {
                    self.observe_phase_number(
                        phase,
                        PhaseBoundary::Finished,
                        Some(PhaseResult::Error),
                    );
                }
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod persistent_collection_integration_tests {
    use super::LoadErrorKind;

    #[test]
    fn connection_phase_preserves_tag_byte_observation_and_transaction_isolation() {
        use super::{Engine, Request};
        let rules = Engine
            .load("SecRuleEngine On\nSecAction \"id:991201,phase:0,pass,nolog\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:991202,phase:1,pass,log,msg:'header',tag:'pear'\"\n")
            .unwrap();
        let mut first = rules.transaction(Request::new("GET"));
        assert_eq!(
            first.process_connection().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            first.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(first.message_tag_bytes(0), Some(&[b"pear".to_vec()][..]));

        let mut fresh = rules.transaction(Request::new("GET"));
        assert_eq!(
            fresh.process_connection().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            fresh.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(fresh.messages().len(), 1);
        assert_eq!(fresh.message_tag_bytes(0), Some(&[b"pear".to_vec()][..]));
    }

    #[test]
    fn late_response_attachment_is_borrowed_and_phase_scoped() {
        use super::{Engine, Header, Request, ResponseAttachmentError};
        let rules = Engine.load("SecRuleEngine On").unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let headers = [Header {
            name: b"X-Test",
            value: b"raw\xff",
        }];
        tx.attach_response_headers(&headers).unwrap();
        assert_eq!(tx.response_headers().unwrap().as_ptr(), headers.as_ptr());
        assert_eq!(
            tx.attach_response_headers(&headers),
            Err(ResponseAttachmentError::AlreadyAttached)
        );
        tx.process_response_headers().unwrap();
        assert_eq!(
            tx.attach_response_status(200),
            Err(ResponseAttachmentError::PhaseAlreadyProcessed)
        );
        let body = [0xff, 0];
        tx.attach_response_body(&body).unwrap();
        assert_eq!(tx.response_body().unwrap().as_ptr(), body.as_ptr());
        tx.process_response_body().unwrap();
        assert_eq!(
            tx.attach_response_body(&body),
            Err(ResponseAttachmentError::PhaseAlreadyProcessed)
        );
        let empty: &[u8] = &[];
        let mut other = rules.transaction(Request::new("GET"));
        other.attach_response_body(empty).unwrap();
        assert_eq!(other.response_body(), Some(empty));
        assert_eq!(tx.request_body(), None);
    }

    #[test]
    fn unsupported_load_features_have_stable_kind() {
        for source in [
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:910001,phase:1,unsupported_action\"\n",
            "SecRuleEngine On\nSecRule UNKNOWN_VARIABLE \"@streq x\" \"id:910002,phase:1,pass\"\n",
            "SecRequestBodyLimitAction Partial\n",
        ] {
            let error = super::Engine.load(source).unwrap_err();
            assert_eq!(error.kind(), LoadErrorKind::Unsupported, "{error}");
        }
        let error = super::Engine
            .load("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,notImplemented\"\n")
            .unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Unsupported, "{error}");
    }
    use super::{
        Engine, Header, Observer, Outcome, PhaseBoundary, PhaseEvent, PhaseResult, Request,
        collections::{Collection, CollectionStore},
    };

    #[test]
    fn elapsed_cpu_is_transaction_local_and_can_be_observed_after_thread_transfer() {
        let rules = Engine.load("SecRuleEngine On\n").unwrap();
        let first = rules.transaction(Request::new("GET"));
        let second = rules.transaction(Request::new("GET"));
        let elapsed = first.elapsed_cpu_seconds().unwrap();
        assert!(elapsed.is_finite() && elapsed >= 0.0);
        assert!(second.elapsed_cpu_seconds().unwrap().is_finite());
        let moved = std::thread::scope(|scope| {
            scope
                .spawn(move || first.elapsed_cpu_seconds().unwrap())
                .join()
                .unwrap()
        });
        assert!(moved.is_finite() && moved >= elapsed);
    }

    #[test]
    fn cookie_format_accepts_observed_values_and_rejects_unsupported_values() {
        for (format, expected) in [("0", 0), ("00", 0), ("2", 2), ("3", 3)] {
            let rules = Engine
                .load(&format!("SecCookieFormat {format}\nSecRuleEngine On\n"))
                .unwrap();
            assert_eq!(rules.cookie_format(), expected);
        }
        for format in ["1", "-1", "x"] {
            assert!(
                Engine
                    .load(&format!("SecCookieFormat {format}\nSecRuleEngine On\n"))
                    .is_err()
            );
        }
    }

    #[test]
    fn secaction_initcol_ip_binds_a_transaction_local_literal_key() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:900001,phase:1,initcol:ip=192.0.2.7,pass,nolog\"\n").unwrap();
        let mut first = rules.transaction(Request::new("GET"));
        let second = rules.transaction(Request::new("GET"));
        first.process_request_headers().unwrap();
        assert_eq!(first.ip_collection_key(), Some("192.0.2.7"));
        assert_eq!(second.ip_collection_key(), None);
    }

    #[test]
    fn secaction_resource_member_assignment_is_shared_and_key_scoped() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:900090,phase:1,initcol:resource=fruit-basket,pass,nolog\"\nSecAction \"id:900092,phase:1,setvar:RESOURCE.label=pear-label,pass,nolog\"\n").unwrap();
        let mut writer = rules.transaction(Request::new("GET"));
        writer.process_request_headers().unwrap();
        assert_eq!(writer.resource_collection_key(), Some("fruit-basket"));
        let mut reader = rules.transaction(Request::new("GET"));
        reader.process_request_headers().unwrap();
        assert_eq!(
            reader
                .bind_resource("fruit-basket")
                .unwrap()
                .get("label")
                .unwrap(),
            Some(b"pear-label".to_vec())
        );
        assert_eq!(
            reader
                .bind_resource("other-basket")
                .unwrap()
                .get("label")
                .unwrap(),
            None
        );

        let invalid = Engine.load("SecRuleEngine On\nSecAction \"id:900091,phase:1,setvar:RESOURCE.label=pear-label,pass,nolog\"\n").unwrap();
        let mut unbound = invalid.transaction(Request::new("GET"));
        assert_eq!(
            unbound.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(unbound.resource_collection_key(), None);
    }

    #[test]
    fn resource_initcol_projects_keyed_request_header_macro() {
        let rules = Engine.load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:900095,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Bucket},pass,nolog\"\n",
            "SecAction \"id:900096,phase:1,setvar:RESOURCE.label=pear,pass,nolog\"\n",
        )).unwrap();
        let repeated = [
            Header {
                name: b"X-Bucket",
                value: b"fruit-a",
            },
            Header {
                name: b"X-Bucket",
                value: b"fruit-b",
            },
        ];
        let mut first = rules.transaction(Request::new("GET").with_headers(&repeated));
        first.process_request_headers().unwrap();
        assert_eq!(first.resource_collection_key(), Some("fruit-b"));
        let mut second = rules.transaction(Request::new("GET").with_headers(&repeated));
        second.process_request_headers().unwrap();
        assert_eq!(
            second
                .bind_resource("fruit-b")
                .unwrap()
                .get("label")
                .unwrap(),
            Some(b"pear".to_vec())
        );
        assert_eq!(
            second
                .bind_resource("fruit-a")
                .unwrap()
                .get("label")
                .unwrap(),
            None
        );

        // Empty expansions are valid rule-selected RESOURCE keys. The public
        // host bind API remains strict about empty literal keys.
        for headers in [
            &[][..],
            &[Header {
                name: b"X-Bucket",
                value: b"",
            }][..],
        ] {
            let mut tx = rules.transaction(Request::new("GET").with_headers(headers));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                super::Outcome::Continue
            );
            assert_eq!(tx.resource_collection_key(), Some(""));
        }
        let mut later_absent = rules.transaction(Request::new("GET"));
        assert_eq!(
            later_absent.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(later_absent.resource_collection_key(), Some(""));

        for reference in ["request_headers:x-bucket", "REQUEST_HEADERS.X-Bucket"] {
            let variant = Engine
                .load(&format!(
                    "SecRuleEngine On\nSecAction \"id:900097,phase:1,initcol:resource=%{{{reference}}},pass,nolog\"\n"
                ))
                .unwrap();
            let mixed_name = [Header {
                name: b"x-bucket",
                value: b"fruit-variant",
            }];
            let mut tx = variant.transaction(Request::new("GET").with_headers(&mixed_name));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.resource_collection_key(), Some("fruit-variant"));
        }
    }

    #[test]
    fn resource_empty_rule_key_can_be_cleared_across_transactions() {
        let rules = Engine.load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:900101,phase:1,initcol:resource=%{REQUEST_HEADERS:X-Bucket},pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:900102,phase:1,setvar:RESOURCE.label=plum,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:900103,phase:1,setvar:!RESOURCE.label,pass,nolog\"\n",
            "SecRule RESOURCE:label \"@streq plum\" \"id:900104,phase:1,pass,log,msg:'stale label'\"\n",
        )).unwrap();

        for method in ["POST", "DELETE"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                super::Outcome::Continue
            );
            assert_eq!(tx.resource_collection_key(), Some(""));
        }

        let mut reader = rules.transaction(Request::new("GET"));
        assert_eq!(
            reader.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert!(
            !reader
                .messages()
                .iter()
                .any(|message| message.rule_id.to_string() == "900104")
        );
    }

    #[test]
    fn matched_rule_initcol_precedes_setvar_and_following_ip_reader() {
        let rules = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:900030,phase:1,initcol:ip=192.0.2.30,setvar:IP.count=1,pass,nolog"
SecRule IP:count "@streq 1" "id:900031,phase:1,deny,status:403"
"#).unwrap();
        let mut post = rules.transaction(Request::new("POST"));
        // Native v3.0.17 does not expose this first-bound writer value to
        // the later reader in the same POST transaction (see TX-004).
        assert_eq!(
            post.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(post.ip_collection_key(), Some("192.0.2.30"));
        let mut get = rules.transaction(Request::new("GET"));
        assert_eq!(
            get.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 403,
                rule_id: 900031
            }
        );
        assert_eq!(get.ip_collection_key(), None);
        assert_eq!(
            rules.collections().get(Collection::Ip, ":count").unwrap(),
            Some(b"1".to_vec())
        );
        // The distinct later transaction does read the write, as it does in
        // native writer-reader.rules; this assertion is intentionally not a
        // same-transaction reader-order assertion.
        let mut later = rules.transaction(Request::new("GET"));
        assert_eq!(
            later.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 403,
                rule_id: 900031
            }
        );
    }

    #[test]
    fn conditional_initcol_effect_is_visible_to_later_transaction_not_same_rule_chain() {
        let rules = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:91001,phase:1,initcol:ip=198.51.100.91,setvar:IP.marker=green,pass,nolog"
SecRule IP:marker "@streq green" "id:91002,phase:1,deny,status:420,nolog"
"#).unwrap();

        let mut fresh = rules.transaction(Request::new("GET"));
        assert_eq!(
            fresh.process_request_headers().unwrap(),
            super::Outcome::Continue
        );

        let mut writer = rules.transaction(Request::new("POST"));
        assert_eq!(
            writer.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(writer.ip_collection_key(), Some("198.51.100.91"));
        // Native POST absence alone cannot prove the IP reader evaluated:
        // its own predicate could be skipped or see a different collection
        // view. Keep this Rust result separate from the native observation;
        // the next-transaction readback is independently asserted below.

        let mut reader = rules.transaction(Request::new("GET"));
        assert_eq!(
            reader.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 420,
                rule_id: 91002
            }
        );
    }

    #[test]
    fn method_gated_reader_control_executes_for_post() {
        // This control separates method gating from the IP collection-view
        // question in the native comparison; both conditions are matched.
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:91004,phase:1,deny,status:421,nolog"
"#,
            )
            .unwrap();
        let mut post = rules.transaction(Request::new("POST"));
        assert_eq!(
            post.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 421,
                rule_id: 91004
            }
        );
        let mut get = rules.transaction(Request::new("GET"));
        assert_eq!(
            get.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    // Preserve exact historical #94 reproducer from PR evidence 7707556537.
    #[test]
    fn gap_0002_sec_rule_literal_initcol_historical_fixture_loads_and_runs() {
        let rules = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:73301,phase:1,initcol:ip=198.51.100.92,setvar:IP.marker=green,pass,nolog"
SecRule IP:marker "@streq green" "id:73302,phase:1,initcol:ip=198.51.100.92,deny,status:420"
"#).unwrap();
        let mut post = rules.transaction(Request::new("POST"));
        assert_eq!(
            post.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(post.ip_collection_key(), Some("198.51.100.92"));
        let mut get = rules.transaction(Request::new("GET"));
        assert_eq!(
            get.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 420,
                rule_id: 73302
            }
        );
        assert_eq!(get.ip_collection_key(), Some("198.51.100.92"));
    }

    #[test]
    fn matched_rule_can_change_ip_key_and_reader_sees_new_key_only() {
        let rules = Engine.load(r#"SecRuleEngine On
SecAction "id:900032,phase:1,initcol:ip=192.0.2.32,setvar:IP.count=old,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:900033,phase:1,initcol:ip=192.0.2.33,setvar:IP.count=new,pass,nolog"
SecRule IP:count "@streq new" "id:900034,phase:1,deny,status:403"
"#).unwrap();
        let mut post = rules.transaction(Request::new("POST"));
        assert_eq!(
            post.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(post.ip_collection_key(), Some("192.0.2.33"));
        let mut get = rules.transaction(Request::new("GET"));
        assert_eq!(
            get.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 403,
                rule_id: 900034
            }
        );
    }

    #[test]
    fn ip_setvar_mutates_shared_store_and_isolates_keys() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:900002,phase:1,initcol:ip=192.0.2.7,pass,nolog\"\nSecAction \"id:900003,phase:1,setvar:IP.count=1,pass,nolog\"\n").unwrap();
        let mut first = rules.transaction(Request::new("GET"));
        first.process_request_headers().unwrap();
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "192.0.2.7:count")
                .unwrap(),
            Some(b"1".to_vec())
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "192.0.2.8:count")
                .unwrap(),
            None
        );
    }

    #[test]
    fn expirevar_zero_expires_only_the_bound_ip_member() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:900006,phase:1,initcol:ip=fruit-a,setvar:IP.color=green,expirevar:ip.color=0,pass,nolog\"\n").unwrap();
        let mut writer = rules.transaction(Request::new("GET"));
        writer.process_request_headers().unwrap();
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "fruit-a:color")
                .unwrap(),
            None
        );
    }

    #[test]
    fn ip_collection_message_macros_read_the_selected_collection_after_expirevar() {
        let later = Engine.load("SecRuleEngine On\nSecAction \"initcol:ip='127.0.0.1',id:9500,phase:1\"\nSecRule ARGS \"@rx value\" \"id:9501,phase:2,setvar:ip.mycount1=100,expirevar:ip.mycount1=60,pass\"\nSecRule &IP:mycount1 \"@eq 1\" \"id:9502,phase:2,pass,log,msg:'mycount1 is %{ip.mycount1}'\"\n").unwrap();
        let mut tx = later.transaction(Request::with_uri(b"GET", b"/?key=value"));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert!(
            tx.messages()
                .iter()
                .any(|message| { message.message.as_deref() == Some("mycount1 is 100") })
        );

        let immediate = Engine.load("SecRuleEngine On\nSecAction \"initcol:ip='127.0.0.1',id:9510,phase:1\"\nSecRule ARGS \"@rx value\" \"id:9511,phase:2,setvar:ip.mycount1=100,expirevar:ip.mycount1=0,pass\"\nSecRule &IP:mycount1 \"@eq 0\" \"id:9512,phase:2,pass,log,msg:'mycount1 is %{ip.mycount1}'\"\n").unwrap();
        let mut tx = immediate.transaction(Request::with_uri(b"GET", b"/?key=value"));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert!(
            tx.messages()
                .iter()
                .any(|message| { message.message.as_deref() == Some("mycount1 is ") })
        );
    }

    #[test]
    fn ip_macro_in_own_message_precedes_zero_expiry_runtime_action() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:9520,phase:1,initcol:ip='127.0.0.1',setvar:ip.label=apple,pass,nolog\"\nSecRule REMOTE_ADDR \"@ipMatch 127.0.0.1\" \"id:9521,phase:1,pass,log,msg:'label=%{IP.label}',expirevar:ip.label=0\"\n").unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"127.0.0.1"));
        tx.process_request_headers().unwrap();
        // The two-rule oracle control reports label= because initcol and
        // setvar share a SecAction; this is distinct from the seeded control.
        assert!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("label="))
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "127.0.0.1:label")
                .unwrap(),
            None
        );
    }

    #[test]
    fn ip_macro_in_own_message_reads_previously_bound_value_before_expiry() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:9523,phase:1,initcol:ip='127.0.0.1',pass,nolog\"\nSecAction \"id:9524,phase:1,setvar:ip.label=apple,pass,nolog\"\nSecRule REMOTE_ADDR \"@ipMatch 127.0.0.1\" \"id:9525,phase:1,pass,log,msg:'label=%{IP.label}',expirevar:ip.label=0\"\n").unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"127.0.0.1"));
        tx.process_request_headers().unwrap();
        assert!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("label=apple"))
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "127.0.0.1:label")
                .unwrap(),
            None
        );
    }

    #[test]
    fn ip_macro_in_own_logdata_reads_previously_bound_value_before_expiry() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:9530,phase:1,initcol:ip='127.0.0.1',pass,nolog\"\nSecAction \"id:9531,phase:1,setvar:ip.label=pear,pass,nolog\"\nSecRule REMOTE_ADDR \"@ipMatch 127.0.0.1\" \"id:9532,phase:1,pass,log,msg:'m=%{IP.label}',logdata:'d=%{IP.label}',expirevar:ip.label=0,tag:fruit-expiry\"\n").unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_remote_addr(b"127.0.0.1"));
        tx.process_request_headers().unwrap();
        let message = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == 9532)
            .unwrap();
        assert_eq!(message.message.as_deref(), Some("m=pear"));
        assert_eq!(message.logdata.as_deref(), Some("d=pear"));
        assert_eq!(message.tags, ["fruit-expiry"]);
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "127.0.0.1:label")
                .unwrap(),
            None
        );
    }

    #[test]
    fn expirevar_expires_bound_global_and_resource_members_across_transactions() {
        let global_store = crate::collections::GlobalCollection::new();
        let global = Engine.load("SecRuleEngine On\nSecAction \"id:900080,phase:1,setvar:GLOBAL.color=green,setvar:GLOBAL.shape=round,pass,nolog\"\nSecAction \"id:900082,phase:1,expirevar:global.color=0,pass,nolog\"\n").unwrap().with_global_state(&global_store);
        let mut tx = global.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let binding = global_store.bind();
        assert_eq!(binding.get("color").unwrap(), None);
        assert_eq!(binding.get("shape").unwrap(), Some(b"round".to_vec()));
        assert_eq!(binding.get_for("other", "color").unwrap(), None);

        let resource = Engine.load("SecRuleEngine On\nSecAction \"id:900081,phase:1,initcol:resource=fruit-resource,pass,nolog\"\nSecAction \"id:900084,phase:1,setvar:RESOURCE.color=green,setvar:RESOURCE.shape=round,pass,nolog\"\nSecAction \"id:900083,phase:1,expirevar:resource.color=0,pass,nolog\"\n").unwrap();
        let mut tx = resource.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let binding = resource.resource_collection.bind("fruit-resource").unwrap();
        assert_eq!(binding.get("color").unwrap(), None);
        assert_eq!(binding.get("shape").unwrap(), Some(b"round".to_vec()));
        assert_eq!(
            resource
                .resource_collection
                .bind("other")
                .unwrap()
                .get("color")
                .unwrap(),
            None
        );
    }

    #[test]
    fn expirevar_execution_reports_invalid_inputs_as_typed_errors() {
        for expression in [
            "ip.color=",
            "ip.color=-1",
            "ip.color=1.5",
            "ip.color=18446744073709551616",
            "global.color=-1",
        ] {
            let rules = Engine.load(&format!("SecRuleEngine On\nSecAction \"id:900070,phase:1,initcol:ip=fruit-invalid,expirevar:{expression},pass,nolog\"\n")).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            assert!(
                matches!(
                    tx.process_request_headers(),
                    Err(super::TransactionError::State(
                        super::state::StateError::InvalidSetVar(_)
                    ))
                ),
                "{expression}"
            );
        }
    }

    #[test]
    fn expirevar_execution_missing_member_is_not_created_and_order_is_observable() {
        let missing = Engine.load("SecRuleEngine On\nSecAction \"id:900071,phase:1,initcol:ip=fruit-missing,expirevar:ip.absent=50,pass,nolog\"\n").unwrap();
        let mut tx = missing.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            missing
                .collections()
                .get(Collection::Ip, "fruit-missing:absent")
                .unwrap(),
            None
        );

        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:900072,phase:1,initcol:ip=fruit-order,pass,nolog\"\nSecAction \"id:900074,phase:1,expirevar:ip.color=60,setvar:IP.color=green,pass,nolog\"\n").unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "fruit-order:color")
                .unwrap(),
            Some(b"green".to_vec())
        );
        // The native reverse ordering gives the subsequently written value
        // the deadline created by expirevar on the then-missing member.
        assert_eq!(
            rules
                .collections()
                .get_at(
                    Collection::Ip,
                    "fruit-order:color",
                    std::time::SystemTime::now() + std::time::Duration::from_secs(60),
                )
                .unwrap(),
            None
        );
    }

    #[test]
    fn expirevar_overwrite_replaces_expiry_and_alternate_key_is_isolated() {
        let rules = Engine.load("SecRuleEngine On\nSecAction \"id:900073,phase:1,initcol:ip=fruit-overwrite,setvar:IP.color=green,expirevar:ip.color=60,expirevar:ip.color=0,pass,nolog\"\n").unwrap();
        // Seed another member in this engine's shared store before exercising
        // the actual rule through a public transaction.
        let store = rules.collections();
        store
            .store(Collection::Ip, "fruit-other:color", b"blue".as_slice())
            .unwrap();
        assert_eq!(
            store.get(Collection::Ip, "fruit-other:color").unwrap(),
            Some(b"blue".to_vec())
        );
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            store.get(Collection::Ip, "fruit-overwrite:color").unwrap(),
            None
        );
        assert_eq!(
            store.get(Collection::Ip, "fruit-other:color").unwrap(),
            Some(b"blue".to_vec())
        );
    }

    #[test]
    fn same_rule_initcol_is_not_visible_to_setvar_until_the_next_rule() {
        let rules = Engine.load(
            "SecRuleEngine On\nSecAction \"id:900004,phase:1,initcol:ip=192.0.2.7,setvar:IP.count=1,pass,nolog\"\nSecRule IP:count \"@streq 1\" \"id:900005,phase:1,deny,status:403\"\n",
        ).unwrap();
        let mut transaction = rules.transaction(Request::new("GET"));
        assert_eq!(
            transaction.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "192.0.2.7:count")
                .unwrap(),
            None
        );
    }

    #[test]
    // Distinguish changing the selected key from first-time binding: the IP
    // writer uses the already-bound key for its write, while initcol's new
    // key applies to subsequent rules. This is not evidence that an unbound
    // transaction's conditional initcol makes a later same-request reader
    // observe the write (the native controls for that remain unresolved).
    fn later_initcol_does_not_discard_ip_write_to_previously_active_key() {
        let rules = Engine.load(
            "SecRuleEngine On\nSecAction \"id:900031,phase:1,initcol:ip=192.0.2.7,pass,nolog\"\nSecAction \"id:900032,phase:1,initcol:ip=192.0.2.8,setvar:IP.count=1,pass,nolog\"\nSecAction \"id:900033,phase:1,initcol:ip=192.0.2.7,pass,nolog\"\nSecRule IP:count \"@streq 1\" \"id:900034,phase:1,deny,status:419\"\n",
        )
        .unwrap();
        let mut transaction = rules.transaction(Request::new("GET"));
        assert_eq!(
            transaction.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 419,
                rule_id: 900034
            }
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "192.0.2.7:count")
                .unwrap(),
            Some(b"1".to_vec())
        );
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "192.0.2.8:count")
                .unwrap(),
            None
        );
    }

    #[test]
    fn ip_setvar_expands_match_and_request_context_but_preserves_literals() {
        let rules = Engine.load(
            r#"SecRuleEngine On
SecAction "id:900041,phase:1,initcol:ip=192.0.2.41,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:900042,phase:1,pass,setvar:IP.match=%{MATCHED_VAR},setvar:IP.method=%{REQUEST_METHOD},setvar:IP.literal=literal-value"
"#,
        ).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        let store = rules.collections();
        assert_eq!(
            store.get(Collection::Ip, "192.0.2.41:match").unwrap(),
            Some(b"POST".to_vec())
        );
        assert_eq!(
            store.get(Collection::Ip, "192.0.2.41:method").unwrap(),
            Some(b"POST".to_vec())
        );
        assert_eq!(
            store.get(Collection::Ip, "192.0.2.41:literal").unwrap(),
            Some(b"literal-value".to_vec())
        );
    }

    #[test]
    fn matched_var_is_scoped_to_chain_and_does_not_leak_between_rules_or_transactions() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:900081,phase:1,pass,nolog"
SecRule MATCHED_VAR "@streq POST" "id:900082,phase:1,deny,status:403"
"#,
            )
            .unwrap();
        let mut post = rules.transaction(Request::new("POST"));
        assert_eq!(
            post.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        let mut get = rules.transaction(Request::new("GET"));
        assert_eq!(
            get.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_var_in_chain_child_uses_parent_match_context() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:fruit "@streq pear" "id:900093,phase:1,deny,status:452,chain"
SecRule MATCHED_VAR "@streq pear"
"#,
            )
            .unwrap();
        let headers = [Header {
            name: b"Fruit",
            value: b"pear",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 452,
                rule_id: 900093
            }
        );
    }

    #[test]
    fn matched_var_advances_to_each_successful_chain_link() {
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule TX:first \"@streq apple\" \"id:900110,phase:1,deny,status:470,chain\"\n",
                "SecRule TX:second \"@streq pear\" \"chain\"\n",
                "SecRule MATCHED_VAR \"@streq pear\"\n",
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.tx_set("first", b"apple").unwrap();
        tx.tx_set("second", b"pear").unwrap();
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 470,
                rule_id: 900110,
            }
        );
    }

    #[test]
    fn tx_member_dot_and_colon_select_same_rule_variable() {
        for (id, selector, value, should_match) in [
            (99020, "TX.fruit", "apple", true),
            (99021, "TX:fruit", "apple", true),
            (99022, "TX.Fruit", "apple", true),
            (99023, "TX:absent", "apple", false),
            (99024, "TX.absent", "apple", false),
        ] {
            let rules = Engine.load(&format!(
                "SecRuleEngine On\nSecRule {selector} \"@streq apple\" \"id:{id},phase:1,deny,status:432\"\n"
            )).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            tx.tx_set("fruit", value.as_bytes()).unwrap();
            assert_eq!(
                matches!(
                    tx.process_request_headers().unwrap(),
                    super::Outcome::Deny { .. }
                ),
                should_match,
                "{selector}"
            );
        }
        // The host API remains intentionally stricter than rule spellings.
        let rules = Engine.load("SecRuleEngine On\n").unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.tx_set("fruit", b"apple").unwrap();
        assert!(tx.tx_get("fruit").is_ok());
        assert!(tx.tx_get("fruit-label").is_err());
    }

    #[test]
    fn matched_var_chain_order_and_missing_or_invalid_links() {
        let reversed = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule TX:first \"@streq pear\" \"id:900111,phase:1,deny,status:471,chain\"\n",
                "SecRule TX:second \"@streq apple\" \"chain\"\n",
                "SecRule MATCHED_VAR \"@streq apple\"\n",
            ))
            .unwrap();
        let mut tx = reversed.transaction(Request::new("GET"));
        tx.tx_set("first", b"pear").unwrap();
        tx.tx_set("second", b"apple").unwrap();
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 471,
                rule_id: 900111
            }
        );

        let missing = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule TX:first \"@streq apple\" \"id:900112,phase:1,deny,status:472,chain\"\n",
                "SecRule TX:absent \"@streq pear\" \"chain\"\n",
                "SecRule MATCHED_VAR \"@streq apple\"\n",
            ))
            .unwrap();
        let mut tx = missing.transaction(Request::new("GET"));
        tx.tx_set("first", b"apple").unwrap();
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );

        let invalid = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule TX:first \"@streq apple\" \"id:900113,phase:1,deny,status:473,chain\"\n",
                "SecRule TX:second \"@streq pear\" \"chain\"\n",
                "SecRule MATCHED_VAR \"@gt 0\"\n",
            ))
            .unwrap();
        let mut tx = invalid.transaction(Request::new("GET"));
        tx.tx_set("first", b"apple").unwrap();
        tx.tx_set("second", b"pear").unwrap();
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_var_name_target_uses_chain_match_name_and_resets() {
        let chain = Engine
            .load(
                r#"SecRuleEngine On
SecRule ARGS:color "@streq green" "id:900096,phase:1,deny,status:461,chain"
SecRule MATCHED_VAR_NAME "@streq ARGS:color"
"#,
            )
            .unwrap();
        let mut positive = chain.transaction(Request::with_uri(b"GET", b"/?color=green"));
        assert_eq!(
            positive.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 461,
                rule_id: 900096
            }
        );
        let mut negative = chain.transaction(Request::with_uri(b"GET", b"/?color=blue"));
        assert_eq!(
            negative.process_request_headers().unwrap(),
            super::Outcome::Continue
        );

        let independent = Engine
            .load(
                r#"SecRuleEngine On
SecRule ARGS:color "@streq green" "id:900097,phase:1,pass,nolog"
SecRule MATCHED_VAR_NAME "@streq ARGS:color" "id:900098,phase:1,deny,status:462"
"#,
            )
            .unwrap();
        let mut first = independent.transaction(Request::with_uri(b"GET", b"/?color=green"));
        assert_eq!(
            first.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        // This fresh transaction must not inherit the preceding green match context.
        let mut reused = independent.transaction(Request::with_uri(b"GET", b"/?color=blue"));
        assert_eq!(
            reused.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_var_name_target_rejects_empty_selector() {
        assert!(
            Engine
                .load("SecRule MATCHED_VAR_NAME: \"@streq x\" \"id:900099,phase:1,pass\"\n")
                .is_err()
        );
    }

    #[test]
    fn matched_var_name_target_matches_multibyte_argument_label() {
        let rules = Engine
            .load(
                "SecRuleEngine On\nSecRule ARGS:café \"@streq green\" \"id:900100,phase:1,deny,status:463,chain\"\nSecRule MATCHED_VAR_NAME \"@streq ARGS:café\"\n",
            )
            .unwrap();
        let args = [crate::Argument {
            name: "café".as_bytes(),
            value: b"green",
        }];
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_arguments(&args));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 463,
                rule_id: 900100
            }
        );
    }

    #[test]
    fn matched_vars_regex_selector_filters_chain_snapshot() {
        let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:quince \"@streq pear\" \"id:900110,phase:1,pass,nolog,chain\"\nSecRule MATCHED_VARS:/^ARGS_GET:quince$/ \"@streq pear\" \"setvar:TX.regex_selected=yes\"\nSecRule TX:regex_selected \"@streq yes\" \"id:900111,phase:1,deny,status:466\"\n").unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?quince=pear"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 466,
                rule_id: 900111
            }
        );
    }

    #[test]
    fn matched_vars_regex_selector_is_caseless_and_matches_substrings() {
        let rules = Engine
            .load(
                "SecRuleEngine On\nSecRule ARGS_GET:quince \"@streq pear\" \"id:900112,phase:1,pass,nolog,chain\"\nSecRule MATCHED_VARS:/quinc/ \"@streq pear\" \"setvar:TX.regex_selected=yes\"\nSecRule TX:regex_selected \"@streq yes\" \"id:900113,phase:1,deny,status:467\"\n",
            )
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?quince=pear"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 467,
                rule_id: 900113
            }
        );
    }

    #[test]
    fn matched_vars_regex_alternation_requires_quoting() {
        let unquoted = Engine.load(
            "SecRuleEngine On\nSecRule MATCHED_VARS:/^ARGS_GET:(?:quince|plum)$/ \"@streq pear\" \"id:900114,phase:1,pass,nolog\"\n",
        );
        assert!(unquoted.is_err());

        let quoted = Engine
            .load(
                "SecRuleEngine On\nSecRule ARGS_GET:quince \"@streq pear\" \"id:900115,phase:1,pass,nolog,chain\"\nSecRule MATCHED_VARS:'/^ARGS_GET:(?:quince|plum)$/' \"@streq pear\" \"setvar:TX.regex_alternation=matched\"\nSecRule TX:regex_alternation \"@streq matched\" \"id:900116,phase:1,deny,status:468\"\n",
            )
            .unwrap();
        let mut tx = quoted.transaction(Request::with_uri(b"GET", b"/?quince=pear"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 468,
                rule_id: 900116
            }
        );
    }

    #[test]
    fn matched_var_absence_and_nonmatching_rules_do_not_invent_context() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule MATCHED_VAR "@streq POST" "id:900084,phase:1,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:900085,phase:1,pass,nolog"
SecRule MATCHED_VAR "@streq POST" "id:900087,phase:1,deny,status:403"
"#,
            )
            .unwrap();
        let mut post = rules.transaction(Request::new("POST"));
        assert_eq!(
            post.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        let mut get = rules.transaction(Request::new("GET"));
        assert_eq!(
            get.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_var_target_is_absent_in_independent_later_phase_rules() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:fruit "@streq apple" "id:900088,phase:1,pass,nolog"
SecRule REQUEST_HEADERS:fruit "@streq orange" "id:900089,phase:1,pass,nolog"
SecRule MATCHED_VAR "@streq apple" "id:900090,phase:2,deny,status:403"
"#,
            )
            .unwrap();
        let headers = [
            Header {
                name: b"Fruit",
                value: b"apple",
            },
            Header {
                name: b"Fruit",
                value: b"",
            },
        ];
        let request = Request::new("GET").with_headers(&headers);
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(tx.process_request_body().unwrap(), super::Outcome::Continue);

        let empty_rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:fruit "@rx ^$" "id:900091,phase:1,pass,nolog"
SecRule MATCHED_VAR "@rx ^$" "id:900092,phase:1,deny,status:419"
"#,
            )
            .unwrap();
        let empty_headers = [Header {
            name: b"Fruit",
            value: b"",
        }];
        let mut empty = empty_rules.transaction(Request::new("GET").with_headers(&empty_headers));
        assert_eq!(
            empty.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_vars_reads_plural_chain_match_values_without_leaking_context() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:fruit "@streq pear" "id:900083,phase:1,deny,status:453,chain"
SecRule MATCHED_VARS "@streq pear" ""
SecRule MATCHED_VARS "@streq pear" "id:900094,phase:1,deny,status:454"
"#,
            )
            .unwrap();
        let headers = [Header {
            name: b"Fruit",
            value: b"pear",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 453,
                rule_id: 900083
            }
        );

        let no_context = Engine
            .load("SecRuleEngine On\nSecRule MATCHED_VARS \"@streq pear\" \"id:900095,phase:1,deny,status:455\"\n")
            .unwrap();
        let mut tx = no_context.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_vars_accumulates_distinct_successful_chain_links_and_resets() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:X-First "@streq apple" "id:900096,phase:1,deny,status:456,chain"
SecRule REQUEST_HEADERS:X-Second "@streq pear" "chain"
SecRule MATCHED_VARS "@streq pear" "chain"
SecRule MATCHED_VARS "@streq apple"
"#,
            )
            .unwrap();
        let headers = [
            Header {
                name: b"X-First",
                value: b"apple",
            },
            Header {
                name: b"X-Second",
                value: b"pear",
            },
        ];
        let request = Request::new("GET").with_headers(&headers);
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 456,
                rule_id: 900096
            }
        );

        let mut fresh = rules.transaction(Request::new("GET"));
        assert_eq!(
            fresh.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_plural_literal_keys_select_chain_values_and_names() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule ARGS:keyI "@streq value" "id:900105,phase:1,deny,status:463,chain"
SecRule ARGS:keyII "@streq other_value" "chain"
SecRule MATCHED_VARS:ARGS:keyII "@streq other_value" "chain"
SecRule MATCHED_VARS_NAMES:ARGS:keyI "@streq ARGS:keyI"
"#,
            )
            .unwrap();
        let request = || Request::with_uri(b"GET", b"/?keyI=value&keyII=other_value");
        let mut tx = rules.transaction(request());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 463,
                rule_id: 900105
            }
        );

        // The keyed selector is empty outside a chain, and the chain context is
        // discarded before a subsequent ordinary rule and a fresh transaction.
        let absent = Engine
            .load(
                r#"SecRuleEngine On
SecRule MATCHED_VARS:ARGS:keyII "@streq other_value" "id:900106,phase:1,deny,status:464"
"#,
            )
            .unwrap();
        let mut tx = absent.transaction(request());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        let missing = Engine
            .load(
                r#"SecRuleEngine On
SecRule ARGS:keyI "@streq value" "id:900107,phase:1,deny,status:465,chain"
SecRule ARGS:keyII "@streq other_value" "chain"
SecRule MATCHED_VARS:ARGS:missing "@streq other_value"
"#,
            )
            .unwrap();
        let mut tx = missing.transaction(request());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn matched_vars_names_reads_chain_target_names_not_values() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS:Fruit "@streq pear" "id:900097,phase:1,deny,status:457,chain"
SecRule MATCHED_VARS_NAMES "@streq REQUEST_HEADERS:Fruit"
"#,
            )
            .unwrap();
        let headers = [Header {
            name: b"Fruit",
            value: b"pear",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 457,
                rule_id: 900097
            }
        );
    }

    #[test]
    fn keyed_header_name_targets_keep_original_candidate_spelling() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS_NAMES:x-fruit-stand "@streq X-Fruit-Stand" "id:900108,phase:1,pass,nolog,chain"
SecRule MATCHED_VAR_NAME "@streq REQUEST_HEADERS_NAMES:X-Fruit-Stand" "nolog"
SecRule RESPONSE_HEADERS_NAMES:x-fruit-stand "@streq X-Fruit-Stand" "id:900109,phase:3,deny,status:469,chain"
SecRule MATCHED_VAR_NAME "@streq RESPONSE_HEADERS_NAMES:X-Fruit-Stand" "nolog"
"#,
            )
            .unwrap();
        let request_headers = [Header {
            name: b"X-Fruit-Stand",
            value: b"apple",
        }];
        let response_headers = [Header {
            name: b"X-Fruit-Stand",
            value: b"pear",
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_headers(&request_headers)
                .with_response_headers(&response_headers),
        );
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(
            tx.process_response_headers().unwrap(),
            super::Outcome::Deny {
                status: 469,
                rule_id: 900109
            }
        );
    }

    #[test]
    fn matched_vars_names_bare_target_distinguishes_names_and_cleans_up() {
        let name_rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule ARGS:apple "@streq pear" "id:900098,phase:1,deny,status:461,chain"
SecRule MATCHED_VARS_NAMES "@streq ARGS:apple" "chain"
SecRule REQUEST_METHOD "@streq GET"
"#,
            )
            .unwrap();
        let request = || Request::with_uri(b"GET", b"/fruit?apple=pear");
        let mut tx = name_rules.transaction(request());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 461,
                rule_id: 900098
            }
        );
        let mut fresh = name_rules.transaction(Request::with_uri(b"GET", b"/fruit?orange=lime"));
        assert_eq!(
            fresh.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        let mut repeated = name_rules.transaction(request());
        assert_eq!(
            repeated.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 461,
                rule_id: 900098
            }
        );

        let value_rules = Engine
            .load(
                r#"SecRuleEngine On
SecRule ARGS:apple "@streq pear" "id:900099,phase:1,deny,status:462,chain"
SecRule MATCHED_VARS "@streq ARGS:apple" "chain"
SecRule REQUEST_METHOD "@streq GET"
"#,
            )
            .unwrap();
        let mut tx = value_rules.transaction(request());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
        let independent = Engine
            .load(
                r#"SecRule ARGS:apple "@streq pear" "id:900100,phase:1,pass,nolog"
SecRule MATCHED_VARS_NAMES "@streq ARGS:apple" "id:900101,phase:1,deny,status:460"
"#,
            )
            .unwrap();
        let mut tx = independent.transaction(request());
        assert_eq!(
            tx.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn ip_setvar_missing_match_context_is_an_error_not_a_literal_or_empty_value() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecAction "id:900043,phase:1,initcol:ip=192.0.2.43,pass,nolog"
SecAction "id:900044,phase:1,setvar:IP.value=%{MATCHED_VAR},pass,nolog"
"#,
            )
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert!(tx.process_request_headers().is_err());
        assert_eq!(
            rules
                .collections()
                .get(Collection::Ip, "192.0.2.43:value")
                .unwrap(),
            None
        );
    }

    #[test]
    fn engine_ip_selector_reads_shared_value_across_transactions() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecAction "id:900010,phase:1,initcol:ip=192.0.2.7,pass,nolog"
SecAction "id:900013,phase:1,setvar:IP.count=1,pass,nolog"
SecRule IP:count "@streq 1" "id:900011,phase:1,deny,status:403"
"#,
            )
            .unwrap();
        let mut writer = rules.transaction(Request::new("GET"));
        assert_eq!(
            writer.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 403,
                rule_id: 900011
            }
        );
        let mut reader = rules.transaction(Request::new("GET"));
        assert_eq!(
            reader.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 403,
                rule_id: 900011
            }
        );

        let isolated = Engine
            .load(
                r#"SecRuleEngine On
SecRule IP:count "@streq 1" "id:900012,phase:1,deny,status:403"
"#,
            )
            .unwrap();
        let mut other = isolated.transaction(Request::new("GET"));
        assert_eq!(
            other.process_request_headers().unwrap(),
            super::Outcome::Continue
        );
    }

    #[test]
    fn ip_selector_works_with_positive_and_negative_regex_operators() {
        let rules = Engine
            .load(
                r#"SecRuleEngine On
SecAction "id:900020,phase:1,initcol:ip=192.0.2.9,pass,nolog"
SecAction "id:900023,phase:1,setvar:IP.name=alpha,pass,nolog"
SecRule IP:name "@rx ^alpha$" "id:900021,phase:1,deny,status:403"
SecRule IP:name "!@rx ^beta$" "id:900022,phase:1,deny,status:418"
"#,
            )
            .unwrap();
        let mut transaction = rules.transaction(Request::new("GET"));
        assert_eq!(
            transaction.process_request_headers().unwrap(),
            super::Outcome::Deny {
                status: 403,
                rule_id: 900021
            }
        );
    }

    #[test]
    fn relevant_audit_status_matches_quoted_regex_operand() {
        let rules = Engine
            .load("SecAuditEngine RelevantOnly\nSecAuditLogRelevantStatus \"^418$\"\n")
            .unwrap();
        let request = Request::new("GET").with_response_status(418);
        let mut transaction = rules.transaction(request);
        assert_eq!(
            transaction.process_logging().unwrap(),
            super::Outcome::Continue
        );
        assert_eq!(transaction.audit_decision(), Some(true));
    }

    #[test]
    fn transactions_share_ruleset_store_but_not_other_rulesets_or_tx_state() {
        let engine = Engine;
        let rules = engine.load("SecRuleEngine On\n").unwrap();
        let independent = engine.load("SecRuleEngine On\n").unwrap();
        let first = rules.transaction(Request::new("GET"));
        let second = rules.transaction(Request::new("POST"));
        first
            .collections()
            .store(Collection::Ip, "192.0.2.10", b"seen".as_slice())
            .unwrap();
        assert_eq!(
            second
                .collections()
                .get(Collection::Ip, "192.0.2.10")
                .unwrap(),
            Some(b"seen".to_vec())
        );
        assert_eq!(
            independent
                .collections()
                .get(Collection::Ip, "192.0.2.10")
                .unwrap(),
            None
        );
        let separate = CollectionStore::default();
        assert_eq!(separate.get(Collection::Ip, "192.0.2.10").unwrap(), None);
    }

    #[derive(Clone, Debug, Default)]
    struct RecordingObserver(std::sync::Arc<std::sync::Mutex<Vec<PhaseEvent>>>);
    impl Observer for RecordingObserver {
        fn on_phase(&self, event: PhaseEvent) {
            self.0.lock().unwrap().push(event);
        }
    }

    type MethodFact = (u64, u8, u64, Vec<u8>, Vec<u8>, Vec<u8>, bool, bool);
    #[derive(Clone, Debug, Default)]
    struct MethodFacts(std::sync::Arc<std::sync::Mutex<Vec<MethodFact>>>);
    impl Observer for MethodFacts {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_method_streq(&self, e: super::MethodStreqObservation<'_>) {
            self.0.lock().unwrap().push((
                e.transaction_id,
                e.phase,
                e.rule_id,
                e.input.to_vec(),
                e.candidate.to_vec(),
                e.operand.to_vec(),
                e.matched,
                e.effective_match,
            ));
        }
    }

    #[test]
    fn method_streq_observation_reports_real_scalar_facts_and_excludes_others() {
        let seen = MethodFacts::default();
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,pass,nolog\"\n",
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:992,phase:1,pass,nolog\"\n",
                "SecRule REQUEST_URI \"@streq /x\" \"id:993,phase:1,pass,nolog\"\n",
            ))
            .unwrap()
            .with_phase_observer(seen.clone());
        let mut tx = rules.transaction(Request::with_uri(b"POST", b"/x"));
        tx.process_request_headers().unwrap();
        let facts = seen.0.lock().unwrap();
        assert_eq!(facts.len(), 2);
        assert_eq!(
            (
                facts[0].2,
                facts[0].3.as_slice(),
                facts[0].4.as_slice(),
                facts[0].5.as_slice(),
                facts[0].6,
                facts[0].7
            ),
            (
                991,
                b"POST".as_slice(),
                b"POST".as_slice(),
                b"POST".as_slice(),
                true,
                true
            )
        );
        assert_eq!((facts[1].2, facts[1].6, facts[1].7), (992, false, false));
        assert!(
            facts
                .iter()
                .all(|e| e.0 == tx.observer_transaction_id() && e.1 == 1)
        );
    }

    #[test]
    fn method_fact_observation_preserves_the_phase_one_example_across_transactions() {
        let seen = MethodFacts::default();
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n",
            ))
            .unwrap()
            .with_phase_observer(seen.clone());
        let mut outcomes = Vec::new();
        let mut transaction_ids = Vec::new();
        for method in [b"GET".as_slice(), b"POST", b"GET"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/example"));
            transaction_ids.push(tx.observer_transaction_id());
            outcomes.push(tx.process_request_headers().unwrap());
        }
        assert_eq!(outcomes[0], Outcome::Continue);
        assert_eq!(
            outcomes[1],
            Outcome::Deny {
                status: 403,
                rule_id: 1001
            }
        );
        assert_eq!(outcomes[2], Outcome::Continue);
        assert_ne!(transaction_ids[0], transaction_ids[1]);
        assert_ne!(transaction_ids[1], transaction_ids[2]);
        let facts = seen.0.lock().unwrap();
        assert_eq!(facts.len(), 3);
        assert_eq!(
            facts.iter().map(|fact| fact.0).collect::<Vec<_>>(),
            transaction_ids
        );
        assert_eq!(
            facts.iter().map(|fact| fact.6).collect::<Vec<_>>(),
            [false, true, false]
        );
        assert!(facts.iter().all(|fact| fact.2 == 1001 && fact.1 == 1));
    }

    #[test]
    fn request_header_observer_reports_ordered_success_and_intervention() {
        let observer = RecordingObserver::default();
        let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,deny,status:403\"\n").unwrap().with_phase_observer(observer.clone());
        let mut tx = rules.transaction(Request::new("POST"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { status: 403, .. }
        ));
        assert_eq!(
            *observer.0.lock().unwrap(),
            vec![
                PhaseEvent {
                    phase: 1,
                    boundary: PhaseBoundary::Started,
                    result: None
                },
                PhaseEvent {
                    phase: 1,
                    boundary: PhaseBoundary::Finished,
                    result: Some(PhaseResult::Intervene)
                },
            ]
        );
    }

    #[test]
    fn repeated_and_pre_failed_header_invocations_are_observed_without_re_evaluation() {
        let observer = RecordingObserver::default();
        let rules = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:993,phase:1,deny,status:403\"\n")
            .unwrap()
            .with_phase_observer(observer.clone());
        let mut tx = rules.transaction(Request::new("POST"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { .. }
        ));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let events = observer.0.lock().unwrap();
        assert_eq!(events.len(), 4);
        assert_eq!(events[2].boundary, PhaseBoundary::Started);
        assert_eq!(events[3].result, Some(PhaseResult::Continue));
        drop(events);

        let error = Engine
            .load(
                "SecRuleEngine On\nSecAction \"id:994,phase:1,pass,setvar:TX.value=%{UNKNOWN}\"\n",
            )
            .expect_err("native rejects unknown assignment variables at load");
        assert_eq!(error.line(), 2);
    }

    #[test]
    fn response_body_and_logging_observe_early_returns_and_repeated_calls() {
        let observer = RecordingObserver::default();
        let rules = Engine
            .load("SecRuleEngine On\nSecResponseBodyAccess Off\n")
            .unwrap()
            .with_phase_observer(observer.clone());
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        let events = observer.0.lock().unwrap();
        assert_eq!(
            events
                .iter()
                .filter(|e| e.phase == 4)
                .copied()
                .collect::<Vec<_>>(),
            vec![
                PhaseEvent {
                    phase: 4,
                    boundary: PhaseBoundary::Started,
                    result: None
                },
                PhaseEvent {
                    phase: 4,
                    boundary: PhaseBoundary::Finished,
                    result: Some(PhaseResult::Continue)
                },
                PhaseEvent {
                    phase: 4,
                    boundary: PhaseBoundary::Started,
                    result: None
                },
                PhaseEvent {
                    phase: 4,
                    boundary: PhaseBoundary::Finished,
                    result: Some(PhaseResult::Continue)
                },
            ]
        );
        assert_eq!(events.iter().filter(|e| e.phase == 5).count(), 2);
    }

    #[test]
    fn request_body_observer_brackets_disabled_inspection_early_return() {
        let observer = RecordingObserver::default();
        let rules = Engine
            .load("SecRuleEngine On\nSecRequestBodyAccess Off\n")
            .unwrap()
            .with_phase_observer(observer.clone());
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            observer.0.lock().unwrap().as_slice(),
            &[
                PhaseEvent {
                    phase: 2,
                    boundary: PhaseBoundary::Started,
                    result: None
                },
                PhaseEvent {
                    phase: 2,
                    boundary: PhaseBoundary::Finished,
                    result: Some(PhaseResult::Continue)
                },
            ]
        );
    }

    #[test]
    fn request_body_observer_reports_rejection_and_processing_error() {
        let observer = RecordingObserver::default();
        let rules = Engine
            .load("SecRuleEngine On\nSecRequestBodyLimit 1\nSecRequestBodyLimitAction Reject\n")
            .unwrap()
            .with_phase_observer(observer.clone());
        let body = b"fruit";
        let mut rejected = rules.transaction(Request::new("POST").with_request_body(body));
        assert_eq!(
            rejected.process_request_body().unwrap(),
            Outcome::RequestBodyRejected { status: 403 }
        );
        assert_eq!(
            observer.0.lock().unwrap().as_slice(),
            &[
                PhaseEvent {
                    phase: 2,
                    boundary: PhaseBoundary::Started,
                    result: None
                },
                PhaseEvent {
                    phase: 2,
                    boundary: PhaseBoundary::Finished,
                    result: Some(PhaseResult::Intervene)
                },
            ]
        );

        observer.0.lock().unwrap().clear();
        let rules = Engine
            .load("SecRuleEngine On\n")
            .unwrap()
            .with_phase_observer(observer.clone());
        let headers = [Header {
            name: b"Content-Type",
            value: b"multipart/form-data; boundary=fruit",
        }];
        let mut malformed = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(b"not a multipart body"),
        );
        assert_eq!(malformed.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            observer.0.lock().unwrap().as_slice(),
            &[
                PhaseEvent {
                    phase: 2,
                    boundary: PhaseBoundary::Started,
                    result: None
                },
                PhaseEvent {
                    phase: 2,
                    boundary: PhaseBoundary::Finished,
                    result: Some(PhaseResult::Continue)
                },
            ]
        );
    }

    #[derive(Debug)]
    struct PanickingObserver;
    impl Observer for PanickingObserver {
        fn on_phase(&self, _: PhaseEvent) {
            panic!("observer panic");
        }
    }

    #[test]
    fn observer_panics_do_not_change_evaluation_or_result() {
        let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:992,phase:1,deny,status:403\"\n").unwrap().with_phase_observer(PanickingObserver);
        let mut matching = rules.transaction(Request::new("POST"));
        assert!(matches!(
            matching.process_request_headers().unwrap(),
            Outcome::Deny { status: 403, .. }
        ));
        let mut nonmatching = rules.transaction(Request::new("GET"));
        assert!(matches!(
            nonmatching.process_request_headers().unwrap(),
            Outcome::Continue
        ));
    }

    #[test]
    fn declaration_keyword_case_variants_preserve_payloads() {
        let rules = Engine
            .load("sEcRuLeEnGiNe On\nSeCwEbApPiD fruit-box\nSeCrEqUeStBoDyAcCeSs On\n")
            .unwrap();
        assert_eq!(rules.web_app_id(), "fruit-box");
        assert!(Engine.load("SeCrEqUeStBoDyAcCeSs Maybe\n").is_err());
        assert!(Engine.load("SecUnknown fruit-box\n").is_err());
        assert!(Engine.load("sEcDeFaUlTaCtIoN phase:1,pass\n").is_err());
    }

    #[test]
    fn unknown_assignment_variable_is_rejected_before_observer_execution() {
        let error = Engine
            .load(
                "SecRuleEngine On\nSecAction \"id:990,phase:1,pass,setvar:TX.value=%{UNKNOWN}\"\n",
            )
            .expect_err("unknown assignment variables fail while compiling");
        assert_eq!(error.line(), 2);
    }
}

#[cfg(test)]
mod body_declaration_case_tests {
    use super::{Engine, LoadErrorKind, request_body};

    #[test]
    fn mixed_case_body_declarations_and_options_load_with_effective_values() {
        let rules = Engine
            .load(
                "sEcWeBaPpId OrchardBlue\nSeCrEqUeStBoDyAcCeSs oFf\nSeCrEqUeStBoDyLiMiT 12345\nSeCrEqUeStBoDyNoFiLeSlImIt 6789\nSeCrEqUeStBoDyLiMiTaCtIoN pRoCeSsPaRtIaL\nSeCrEsPoNsEbOdYaCcEsS oN\nSeCrEsPoNsEbOdYlImItAcTiOn rEjEcT\nSeCrEsPoNsEbOdYlImIt 54321\n",
            )
            .unwrap();
        assert_eq!(rules.web_app_id(), "OrchardBlue");
        assert_eq!(
            rules.request_body_policy.access,
            request_body::BodyAccess::Off
        );
        assert_eq!(rules.request_body_policy.limit, 12345);
        assert_eq!(rules.request_body_policy.no_files_limit, 6789);
        assert_eq!(
            rules.request_body_policy.action,
            request_body::BodyLimitAction::ProcessPartial
        );
        assert!(rules.response_body_access);
        assert_eq!(rules.response_body_limit, 54321);
        assert_eq!(
            rules.response_body_limit_action,
            request_body::BodyLimitAction::Reject
        );
    }

    #[test]
    fn malformed_option_and_misspelled_keyword_keep_typed_load_errors() {
        let error = Engine.load("SecRequestBodyAccess maybe\n").unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Syntax);
        assert_eq!(error.line(), 1);

        let error = Engine
            .load("SecRequestBodyLimitAction perhaps\n")
            .unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Unsupported);
        assert_eq!(error.line(), 1);

        let error = Engine.load("SecRequestBodyLimti 10\n").unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Syntax);
        assert_eq!(error.line(), 1);
    }

    #[test]
    fn backend_compression_matches_v3_off_support_boundary() {
        assert!(Engine.load("SecDisableBackendCompression Off\n").is_ok());
        assert!(Engine.load("sEcDiSaBlEbAcKeNdCoMpReSsIoN oFf\n").is_ok());
        for value in ["On", "maybe", "Off extra"] {
            let error = Engine
                .load(&format!("SecDisableBackendCompression {value}\n"))
                .expect_err("v3.0.17 rejects enabled and malformed forms");
            assert_eq!(error.line(), 1);
        }
    }

    #[test]
    fn xml_external_entity_directive_loads_both_native_boolean_values() {
        for (value, expected) in [("On", true), ("Off", false)] {
            let rules = Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRequestBodyAccess On\nSecXMLExternalEntity {value}\n"
                ))
                .unwrap();
            assert_eq!(rules.xml_external_entity_enabled(), expected);
        }
        for (source, expected) in [
            ("  sEcXmLeXtErNaLeNtItY   oN  \n", true),
            ("\tSECXMLExternalEntity\tOff  \n", false),
        ] {
            let result = Engine.load(source);
            assert_eq!(result.unwrap().xml_external_entity_enabled(), expected);
        }
        let repeated = Engine
            .load("SecXMLExternalEntity On\nSecXMLExternalEntity Off\n")
            .unwrap();
        assert!(!repeated.xml_external_entity_enabled());
        let repeated = Engine
            .load("SecXMLExternalEntity Off\nSecXMLExternalEntity On\n")
            .unwrap();
        assert!(repeated.xml_external_entity_enabled());
        for malformed in ["maybe", "On extra", "", "1"] {
            assert!(
                Engine
                    .load(&format!("SecXMLExternalEntity {malformed}\n"))
                    .is_err()
            );
        }
    }
}

#[cfg(test)]
mod processor_error_message_state_tests {
    use super::{Engine, Header, Request};

    fn assert_state(body: &'static [u8], is_parse_error: bool) {
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\nSecRequestBodyAccess On\n",
                "SecAction \"id:991901,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n",
            ))
            .unwrap();
        let request = Request::with_uri(b"POST", b"/fruit")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"application/json",
            }])
            .with_request_body(body);
        let mut transaction = rules.transaction(request);
        assert_eq!(
            transaction.request_body_processor_error_message.as_deref(),
            Some("")
        );
        transaction.process_request_headers().unwrap();
        assert_eq!(
            transaction.request_body_processor_error_message.as_deref(),
            Some("")
        );
        transaction.process_request_body().unwrap();
        if is_parse_error {
            let expected = "JSON parsing error: parse error: premature EOF\n";
            assert_eq!(transaction.request_body_processor_error(), Some(true));
            assert_eq!(
                transaction.request_body_processor_error_message.as_deref(),
                Some(expected)
            );
            assert_eq!(
                transaction.request_body_error_message.as_deref(),
                Some(expected)
            );
        } else {
            assert_eq!(transaction.request_body_processor_error(), Some(false));
            assert_eq!(
                transaction.request_body_processor_error_message.as_deref(),
                Some("")
            );
            assert!(transaction.request_body_error_message.is_none());
        }
    }

    #[test]
    fn processor_message_scalar_is_empty_on_success_and_published_on_eof_error() {
        for body in [br#"{"fruit":"pear"}"#.as_slice(), b""] {
            assert_state(body, false);
        }

        assert_state(br#"{"fruit":"#, true);
    }
}

// Retained argument provenance is independent of later processor controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ParsedArgumentOrigin {
    Form,
    Json,
    Xml,
}

#[cfg(test)]
mod empty_literal_message_tests {
    use super::{Engine, LoadErrorKind};

    #[test]
    fn rejects_empty_literal_message_metadata_for_rule_and_action() {
        for source in [
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:993201,phase:1,pass,log,msg:''\"",
            "SecRuleEngine On\nSecAction \"id:993202,phase:1,pass,msg:''\"",
        ] {
            let error = Engine.load(source).unwrap_err();
            assert_eq!(error.kind(), LoadErrorKind::Syntax, "{source}: {error}");
        }
    }

    #[test]
    fn nonempty_and_interpolated_message_forms_remain_loadable() {
        for (id, message) in [
            (992803, "msg:pear"),
            (992804, "msg:'pear'"),
            (992805, "msg:'%{REQUEST_METHOD}'"),
            (992806, "msg:'prefix-%{REQUEST_METHOD}'"),
        ] {
            let source =
                format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,{message}\"");
            assert!(Engine.load(&source).is_ok(), "{source}");
        }
    }
}

#[cfg(test)]
mod secaction_numeric_framing_tests {
    use super::{Engine, Request};

    #[test]
    fn bare_numeric_operand_owns_action_looking_suffix_in_secaction() {
        let rules = Engine
            .load("SecRuleEngine On\nSecAction \"id:265101,phase:1,pass,msg:'apple',accuracy:'7',maturity:3,nolog\"\n")
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("apple"));
        assert_eq!(tx.messages()[0].accuracy, Some(7));
        assert_eq!(tx.messages()[0].maturity, Some(3));
    }

    #[test]
    fn invalid_bare_numeric_operand_reports_secaction_load_error() {
        // An unrelated unsupported action before the numeric operand remains
        // an error. This is a general rejection control, not a discriminator
        // for the numeric framing change.
        let error = Engine
            .load("SecRuleEngine On\nSecAction \"id:265102,phase:1,pass,not-an-action,accuracy:7,nolog\"\n")
            .unwrap_err();
        assert_eq!(error.kind(), super::LoadErrorKind::Unsupported);
        assert_eq!(error.line(), 2);
        assert!(error.to_string().contains("not-an-action"));
        assert!(error.action_list_cause().is_none());
    }

    #[test]
    fn numeric_framing_reports_operand_error_not_swallowed_suffix_syntax() {
        for (field, value) in [("accuracy", "2147483648"), ("maturity", "-2147483649")] {
            let action = format!("SecAction \"id:265105,phase:1,pass,{field}:{value},id:\"");
            // Prove initial statement recognition succeeds and the modified
            // branch has a boundary. The incomplete id belongs to the native
            // numeric operand, not to the lowered action list.
            let parsed = super::statement::parse_action(&action).unwrap();
            let actions = parsed.actions.trim_matches('"');
            let end = super::action_list::terminal_numeric_end(actions).unwrap();
            assert!(!actions[end..].contains('\''));
            assert!(super::action_list::parse(actions).is_err());
            assert!(super::action_list::parse(&actions[..end]).is_ok());

            let error = Engine
                .load(&format!("SecRuleEngine On\n{action}\n"))
                .unwrap_err();
            assert_eq!(error.kind(), super::LoadErrorKind::Syntax);
            assert_eq!(error.line(), 2);
            assert!(error.action_list_cause().is_none());
            assert!(error.rule_id_cause().is_none());
            assert_eq!(error.to_string(), format!("line 2: invalid {field}"));
        }
    }

    #[test]
    fn numeric_framing_consumes_invalid_id_suffix_but_retains_numeric_boundary() {
        for (field, value) in [("accuracy", "2147483647"), ("maturity", "-2147483648")] {
            let source = format!(
                "SecRuleEngine On\nSecAction \"id:265106,phase:1,pass,msg:'pear',{field}:{value},id:pear\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.messages().len(), 1);
            let message = &tx.messages()[0];
            assert_eq!(message.rule_id, 265106);
            assert_eq!(message.message.as_deref(), Some("pear"));
            if field == "accuracy" {
                assert_eq!(message.accuracy, Some(i32::MAX));
            } else {
                assert_eq!(message.maturity, Some(i32::MIN));
            }
        }
    }
}

// Shared by phase boundaries and evaluator-owned live rule diagnostics.
fn write_debug_event_at(
    ruleset: &RuleSet,
    transaction_id: u64,
    level: u8,
    event: &str,
) -> Result<(), TransactionError> {
    let threshold = match ruleset.debug_observation_level {
        DebugObservationLevel::Off => 0,
        DebugObservationLevel::Execution => 4,
        DebugObservationLevel::Audit => 5,
        DebugObservationLevel::RuleProcessing => 9,
    };
    if level <= threshold
        && let Some(observer) = &ruleset.phase_observer
    {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            observer.on_debug(DebugObservation {
                transaction_id,
                level,
                event,
            })
        }));
    }
    let Some(sink) = &ruleset.debug_log else {
        return Ok(());
    };
    if i32::from(level) > ruleset.debug_log_level {
        return Ok(());
    }
    let mut file = sink.lock().map_err(|_| {
        TransactionError::DebugLog(std::io::Error::other("diagnostic sink lock poisoned"))
    })?;
    writeln!(file, "transaction:{} {event}", transaction_id).map_err(TransactionError::DebugLog)
}

/// Transaction-local control; selector removal and resolved-member removal have
/// different comparison rules in v3.0.17.
#[derive(Debug, Clone)]
enum RuntimeTargetRemoval {
    Id(u32, String),
    Tag(String, String),
}
