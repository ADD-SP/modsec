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
                let method = operator
                    .strip_prefix("@streq ")
                    .ok_or_else(|| LoadError::new(line, "unsupported operator"))?;
                let parsed = crate::action_list::parse(&actions)
                    .map_err(|_| LoadError::new(line, "invalid action list"))?;
                let (mut id, mut status, mut phase, mut deny, mut pass) =
                    (None, None, None, false, false);
                let (mut log, mut message, mut logdata) = (true, None, None);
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
                    } else if action == "nolog" {
                        log = false;
                    } else if action == "msg" {
                        message = value.map(str::to_owned);
                    } else if action == "logdata" {
                        logdata = value.map(str::to_owned);
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported action `{action}`"),
                        ));
                    }
                }
                let id = id.ok_or_else(|| LoadError::new(line, "missing id"))?;
                let phase = phase.ok_or_else(|| LoadError::new(line, "missing phase"))?;
                if phase != 1 || (!deny && !pass) {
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
                let status = status.unwrap_or(403);
                if !(100..=599).contains(&status) {
                    return Err(LoadError::new(line, "status must be between 100 and 599"));
                }
                rules.push(Rule {
                    method: method.to_owned(),
                    id,
                    status,
                    phase,
                    disruptive: deny,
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
    Ok((enabled, rules))
}
