//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{
    LoadError, MethodOperator, NumericOperator, Rule, RuleAction, RuleCondition, StringOperator,
};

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
    Action {
        actions: String,
        line: usize,
    },
    Marker {
        name: String,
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
            Statement::Marker { name, line } => {
                if name.is_empty() || name.chars().any(char::is_whitespace) {
                    return Err(LoadError::new(line, "invalid SecMarker name"));
                }
                rules.push(Rule {
                    condition: RuleCondition::Marker { name },
                    actions: Vec::new(),
                    id: 0,
                    phase: 1,
                });
            }
            Statement::Action { actions, line } => {
                let mut id = None;
                let mut phase = None;
                let mut compiled = Vec::new();
                for action in actions.split(',').map(str::trim) {
                    if let Some(v) = action.strip_prefix("id:") {
                        id = Some(
                            v.parse::<u32>()
                                .map_err(|_| LoadError::new(line, "invalid id"))?,
                        );
                    } else if let Some(v) = action.strip_prefix("phase:") {
                        phase = Some(
                            v.parse::<u8>()
                                .map_err(|_| LoadError::new(line, "invalid phase"))?,
                        );
                    } else if action == "pass"
                        || action == "nolog"
                        || action.starts_with("t:")
                        || action.starts_with("tag:")
                        || action.starts_with("ver:")
                    {
                    } else if action.starts_with("setvar:") {
                        compiled.push(RuleAction::SetVar {
                            expression: action.as_bytes().to_vec(),
                        });
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase.ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if id == 0 || phase != 1 || !ids.insert(id) {
                    return Err(LoadError::new(line, "invalid SecAction id or phase"));
                }
                rules.push(Rule {
                    condition: RuleCondition::Always,
                    actions: compiled,
                    id,
                    phase,
                });
            }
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
                let (operator, negated) = operator
                    .strip_prefix('!')
                    .map_or((operator.as_str(), false), |s| (s, true));
                let (name, parameter) = operator.split_once(' ').unwrap_or((operator, ""));
                let operator = match name {
                    "@streq" => MethodOperator::String(StringOperator::Streq),
                    "@contains" => MethodOperator::String(StringOperator::Contains),
                    "@beginsWith" => MethodOperator::String(StringOperator::BeginsWith),
                    "@endsWith" => MethodOperator::String(StringOperator::EndsWith),
                    "@within" => MethodOperator::String(StringOperator::Within),
                    "@eq" => MethodOperator::Numeric(NumericOperator::Eq),
                    "@gt" => MethodOperator::Numeric(NumericOperator::Gt),
                    "@ge" => MethodOperator::Numeric(NumericOperator::Ge),
                    "@lt" => MethodOperator::Numeric(NumericOperator::Lt),
                    "@le" => MethodOperator::Numeric(NumericOperator::Le),
                    _ => return Err(LoadError::new(line, "unsupported operator")),
                };
                let (mut id, mut status, mut phase, mut deny, mut pass, mut skip, mut skip_after) =
                    (None, None, None, false, false, None, None);
                let entries = crate::action_list::parse(&actions)
                    .map_err(|_| LoadError::new(line, "invalid action list"))?;
                for entry in entries {
                    let action = match entry.argument {
                        Some(arg) => format!("{}:{arg}", entry.name),
                        None => entry.name.to_owned(),
                    };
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
                    } else if action == "pass" {
                        pass = true;
                    } else if let Some(v) = action.strip_prefix("skip:") {
                        let count = v
                            .parse::<usize>()
                            .map_err(|_| LoadError::new(line, "invalid skip argument"))?;
                        if count == 0 {
                            return Err(LoadError::new(line, "invalid skip argument"));
                        }
                        skip = Some(count);
                    } else if let Some(v) = action.strip_prefix("skipAfter:") {
                        if v.is_empty() {
                            return Err(LoadError::new(line, "invalid skipAfter marker"));
                        }
                        skip_after = Some(v.to_owned());
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase.ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if phase != 1 || (!deny && !pass && skip.is_none() && skip_after.is_none()) {
                    return Err(LoadError::new(
                        line,
                        "rule requires phase:1 and an execution action",
                    ));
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
                let mut executable = Vec::new();
                if pass {
                    executable.push(RuleAction::Pass);
                }
                if let Some(count) = skip {
                    executable.push(RuleAction::Skip { count });
                }
                if let Some(marker) = skip_after {
                    executable.push(RuleAction::SkipAfter { marker });
                }
                if deny {
                    executable.push(RuleAction::Deny { status });
                }
                rules.push(Rule {
                    condition: RuleCondition::MethodOperator {
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    },
                    actions: executable,
                    id,
                    phase,
                });
            }
        }
    }
    if !enabled {
        return Err(LoadError::new(1, "missing `SecRuleEngine On`"));
    }
    let markers: std::collections::HashSet<_> = rules
        .iter()
        .filter_map(|rule| match &rule.condition {
            RuleCondition::Marker { name } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    if markers.len()
        != rules
            .iter()
            .filter(|rule| matches!(rule.condition, RuleCondition::Marker { .. }))
            .count()
    {
        return Err(LoadError::new(1, "duplicate SecMarker name"));
    }
    for rule in &rules {
        for action in &rule.actions {
            if let RuleAction::SkipAfter { marker } = action
                && !markers.contains(marker.as_str())
            {
                return Err(LoadError::new(1, format!("unknown SecMarker `{marker}`")));
            }
        }
    }
    Ok((enabled, rules))
}
