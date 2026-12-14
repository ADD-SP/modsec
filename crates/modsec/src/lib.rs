//! Native Rust ModSecurity-compatible rule engine.

use std::{fmt, marker::PhantomData};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    /// Configured uppercase request method.
    pub method: String,
    /// Configured rule identifier.
    pub id: u64,
    /// Configured intervention status.
    pub status: u32,
}

/// Immutable collection of rules loaded from SecLang text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleSet {
    rules: Vec<Rule>,
}

struct ParsedRule {
    method: String,
    id: String,
    id_start: usize,
    status: String,
    status_start: usize,
}

/// Category of a ruleset loading failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LoadErrorKind {
    /// The input is malformed or uses unsupported SecLang syntax.
    Syntax,
    /// A numeric rule field is outside its supported range.
    NumericRange,
}

/// Failure to parse or validate a supported ruleset.
#[derive(Debug)]
pub struct LoadError {
    /// Structured error category.
    pub kind: LoadErrorKind,
    /// One-based source line, when available.
    pub line: Option<usize>,
    /// One-based source column, when available.
    pub column: Option<usize>,
    message: String,
    cause: Option<std::num::ParseIntError>,
}
impl LoadError {
    /// Return the structured failure category.
    pub fn kind(&self) -> LoadErrorKind {
        self.kind
    }
    /// Return the one-based source location, if applicable.
    pub fn location(&self) -> Option<(usize, usize)> {
        Some((self.line?, self.column?))
    }
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause
            .as_ref()
            .map(|error| error as &(dyn std::error::Error + 'static))
    }
}

/// Synchronous default engine facade.
#[derive(Clone, Copy, Debug, Default)]
pub struct Engine;
impl Engine {
    /// Construct the default synchronous engine.
    pub fn new() -> Self {
        Self
    }
    /// Load and compile supported ruleset text.
    pub fn load_rules(&self, source: &str) -> Result<RuleSet, LoadError> {
        RuleSet::parse(source)
    }
    /// Begin an independent transaction borrowing its request method and path.
    pub fn transaction<'a>(
        &self,
        rules: &'a RuleSet,
        method: &'a [u8],
        path: &'a [u8],
    ) -> Transaction<'a> {
        Transaction {
            rules,
            method,
            path,
            observation: None,
            marker: PhantomData,
        }
    }
}

/// Result observed when request headers have been processed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    /// Rule that caused the intervention.
    pub rule_id: u64,
    /// Returned intervention status.
    pub status: u32,
}
/// A transaction owns its state and borrows request data.
pub struct Transaction<'a> {
    rules: &'a RuleSet,
    method: &'a [u8],
    path: &'a [u8],
    observation: Option<Observation>,
    marker: PhantomData<&'a [u8]>,
}
impl Transaction<'_> {
    /// Evaluate method rules and return the first deny observation, if any.
    pub fn process_request_headers(&mut self) -> Option<Observation> {
        if self.observation.is_none() {
            self.observation = self
                .rules
                .rules
                .iter()
                .find(|r| r.method.as_bytes() == self.method)
                .map(|r| Observation {
                    rule_id: r.id,
                    status: r.status,
                });
        }
        self.observation
    }
    /// The borrowed request path.
    pub fn path(&self) -> &[u8] {
        self.path
    }
}

lalrpop_util::lalrpop_mod!(grammar);
impl RuleSet {
    /// Parse the supported SecLang subset. Unsupported syntax is rejected.
    pub fn parse(source: &str) -> Result<Self, LoadError> {
        let parsed = grammar::RulesetParser::new().parse(source).map_err(|e| {
            let offset = match &e {
                lalrpop_util::ParseError::InvalidToken { location }
                | lalrpop_util::ParseError::UnrecognizedEof { location, .. }
                | lalrpop_util::ParseError::UnrecognizedToken {
                    token: (location, _, _),
                    ..
                }
                | lalrpop_util::ParseError::ExtraToken {
                    token: (location, _, _),
                } => *location,
                lalrpop_util::ParseError::User { .. } => 0,
            };
            let prefix = &source[..offset.min(source.len())];
            let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
            let column = prefix
                .rsplit('\n')
                .next()
                .map_or(1, |s| s.chars().count() + 1);
            LoadError {
                kind: LoadErrorKind::Syntax,
                line: Some(line),
                column: Some(column),
                message: format!("invalid or unsupported ruleset: {e}"),
                cause: None,
            }
        })?;
        let rules = parsed
            .into_iter()
            .map(|parsed| {
                let id = parsed.id.parse::<u64>().map_err(|_| LoadError {
                    kind: LoadErrorKind::NumericRange,
                    line: Some(
                        source[..parsed.id_start]
                            .bytes()
                            .filter(|b| *b == b'\n')
                            .count()
                            + 1,
                    ),
                    column: Some(
                        source[..parsed.id_start]
                            .rsplit('\n')
                            .next()
                            .map_or(1, |s| s.chars().count() + 1),
                    ),
                    message: "rule id exceeds u64".into(),
                    cause: parsed.id.parse::<u64>().err(),
                })?;
                let status = parsed.status.parse::<u32>().map_err(|_| LoadError {
                    kind: LoadErrorKind::NumericRange,
                    line: Some(
                        source[..parsed.status_start]
                            .bytes()
                            .filter(|b| *b == b'\n')
                            .count()
                            + 1,
                    ),
                    column: Some(
                        source[..parsed.status_start]
                            .rsplit('\n')
                            .next()
                            .map_or(1, |s| s.chars().count() + 1),
                    ),
                    message: "status exceeds u32".into(),
                    cause: parsed.status.parse::<u32>().err(),
                })?;
                Ok(Rule {
                    method: parsed.method,
                    id,
                    status,
                })
            })
            .collect::<Result<Vec<_>, LoadError>>()?;
        Ok(Self { rules })
    }
    /// Return the configured rules.
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"";
    #[test]
    fn loads_sample() {
        let rules = RuleSet::parse(SAMPLE).unwrap();
        assert_eq!(rules.rules()[0].method, "POST");
        assert_eq!(rules.rules()[0].id, 1001);
    }
    #[test]
    fn rejects_unsupported() {
        assert!(RuleSet::parse("SecRuleEngine On\nSecRule REQUEST_URI \"@streq POST\" \"id:1,phase:1,deny,status:403\"").is_err());
    }
    #[test]
    fn runtime_is_configurable_and_transactions_independent() {
        let engine = Engine::new();
        let rules = engine.load_rules(SAMPLE).unwrap();
        let mut first = engine.transaction(&rules, b"GET", b"/example");
        assert_eq!(first.process_request_headers(), None);
        let mut second = engine.transaction(&rules, b"POST", b"/example");
        assert_eq!(
            second.process_request_headers(),
            Some(Observation {
                rule_id: 1001,
                status: 403
            })
        );
        let mut third = engine.transaction(&rules, b"GET", b"/example");
        assert_eq!(third.process_request_headers(), None);
        let other=engine.load_rules("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PUT\" \"id:9,phase:1,deny,status:451\"").unwrap();
        let mut tx = engine.transaction(&other, b"PUT", b"/");
        assert_eq!(
            tx.process_request_headers(),
            Some(Observation {
                rule_id: 9,
                status: 451
            })
        );
    }
    #[test]
    fn accepts_engine_directive_without_rules() {
        assert!(
            RuleSet::parse("SecRuleEngine On")
                .unwrap()
                .rules()
                .is_empty()
        );
    }

    #[test]
    fn accepts_reference_numeric_boundaries() {
        let engine = Engine::new();
        let rules = engine.load_rules("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:4294967296,phase:1,deny,status:65536\"").unwrap();
        assert_eq!(rules.rules()[0].id, 4_294_967_296);
        assert_eq!(rules.rules()[0].status, 65_536);
        let mut tx = engine.transaction(&rules, b"POST", b"/");
        assert_eq!(
            tx.process_request_headers(),
            Some(Observation {
                rule_id: 4_294_967_296,
                status: 65_536
            })
        );
    }

    #[test]
    fn rejects_values_beyond_host_width() {
        assert!(RuleSet::parse("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:18446744073709551616,phase:1,deny,status:403\"").is_err());
        assert!(RuleSet::parse("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny,status:4294967296\"").is_err());
    }
}
