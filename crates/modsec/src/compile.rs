//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{LoadError, Rule};
use crate::{
    operators::StringOperator,
    validation::{ByteRange, invalid_url_encoding, invalid_utf8_encoding},
};

#[derive(Debug, Clone)]
pub(super) enum Condition {
    Streq(String),
    ValidateByteRange(ByteRange),
    ValidateUrlEncoding,
    ValidateUtf8Encoding,
}
impl Condition {
    pub(super) fn evaluate(&self, bytes: &[u8]) -> bool {
        match self {
            Self::Streq(value) => StringOperator::Streq.evaluate(bytes, value.as_bytes()),
            Self::ValidateByteRange(range) => range.matches(bytes),
            Self::ValidateUrlEncoding => invalid_url_encoding(bytes),
            Self::ValidateUtf8Encoding => invalid_utf8_encoding(bytes),
        }
    }
}

/// Syntax values emitted by the generated PEG frontend.
pub(super) enum Statement {
    Engine {
        value: String,
        line: usize,
    },
    Rule {
        variable: String,
        operator: String,
        actions: String,
        line: usize,
    },
}

/// Validate parsed statements and compile their supported semantics.
pub(super) fn compile(
    statements: impl IntoIterator<Item = Statement>,
) -> Result<(bool, Vec<Rule>), LoadError> {
    let mut enabled = false;
    let mut rules = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for statement in statements {
        match statement {
            Statement::Engine { value, line: _ } if value == "On" => enabled = true,
            Statement::Engine { line, .. } => {
                return Err(LoadError::new(line, "only `SecRuleEngine On` is supported"));
            }
            Statement::Rule {
                variable,
                operator,
                actions,
                line,
            } => {
                if variable != "REQUEST_METHOD" {
                    return Err(LoadError::new(line, "unsupported variable"));
                }
                let condition = if let Some(method) = operator.strip_prefix("@streq ") {
                    Condition::Streq(method.to_owned())
                } else if let Some(parameter) = operator.strip_prefix("@validateByteRange ") {
                    Condition::ValidateByteRange(
                        ByteRange::parse(parameter.as_bytes())
                            .map_err(|e| LoadError::with_byte_range(line, e))?,
                    )
                } else if operator == "@validateUrlEncoding" {
                    Condition::ValidateUrlEncoding
                } else if operator == "@validateUtf8Encoding" {
                    Condition::ValidateUtf8Encoding
                } else {
                    return Err(LoadError::new(line, "unsupported operator"));
                };
                let (mut id, mut status, mut phase, mut deny) = (None, None, None, false);
                for action in actions.split(',').map(str::trim) {
                    if let Some(v) = action.strip_prefix("id:") {
                        id = Some(
                            v.parse::<u32>()
                                .map_err(|_| LoadError::new(line, "invalid id"))?,
                        );
                    } else if let Some(v) = action.strip_prefix("status:") {
                        status = Some(
                            v.parse::<u16>()
                                .map_err(|_| LoadError::new(line, "invalid status"))?,
                        );
                    } else if let Some(v) = action.strip_prefix("phase:") {
                        phase = Some(
                            v.parse::<u8>()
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
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase.ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if phase != 1 || !deny {
                    return Err(LoadError::new(line, "rule requires phase:1 and deny"));
                }
                if id == 0 {
                    return Err(LoadError::new(line, "id must be nonzero"));
                }
                if !ids.insert(id) {
                    return Err(LoadError::new(line, "duplicate rule id"));
                }
                let status = status.unwrap_or(403);
                if !(100..=599).contains(&status) {
                    return Err(LoadError::new(line, "status must be between 100 and 599"));
                }
                rules.push(Rule {
                    condition,
                    id,
                    status,
                    phase,
                });
            }
        }
    }
    if !enabled {
        return Err(LoadError::new(1, "missing `SecRuleEngine On`"));
    }
    Ok((enabled, rules))
}
