//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{LoadError, Rule};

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
                let (regex, negated, method) =
                    if let Some(pattern) = operator.strip_prefix("@rx ") {
                        (
                            Some(crate::regex::Regex::new(pattern).map_err(|e| {
                                LoadError::new(line, format!("invalid regex: {e}"))
                            })?),
                            false,
                            String::new(),
                        )
                    } else if let Some(pattern) = operator.strip_prefix("!@rx ") {
                        (
                            Some(crate::regex::Regex::new(pattern).map_err(|e| {
                                LoadError::new(line, format!("invalid regex: {e}"))
                            })?),
                            true,
                            String::new(),
                        )
                    } else if let Some(method) = operator.strip_prefix("@streq ") {
                        (None, false, method.to_owned())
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
                    method,
                    regex,
                    negated,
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
