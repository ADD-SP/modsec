//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{LoadError, Rule, RuleEngineMode};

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
) -> Result<(RuleEngineMode, Vec<Rule>), LoadError> {
    let mut mode = None;
    let mut rules = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for statement in statements {
        match statement {
            Statement::Engine { value, line } => {
                mode = Some(match value.to_ascii_lowercase().as_str() {
                    "on" => RuleEngineMode::On,
                    "off" => RuleEngineMode::Off,
                    "detectiononly" => RuleEngineMode::DetectionOnly,
                    _ => return Err(LoadError::new(line, "invalid SecRuleEngine mode")),
                });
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
                let method = operator
                    .strip_prefix("@streq ")
                    .ok_or_else(|| LoadError::new(line, "unsupported operator"))?;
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
                    method: method.to_owned(),
                    id,
                    status,
                    phase,
                });
            }
        }
    }
    let mode = mode.ok_or_else(|| LoadError::new(1, "missing `SecRuleEngine`"))?;
    Ok((mode, rules))
}
