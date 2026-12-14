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
    ComponentSignature {
        value: String,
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
) -> Result<(bool, Vec<Rule>, Vec<String>), LoadError> {
    let mut enabled = false;
    let mut rules = Vec::new();
    let mut ids = std::collections::HashSet::new();
    // A SecRule without an action list is a chain continuation. Keep its
    // predicate until the terminal member supplies the chain's metadata/actions.
    let mut pending_chain = Vec::new();
    // Rule identity belongs to the chain starter, not its terminal predicate.
    let mut pending_chain_id = None;
    let mut pending_chain_phase = None;
    let mut pending_chain_actions = Vec::new();
    let mut component_signatures = Vec::new();
    let mut pending_chain_metadata = None;
    for statement in statements {
        if !pending_chain.is_empty() && !matches!(&statement, Statement::Rule { .. }) {
            return Err(LoadError::new(
                1,
                "chain was interrupted before its terminal rule",
            ));
        }
        match statement {
            Statement::ComponentSignature { value } => {
                component_signatures.push(value);
            }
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
                    tags: Vec::new(),
                    version: None,
                    severity: None,
                    audit_logging: None,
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
                    } else if action == "pass"
                        || action == "nolog"
                        || (action == "t" && argument == Some("none"))
                        || action.starts_with("t:")
                        || action == "tag"
                        || action == "ver"
                        || action == "severity"
                        || action.starts_with("tag:")
                        || action.starts_with("ver:")
                        || action.starts_with("severity:")
                    {
                    } else if action == "setvar" || action.starts_with("setvar:") {
                        let normalized = if action == "setvar" {
                            format!("setvar:{}", argument.unwrap_or(""))
                        } else {
                            action
                                .replace("setvar:'", "setvar:")
                                .trim_end_matches('\'')
                                .to_owned()
                        };
                        if normalized.ends_with('=') {
                            return Err(LoadError::new(line, "empty setvar assignment value"));
                        }
                        compiled.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
                        });
                    } else if action == "initcol" {
                        let Some(key) = argument.unwrap_or("").strip_prefix("ip=") else {
                            return Err(LoadError::new(
                                line,
                                "only literal initcol:ip=... is supported",
                            ));
                        };
                        if key.is_empty() || key.contains('%') {
                            return Err(LoadError::new(
                                line,
                                "initcol IP key must be a nonempty literal",
                            ));
                        }
                        compiled.push(RuleAction::InitIp {
                            key: key.to_owned(),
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
                    tags: Vec::new(),
                    version: None,
                    severity: None,
                    audit_logging: None,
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
                let condition = compile_condition(&variable, &operator, line)?;
                if actions.is_empty() {
                    pending_chain.push(condition);
                    // An actionless member can terminate an explicitly started chain.
                    if let Some(id) = pending_chain_id.take() {
                        let phase = pending_chain_phase.take().ok_or_else(|| {
                            LoadError::new(line, "chain starter is missing phase")
                        })?;
                        let (log, message, logdata, tags, version, severity, audit_logging) =
                            pending_chain_metadata.take().unwrap_or((
                                true,
                                None,
                                None,
                                Vec::new(),
                                None,
                                None,
                                None,
                            ));
                        rules.push(Rule {
                            condition: RuleCondition::Group(std::mem::take(&mut pending_chain)),
                            actions: std::mem::take(&mut pending_chain_actions),
                            id,
                            phase,
                            log,
                            message,
                            logdata,
                            tags,
                            version,
                            severity,
                            audit_logging,
                        });
                    }
                    continue;
                }
                let mut predicates = std::mem::take(&mut pending_chain);
                predicates.push(condition);
                let condition = RuleCondition::Group(predicates);
                let parsed = crate::action_list::parse(&actions)
                    .map_err(|_| LoadError::new(line, "invalid action list"))?;
                let (mut id, mut status, mut phase, mut deny, mut pass, mut skip, mut skip_after) =
                    (None, None, None, false, false, None, None);
                let mut chain = false;
                let (mut log, mut message, mut logdata) = (true, None, None);
                let mut audit_logging = None;
                let (mut tags, mut version, mut severity) = (Vec::new(), None, None);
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
                    } else if action == "chain" {
                        chain = true;
                    } else if action == "log" {
                        log = true;
                    } else if action == "nolog" {
                        log = false;
                    } else if action == "auditlog" {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "auditlog takes no argument"));
                        }
                        audit_logging = Some(true);
                    } else if action == "noauditlog" {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "noauditlog takes no argument"));
                        }
                        audit_logging = Some(false);
                    } else if action == "msg" {
                        message = value.map(str::to_owned);
                    } else if action == "logdata" {
                        logdata = value.map(str::to_owned);
                    } else if action == "tag" {
                        let tag = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "tag requires a non-empty value")
                        })?;
                        tags.push(tag.to_owned());
                    } else if action == "ver" {
                        let ver = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "ver requires a non-empty value")
                        })?;
                        version = Some(ver.to_owned());
                    } else if action == "severity" {
                        let v = value
                            .filter(|v| !v.is_empty())
                            .ok_or_else(|| LoadError::new(line, "severity requires a value"))?;
                        severity = Some(match v.to_ascii_lowercase().as_str() {
                            "emergency" => crate::Severity::Emergency,
                            "alert" => crate::Severity::Alert,
                            "critical" => crate::Severity::Critical,
                            "error" => crate::Severity::Error,
                            "warning" => crate::Severity::Warning,
                            "notice" => crate::Severity::Notice,
                            "info" => crate::Severity::Info,
                            "debug" => crate::Severity::Debug,
                            _ => crate::Severity::Numeric(
                                v.parse::<i32>()
                                    .map_err(|_| LoadError::new(line, "invalid severity"))?,
                            ),
                        });
                    } else if action == "t" && value == Some("none") {
                        // No transformations are compiled; t:none is identity.
                    } else if action == "setvar" {
                        let normalized =
                            format!("setvar:{}", value.unwrap_or("").trim_matches(['\'', '"']));
                        if normalized.ends_with('=') {
                            return Err(LoadError::new(line, "empty setvar assignment value"));
                        }
                        compiled_actions.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
                        });
                    } else if action == "initcol" {
                        let Some(key) = value.unwrap_or("").strip_prefix("ip=") else {
                            return Err(LoadError::new(
                                line,
                                "only literal initcol:ip=... is supported",
                            ));
                        };
                        if key.is_empty() || key.contains('%') {
                            return Err(LoadError::new(
                                line,
                                "initcol IP key must be a nonempty literal",
                            ));
                        }
                        compiled_actions.push(RuleAction::InitIp {
                            key: key.to_owned(),
                        });
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                if pending_chain_id.is_some()
                    && id.is_none()
                    && status.is_none()
                    && message.is_none()
                    && (deny || pass)
                {
                    return Err(LoadError::new(
                        line,
                        "disruptive actions are only valid on a chain starter",
                    ));
                }
                if chain {
                    // A later `chain` member extends the original group; its
                    // metadata and identity remain those of the first member.
                    if pending_chain_id.is_some() {
                        if deny || pass {
                            return Err(LoadError::new(
                                line,
                                "disruptive actions are only valid on a chain starter",
                            ));
                        }
                        pending_chain.push(condition);
                        pending_chain_actions.append(&mut compiled_actions);
                        continue;
                    }
                    let starter_id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                    if starter_id == 0 || !ids.insert(starter_id) {
                        return Err(LoadError::new(line, "invalid or duplicate rule id"));
                    }
                    pending_chain_id = Some(starter_id);
                    pending_chain_phase = phase;
                    let starter_status = status.unwrap_or(403);
                    if !(100..=599).contains(&starter_status) {
                        return Err(LoadError::new(line, "status must be between 100 and 599"));
                    }
                    if deny {
                        compiled_actions.push(RuleAction::Deny {
                            status: starter_status,
                        });
                    } else if pass && compiled_actions.is_empty() {
                        compiled_actions.push(RuleAction::Pass);
                    }
                    if let Some(count) = skip {
                        compiled_actions.push(RuleAction::Skip { count });
                    }
                    if let Some(marker) = skip_after {
                        compiled_actions.push(RuleAction::SkipAfter { marker });
                    }
                    pending_chain_actions = compiled_actions;
                    pending_chain_metadata = Some((
                        log,
                        message,
                        logdata,
                        tags,
                        version,
                        severity,
                        audit_logging,
                    ));
                    pending_chain.push(condition);
                    continue;
                }
                let inherited_starter_id = id.is_none() && pending_chain_id.is_some();
                let id = id
                    .or(pending_chain_id.take())
                    .ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase
                    .or(pending_chain_phase.take())
                    .ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if phase != 1
                    || (!deny
                        && !pass
                        && compiled_actions.is_empty()
                        && skip.is_none()
                        && skip_after.is_none())
                {
                    return Err(LoadError::new(
                        line,
                        "rule requires phase:1 and pass or deny",
                    ));
                }
                if id == 0 {
                    return Err(LoadError::new(line, "id must be nonzero"));
                }
                if !inherited_starter_id && !ids.insert(id) {
                    return Err(LoadError::new(line, "duplicate rule id"));
                }
                let status = status.unwrap_or(403);
                if !(100..=599).contains(&status) {
                    return Err(LoadError::new(line, "status must be between 100 and 599"));
                }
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
                compiled_actions.splice(0..0, std::mem::take(&mut pending_chain_actions));
                let (
                    starter_log,
                    starter_message,
                    starter_logdata,
                    starter_tags,
                    starter_version,
                    starter_severity,
                    starter_audit_logging,
                ) = pending_chain_metadata.take().unwrap_or((
                    log,
                    message.clone(),
                    logdata.clone(),
                    tags,
                    version,
                    severity,
                    audit_logging,
                ));
                rules.push(Rule {
                    condition,
                    actions: if compiled_actions.is_empty() && pass {
                        vec![RuleAction::Pass, RuleAction::Deny { status }]
                    } else {
                        compiled_actions
                    },
                    id,
                    phase,
                    log: starter_log,
                    message: starter_message.or(message),
                    logdata: starter_logdata.or(logdata),
                    tags: starter_tags,
                    version: starter_version,
                    severity: starter_severity,
                    audit_logging: starter_audit_logging,
                });
            }
        }
    }
    if !pending_chain.is_empty() {
        return Err(LoadError::new(1, "chain is missing a terminal rule"));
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
    Ok((enabled, rules, component_signatures))
}

/// Lower a rule predicate independently of its enclosing rule's phase and actions.
fn compile_condition(
    variable: &str,
    source_operator: &str,
    line: usize,
) -> Result<RuleCondition, LoadError> {
    let tx_count = variable
        .strip_prefix("&TX:")
        .or_else(|| variable.strip_prefix("&tx:"));
    let tx_value = variable
        .strip_prefix("TX:")
        .or_else(|| variable.strip_prefix("tx:"));
    let ip_value = variable
        .strip_prefix("IP:")
        .or_else(|| variable.strip_prefix("ip:"));
    let tx_regex = variable
        .get(..3)
        .filter(|prefix| prefix.eq_ignore_ascii_case("TX:"))
        .and_then(|_| variable.get(3..))
        .and_then(|tail| tail.strip_prefix('/').and_then(|s| s.strip_suffix('/')));
    let (operator, negated) = source_operator
        .strip_prefix('!')
        .map_or((source_operator, false), |s| (s, true));
    let (name, parameter) = operator.split_once(' ').unwrap_or((operator, ""));
    let operator = match name {
        "@rx" => MethodOperator::Regex {
            regex: crate::regex::Regex::new(parameter)
                .map_err(|_| LoadError::new(line, "invalid regex pattern"))?,
            negated,
        },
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
    if let Some(name) = tx_count {
        if !matches!(operator, MethodOperator::Numeric(_)) {
            return Err(LoadError::new(line, "TX count requires numeric operator"));
        }
        crate::state::TxReference::parse(&format!("TX:{name}"))
            .map_err(|_| LoadError::new(line, "invalid TX count variable"))?;
        let MethodOperator::Numeric(numeric) = operator else {
            return Err(LoadError::new(line, "TX count requires numeric operator"));
        };
        Ok(RuleCondition::TxCount {
            name: name.to_owned(),
            operator: numeric,
            parameter: parameter.to_owned(),
        })
    } else if let Some(pattern) = tx_regex {
        if matches!(operator, MethodOperator::Numeric(_)) {
            return Err(LoadError::new(
                line,
                "TX regex target requires value operator",
            ));
        }
        Ok(RuleCondition::TxRegex {
            regex: crate::regex::Regex::new(pattern)
                .map_err(|_| LoadError::new(line, "invalid TX target regex"))?,
            operator,
            parameter: parameter.to_owned(),
            negated,
        })
    } else if variable
        .get(..3)
        .is_some_and(|p| p.eq_ignore_ascii_case("TX:"))
        && variable[3..].starts_with('/')
    {
        Err(LoadError::new(line, "invalid TX regex target"))
    } else if let Some(name) = ip_value {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(LoadError::new(line, "invalid IP selector"));
        }
        Ok(RuleCondition::IpValue {
            name: name.to_owned(),
            operator,
            parameter: parameter.to_owned(),
            negated,
        })
    } else if let Some(name) = tx_value {
        crate::state::TxReference::parse(&format!("TX:{name}"))
            .map_err(|_| LoadError::new(line, "invalid TX variable"))?;
        Ok(RuleCondition::TxValue {
            name: name.to_owned(),
            operator,
            parameter: parameter.to_owned(),
            negated,
        })
    } else {
        if variable != "REQUEST_METHOD" {
            return Err(LoadError::new(line, "unsupported variable"));
        }
        Ok(RuleCondition::MethodOperator {
            operator,
            parameter: parameter.to_owned(),
            negated,
        })
    }
}
