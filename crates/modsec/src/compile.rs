//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{
    LoadError, MethodOperator, NumericOperator, Rule, RuleAction, RuleCondition, StringOperator,
};

/// Syntax values emitted by the generated PEG frontend.
pub(super) enum Statement {
    ResponseBodyMimeTypesClear,
    ResponseBodyAccess {
        value: String,
        line: usize,
    },
    ResponseBodyMimeType {
        value: String,
        line: usize,
    },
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
) -> Result<(bool, bool, Vec<String>, Vec<Rule>), LoadError> {
    let mut enabled = false;
    let mut response_body_access = false;
    let mut response_body_mime_types = vec![
        "text/plain".to_owned(),
        "text/html".to_owned(),
        "text/xml".to_owned(),
    ];
    let mut rules = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for statement in statements {
        match statement {
            Statement::ResponseBodyMimeTypesClear => {
                response_body_mime_types.clear();
            }
            Statement::ResponseBodyMimeType { value, line } => {
                let value = value.trim_matches('"');
                let parsed: Vec<String> =
                    value.split_ascii_whitespace().map(str::to_owned).collect();
                if parsed.is_empty()
                    || parsed
                        .iter()
                        .any(|mime| !mime.contains('/') || mime.contains(';'))
                {
                    return Err(LoadError::new(
                        line,
                        "SecResponseBodyMimeType expects MIME types",
                    ));
                }
                response_body_mime_types = parsed;
            }
            Statement::ResponseBodyAccess { value, line } => match value.as_str() {
                "On" => response_body_access = true,
                "Off" => response_body_access = false,
                _ => {
                    return Err(LoadError::new(
                        line,
                        "SecResponseBodyAccess expects On or Off",
                    ));
                }
            },
            Statement::Marker { name, line } => {
                if name.is_empty() || name.chars().any(char::is_whitespace) {
                    return Err(LoadError::new(line, "invalid SecMarker name"));
                }
                rules.push(Rule {
                    condition: RuleCondition::Marker { name },
                    actions: Vec::new(),
                    id: 0,
                    phase: 1,
                    log: false,
                    message: None,
                    logdata: None,
                });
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
                    } else if action == "ctl" {
                        let Some((key, value)) = argument.unwrap_or("").split_once('=') else {
                            return Err(LoadError::new(line, "invalid ctl action"));
                        };
                        if !key.eq_ignore_ascii_case("requestBodyProcessor") {
                            return Err(LoadError::new(line, "unsupported ctl action"));
                        }
                        let name = if value.eq_ignore_ascii_case("URLENCODED") {
                            "URLENCODED"
                        } else {
                            return Err(LoadError::new(line, "unsupported request body processor"));
                        };
                        compiled.push(RuleAction::RequestBodyProcessor { name });
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase.ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if id == 0 || !matches!(phase, 1 | 2) || !ids.insert(id) {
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
                let tx_count = variable
                    .strip_prefix("&TX:")
                    .or_else(|| variable.strip_prefix("&tx:"));
                let tx_value = variable
                    .strip_prefix("TX:")
                    .or_else(|| variable.strip_prefix("tx:"));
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
                let (mut id, mut status, mut phase, mut deny, mut pass, mut skip, mut skip_after) =
                    (None, None, None, false, false, None, None);
                let (mut log, mut message, mut logdata) = (true, None, None);
                let mut compiled_actions = Vec::new();
                for entry in parsed {
                    let action = entry.name;
                    let raw_value = entry.argument;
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
                    } else if action == "skip" {
                        let raw = raw_value.unwrap_or("");
                        if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
                            return Err(LoadError::new(line, "invalid skip argument"));
                        }
                        let count = raw
                            .parse::<usize>()
                            .map_err(|_| LoadError::new(line, "invalid skip argument"))?;
                        if count == 0 {
                            return Err(LoadError::new(line, "invalid skip argument"));
                        }
                        skip = Some(count);
                    } else if action == "skipAfter" {
                        let marker = value.unwrap_or("");
                        if marker.is_empty() {
                            return Err(LoadError::new(line, "invalid skipAfter marker"));
                        }
                        skip_after = Some(marker.to_owned());
                    } else if action == "log" {
                        log = true;
                    } else if action == "nolog" {
                        log = false;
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
                    } else if action == "ctl" {
                        let Some((key, processor)) = value.unwrap_or("").split_once('=') else {
                            return Err(LoadError::new(line, "invalid ctl action"));
                        };
                        if !key.eq_ignore_ascii_case("requestBodyProcessor")
                            || !processor.eq_ignore_ascii_case("URLENCODED")
                        {
                            return Err(LoadError::new(line, "unsupported request body processor"));
                        }
                        compiled_actions
                            .push(RuleAction::RequestBodyProcessor { name: "URLENCODED" });
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase.ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if !(1..=5).contains(&phase)
                    || (!deny
                        && !pass
                        && compiled_actions.is_empty()
                        && skip.is_none()
                        && skip_after.is_none())
                {
                    return Err(LoadError::new(
                        line,
                        "rule requires phase:1 or phase:2 and pass or deny",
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
                } else if let Some(name) = tx_value {
                    crate::state::TxReference::parse(&format!("TX:{name}"))
                        .map_err(|_| LoadError::new(line, "invalid TX variable"))?;
                    RuleCondition::TxValue {
                        name: name.to_owned(),
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                } else if variable == "RESPONSE_BODY" {
                    RuleCondition::ResponseBody {
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                } else if variable == "RESPONSE_STATUS" {
                    RuleCondition::ResponseStatus {
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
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
                if deny {
                    compiled_actions.push(RuleAction::Deny { status });
                } else if pass && compiled_actions.is_empty() {
                    compiled_actions.push(RuleAction::Pass);
                }
                if let Some(count) = skip {
                    compiled_actions.push(RuleAction::Skip { count });
                }
                if let Some(marker) = skip_after {
                    compiled_actions.push(RuleAction::SkipAfter { marker });
                }
                rules.push(Rule {
                    condition,
                    actions: if compiled_actions.is_empty() && pass {
                        vec![RuleAction::Pass, RuleAction::Deny { status }]
                    } else {
                        compiled_actions
                    },
                    id,
                    phase,
                    log,
                    message,
                    logdata,
                });
            }
        }
    }
    if !enabled {
        return Err(LoadError::new(1, "missing `SecRuleEngine On`"));
    }
    let marker_count = rules
        .iter()
        .filter(|r| matches!(r.condition, RuleCondition::Marker { .. }))
        .count();
    let marker_names: std::collections::HashSet<_> = rules
        .iter()
        .filter_map(|r| match &r.condition {
            RuleCondition::Marker { name } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    if marker_names.len() != marker_count {
        return Err(LoadError::new(1, "duplicate SecMarker name"));
    }
    Ok((
        enabled,
        response_body_access,
        response_body_mime_types,
        rules,
    ))
}
