//! A synchronous, safe-Rust ModSecurity rule engine prototype.
//!
//! The first slice supports `SecRuleEngine On` and one-line `SecRule`
//! directives using `REQUEST_METHOD`, `@streq`, `id`, `phase:1`, `deny`, and
//! `status`. Unsupported syntax is rejected rather than ignored.

use operators::{NumericOperator, StringOperator};
use std::{error::Error, fmt};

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
    Deny { status: u16 },
    /// Apply a compiled TX setvar expression after a rule matches.
    #[allow(dead_code)] // Constructed by the generated-PEG lowering change.
    SetVar { expression: Vec<u8> },
    /// Skip the next number of rules after this matching rule.
    Skip { count: usize },
    /// Skip matching phase-one rules until a named SecMarker.
    SkipAfter { marker: String },
}

/// One immutable executable rule, retaining metadata and ordered semantics.
#[derive(Debug, Clone)]
struct Rule {
    condition: RuleCondition,
    actions: Vec<RuleAction>,
    id: u32,
    phase: u8,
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
    /// assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    /// # Ok::<(), modsec::LoadError>(())
    /// ```
    pub fn transaction<'r>(&self, request: Request<'r>) -> Transaction<'_, 'r> {
        Transaction {
            ruleset: self,
            request,
            processed: false,
            state: state::TransactionState::default(),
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
                if directive.name == "SecRuleEngine" {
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
                if directive.name == "SecMarker" {
                    let raw = directive.body.trim();
                    statements.push(compile::Statement::Marker {
                        name: raw.trim_matches('"').to_owned(),
                        line,
                    });
                    continue;
                }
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

        let (enabled, rules) = compile::compile(statements)?;
        Ok(RuleSet { enabled, rules })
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
    /// Mutable TX variables owned by this transaction, never shared by rulesets.
    state: state::TransactionState,
}
impl Transaction<'_, '_> {
    /// Return the URI bytes borrowed from the request.
    pub fn request_uri(&self) -> &[u8] {
        self.request.uri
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
        if self.processed {
            return Ok(Outcome::Continue);
        }
        self.processed = true;
        if !self.ruleset.enabled {
            return Ok(Outcome::Continue);
        }
        evaluate::request_headers(
            self.ruleset.enabled,
            &self.ruleset.rules,
            self.request.method,
            &mut self.state,
        )
    }
}
