//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{LoadError, Rule};

/// Syntax values emitted by the generated PEG frontend.
pub(super) enum Statement {
    Engine {
        value: String,
        line: usize,
    },
    Rule {
        variables: String,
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
                variables,
                operator,
                actions,
                line,
            } => {
                let targets = crate::target_list::parse(&variables)
                    .map_err(|_| LoadError::new(line, "invalid target list"))?;
                for target in &targets {
                    let family = target.variable;
                    let selector = target.selector;
                let scalar = matches!(family,
                    "REQUEST_METHOD" | "REQUEST_URI" | "REQUEST_URI_RAW" |
                    "REQUEST_URI_PATH" | "REQUEST_FILENAME" | "QUERY_STRING" |
                    "REQUEST_HEADERS" | "REQUEST_HEADERS_NAMES" | "REQUEST_HEADERS_COUNT" |
                    "REQUEST_COOKIES" | "REQUEST_COOKIES_NAMES" | "REQUEST_COOKIES_COUNT" |
                    "ARGS" | "ARGS_NAMES" | "ARGS_COUNT" | "ARGS_GET" | "ARGS_POST" |
                    "ARGS_GET_NAMES" | "ARGS_POST_NAMES" | "ARGS_GET_COUNT" | "ARGS_POST_COUNT" |
                    "REQUEST_BODY" | "RESPONSE_BODY" | "RESPONSE_HEADERS" |
                    "RESPONSE_HEADERS_NAMES" | "RESPONSE_HEADERS_COUNT");
                let keyed = selector.is_some_and(|s| !s.is_empty()) && matches!(family,
                    "REQUEST_HEADERS" | "REQUEST_COOKIES" | "ARGS" | "ARGS_GET" | "ARGS_POST");
                if (selector.is_none() && !scalar) || (selector.is_some() && !keyed) {
                    return Err(LoadError::new(line, "unsupported variable"));
                }
                }
                let expected = operator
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
                    variables: targets.iter().map(|target| match target.selector {
                        Some(selector) => format!("{}:{selector}", target.variable),
                        None => target.variable.to_owned(),
                    }).collect(),
                    expected: expected.as_bytes().to_vec(),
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
