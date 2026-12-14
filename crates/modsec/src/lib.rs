//! A synchronous, safe-Rust ModSecurity rule engine prototype.
//!
//! The first slice supports `SecRuleEngine On` and one-line `SecRule`
//! directives using `REQUEST_METHOD`, `@streq` or `@rx`, `id`, `phase:1`, `deny`, and
//! `status`. Unsupported syntax is rejected rather than ignored.

use std::{error::Error, fmt};

pub mod regex;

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

/// Runtime evaluation error returned to the transaction host.
#[derive(Debug)]
pub struct RuntimeError {
    rule_id: u32,
    source: pcre2::Error,
}
impl RuntimeError {
    /// ID of the rule whose operator failed.
    pub fn rule_id(&self) -> u32 {
        self.rule_id
    }
}
impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "regex evaluation failed in rule {}: {}",
            self.rule_id, self.source
        )
    }
}
impl Error for RuntimeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

/// A request's method, borrowed for its transaction's lifetime.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    method: &'a str,
}
impl<'a> Request<'a> {
    /// Construct a request from its method.
    pub fn new(method: &'a str) -> Self {
        Self { method }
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
    matcher: Matcher,
    id: u32,
    status: u16,
}
#[derive(Debug, Clone)]
enum Matcher {
    Equal(String),
    Regex(regex::Regex),
}
impl Matcher {
    fn matches(&self, subject: &[u8]) -> Result<bool, pcre2::Error> {
        match self {
            Self::Equal(value) => Ok(subject == value.as_bytes()),
            Self::Regex(regex) => regex.is_match_raw(subject),
        }
    }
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
    let matcher = if let Some(method) = operator.strip_prefix("@streq ") {
        Matcher::Equal(method.to_owned())
    } else if let Some(pattern) = operator.strip_prefix("@rx ") {
        let regex = regex::Regex::new(pattern)
            .map_err(|error| LoadError::new(line, format!("invalid regex: {error}")))?;
        Matcher::Regex(regex)
    } else {
        return Err(LoadError::new(line, "unsupported operator"));
    };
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
        matcher,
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
    pub fn process_request_headers(&mut self) -> Result<Outcome, RuntimeError> {
        if self.processed {
            return Ok(Outcome::Continue);
        }
        self.processed = true;
        if !self.ruleset.enabled {
            return Ok(Outcome::Continue);
        }
        for rule in &self.ruleset.rules {
            let matched = rule
                .matcher
                .matches(self.request.method.as_bytes())
                .map_err(|source| RuntimeError {
                    rule_id: rule.id,
                    source,
                })?;
            if matched {
                return Ok(Outcome::Deny {
                    status: rule.status,
                    rule_id: rule.id,
                });
            }
        }
        Ok(Outcome::Continue)
    }
}
