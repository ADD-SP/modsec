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
    DefaultAction {
        body: String,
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
    let mut phase1_default: Option<crate::defaults::DefaultAction> = None;
    for statement in statements {
        match statement {
            Statement::DefaultAction { body, line } => {
                let default = crate::defaults::lower(&body)
                    .map_err(|e| LoadError::new(line, e.to_string()))?;
                if default.phase != crate::defaults::Phase::RequestHeaders
                    || !default.transformations.is_empty()
                {
                    return Err(LoadError::new(
                        line,
                        "only phase-1 defaults without transformations are supported",
                    ));
                }
                phase1_default = Some(default);
            }
            Statement::Action { actions, line } => {
                let mut id = None;
                let mut phase = None;
                let mut compiled = Vec::new();
                let parsed = crate::action_list::parse(&actions)
                    .map_err(|_| LoadError::new(line, "invalid action list"))?;
                for entry in parsed {
                    let action = entry.name;
                    let argument = entry.argument.map(|v| v.trim_matches(['\'', '"']));
                    if action == "id" {
                        let v = argument.unwrap_or("");
                        id = Some(
                            v.parse::<u32>()
                                .map_err(|_| LoadError::new(line, "invalid id"))?,
                        );
                    } else if action == "phase" {
                        let v = argument.unwrap_or("");
                        phase = Some(
                            v.parse::<u8>()
                                .map_err(|_| LoadError::new(line, "invalid phase"))?,
                        );
                    } else if action == "pass" || action == "nolog" {
                    } else if action == "t" && argument == Some("none") {
                        // No prior transformations are compiled, so t:none is identity.
                    } else if action == "tag" || action == "ver" {
                    } else if action == "setvar" {
                        let normalized = format!("setvar:{}", argument.unwrap_or(""));
                        compiled.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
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
                    log: false,
                    message: None,
                    logdata: None,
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
                let inherited = phase1_default
                    .as_ref()
                    .map(|d| {
                        crate::defaults::inherit(d, actions.trim_matches('"'))
                            .map_err(|e| LoadError::new(line, e.to_string()))
                    })
                    .transpose()?;
                let tx_count = variable
                    .strip_prefix("&TX:")
                    .or_else(|| variable.strip_prefix("&tx:"));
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
                let parsed = crate::action_list::parse(&actions)
                    .map_err(|_| LoadError::new(line, "invalid action list"))?;
                let (mut id, mut status, mut phase, mut deny, mut pass) =
                    (None, None, None, false, false);
                let (mut log, mut message, mut logdata) = (true, None, None);
                let mut explicit_log = false;
                let mut compiled_actions = Vec::new();
                for entry in parsed {
                    let action = entry.name;
                    let value = entry.argument.map(|v| v.trim_matches(['\'', '"']));
                    if action == "id" {
                        let v = value.unwrap_or("");
                        id = Some(
                            v.parse::<u32>()
                                .map_err(|_| LoadError::new(line, "invalid id"))?,
                        );
                    } else if action == "status" {
                        let v = value.unwrap_or("");
                        status = Some(
                            v.parse::<u16>()
                                .map_err(|_| LoadError::new(line, "invalid status"))?,
                        );
                    } else if action == "phase" {
                        let v = value.unwrap_or("");
                        phase = Some(
                            v.parse::<u8>()
                                .map_err(|_| LoadError::new(line, "invalid phase"))?,
                        );
                    } else if action == "deny" {
                        deny = true;
                    } else if action == "pass" {
                        pass = true;
                    } else if action == "log" {
                        log = true;
                        explicit_log = true;
                    } else if action == "nolog" {
                        log = false;
                        explicit_log = true;
                    } else if action == "msg" {
                        message = value.map(str::to_owned);
                    } else if action == "logdata" {
                        logdata = value.map(str::to_owned);
                    } else if matches!(action, "tag" | "ver")
                        || (action == "t" && value == Some("none"))
                    {
                    } else if action == "setvar" {
                        let normalized =
                            format!("setvar:{}", value.unwrap_or("").trim_matches(['\'', '"']));
                        compiled_actions.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
                        });
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase
                    .or_else(|| phase1_default.as_ref().map(|d| d.phase as u8))
                    .ok_or_else(|| LoadError::new(line, "missing phase"))?;
                let effective_deny = inherited.as_ref().map_or(deny, |d| {
                    d.disruptive == crate::defaults::DisruptiveAction::Deny
                });
                let effective_pass = inherited.as_ref().map_or(pass, |d| {
                    d.disruptive == crate::defaults::DisruptiveAction::Pass
                });
                if phase != 1 || (!effective_deny && !effective_pass && compiled_actions.is_empty())
                {
                    return Err(LoadError::new(
                        line,
                        "rule requires phase:1 and pass or deny",
                    ));
                }
                if id == 0 {
                    return Err(LoadError::new(line, "id must be nonzero"));
                }
                if !ids.insert(id) {
                    return Err(LoadError::new(line, "duplicate rule id"));
                }
                let status = inherited
                    .as_ref()
                    .map_or(status.unwrap_or(403), |d| d.status);
                if let Some(default) = inherited.as_ref()
                    && !explicit_log
                {
                    log = default.log;
                }
                if !(100..=599).contains(&status) {
                    return Err(LoadError::new(line, "status must be between 100 and 599"));
                }
                let condition = if let Some(name) = tx_count {
                    if !matches!(operator, MethodOperator::Numeric(_)) {
                        return Err(LoadError::new(line, "TX count requires numeric operator"));
                    }
                    crate::state::TxReference::parse(&format!("TX:{name}"))
                        .map_err(|_| LoadError::new(line, "invalid TX count variable"))?;
                    let MethodOperator::Numeric(numeric) = operator else {
                        return Err(LoadError::new(line, "TX count requires numeric operator"));
                    };
                    RuleCondition::TxCount {
                        name: name.to_owned(),
                        operator: numeric,
                        parameter: parameter.to_owned(),
                    }
                } else {
                    if variable != "REQUEST_METHOD" {
                        return Err(LoadError::new(line, "unsupported variable"));
                    }
                    RuleCondition::MethodOperator {
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                };
                if effective_deny {
                    compiled_actions.push(RuleAction::Deny { status });
                } else if inherited.is_none() && pass && compiled_actions.is_empty() {
                    compiled_actions.push(RuleAction::Pass);
                }
                rules.push(Rule {
                    condition,
                    actions: if inherited.is_none() && compiled_actions.is_empty() && pass {
                        vec![RuleAction::Pass, RuleAction::Deny { status }]
                    } else {
                        compiled_actions
                    },
                    id,
                    phase,
                    log: inherited.as_ref().map_or(log, |d| d.log),
                    message,
                    logdata,
                });
            }
        }
    }
    if !enabled {
        return Err(LoadError::new(1, "missing `SecRuleEngine On`"));
    }
    Ok((enabled, rules))
}
