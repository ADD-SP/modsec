//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{
    MethodOperator, Outcome, Rule, RuleAction, RuleCondition, TransactionError,
    collections::{Collection, CollectionStore},
    state::{StateError, TransactionState},
};

/// Evaluate phase-one rules in source order; each matching rule runs until deny.
pub(super) fn request_headers(
    enabled: bool,
    rules: &[Rule],
    method: &[u8],
    state: &mut TransactionState,
    ip_collection_key: &mut Option<String>,
    collections: &CollectionStore,
) -> Result<(Outcome, Vec<crate::RuleMessage>), TransactionError> {
    if !enabled {
        return Ok((Outcome::Continue, Vec::new()));
    }
    let mut messages = Vec::new();
    let mut skip_remaining = 0usize;
    let mut skip_to_marker: Option<&str> = None;
    for rule in rules.iter().filter(|rule| rule.phase == 1) {
        if let RuleCondition::Marker { name } = &rule.condition {
            if skip_to_marker == Some(name.as_str()) {
                skip_to_marker = None;
            }
            continue;
        }
        if skip_to_marker.is_some() {
            continue;
        }
        if skip_remaining > 0 {
            skip_remaining -= 1;
            continue;
        }
        let matches = match &rule.condition {
            RuleCondition::Group(predicates) => {
                evaluate_group(predicates, method, state, ip_collection_key, collections)?
            }
            RuleCondition::Always => true,
            RuleCondition::Marker { .. } => false,
            RuleCondition::MethodOperator {
                operator,
                parameter,
                negated,
            } => {
                let matched = match operator {
                    MethodOperator::String(op) => op.evaluate(method, parameter.as_bytes()),
                    MethodOperator::Numeric(op) => op.evaluate(method, parameter.as_bytes()),
                    MethodOperator::Regex { regex, negated } => {
                        crate::operators::negate(regex.is_match(method)?, *negated)
                    }
                };
                if matches!(operator, MethodOperator::Regex { .. }) {
                    matched
                } else {
                    crate::operators::negate(matched, *negated)
                }
            }
            RuleCondition::TxValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = state.get_bytes(name)?;
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                match value {
                    // An absent target is not a value that can satisfy even a
                    // negated operator. Keep it distinct from present-empty.
                    None => false,
                    Some(value) => {
                        let matched = match operator {
                            MethodOperator::String(op) => op.evaluate(value, &rhs),
                            MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                            MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                        };
                        crate::operators::negate(matched, *negated)
                    }
                }
            }
            RuleCondition::TxRegex {
                regex,
                operator,
                parameter,
                negated,
            } => {
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let mut matched = false;
                for (name, value) in state.entries() {
                    if regex.is_match(name.as_bytes())? {
                        let current = match operator {
                            MethodOperator::String(op) => op.evaluate(value, &rhs),
                            MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                            MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                        };
                        matched |= current;
                    }
                }
                crate::operators::negate(matched, *negated)
            }
            RuleCondition::TxCount {
                name,
                operator,
                parameter,
            } => {
                let reference_text = format!("&TX:{name}");
                let reference = crate::state::TxReference::parse(&reference_text)?;
                let count = state.lookup(reference)?.count.to_string();
                operator.evaluate(count.as_bytes(), parameter.as_bytes())
            }
            RuleCondition::IpValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = if let Some(key) = ip_collection_key.as_deref() {
                    collections
                        .get(
                            Collection::Ip,
                            &format!("{key}:{}", name.to_ascii_lowercase()),
                        )
                        .map_err(StateError::from)?
                } else {
                    None
                };
                let matched = match value.as_deref() {
                    None => false,
                    Some(value) => match operator {
                        MethodOperator::String(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Numeric(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                    },
                };
                crate::operators::negate(matched, *negated)
            }
        };
        if !matches {
            continue;
        }
        if rule.log {
            messages.push(crate::RuleMessage {
                rule_id: rule.id,
                message: rule.message.clone(),
                logdata: rule.logdata.clone(),
                tags: rule.tags.clone(),
                version: rule.version.clone(),
                severity: rule.severity.clone(),
                audit_logging: rule.audit_logging,
            });
        }
        for action in &rule.actions {
            match action {
                RuleAction::Pass => {}
                RuleAction::Skip { count } => skip_remaining = *count,
                RuleAction::SkipAfter { marker } => skip_to_marker = Some(marker),
                RuleAction::SetVar { expression } => {
                    if let Some(key) = ip_collection_key.as_deref() {
                        if let Some(rest) = expression
                            .get(..7)
                            .filter(|p| p.eq_ignore_ascii_case(b"setvar:"))
                            .map(|_| &expression[7..])
                        {
                            if rest
                                .get(..3)
                                .is_some_and(|p| p.eq_ignore_ascii_case(b"IP."))
                            {
                                let tail = &rest[3..];
                                let separator =
                                    tail.iter().position(|b| *b == b'=').ok_or_else(|| {
                                        StateError::InvalidSetVar(
                                            String::from_utf8_lossy(expression).into_owned(),
                                        )
                                    })?;
                                let (name, value) = (&tail[..separator], &tail[separator + 1..]);
                                let name = std::str::from_utf8(name).map_err(|_| {
                                    StateError::InvalidSetVar(
                                        String::from_utf8_lossy(expression).into_owned(),
                                    )
                                })?;
                                if name.is_empty()
                                    || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                                {
                                    return Err(StateError::InvalidSetVar(
                                        String::from_utf8_lossy(expression).into_owned(),
                                    )
                                    .into());
                                }
                                let expanded = state.expand_bytes(value)?;
                                collections
                                    .store_or_update(
                                        Collection::Ip,
                                        format!("{key}:{}", name.to_ascii_lowercase()),
                                        expanded,
                                    )
                                    .map_err(StateError::from)?;
                            } else {
                                state.apply_setvar_bytes(expression)?;
                            }
                        } else {
                            state.apply_setvar_bytes(expression)?;
                        }
                    } else {
                        state.apply_setvar_bytes(expression)?;
                    }
                }
                RuleAction::InitIp { key } => *ip_collection_key = Some(key.clone()),
                RuleAction::Deny { status } => {
                    return Ok((
                        Outcome::Deny {
                            status: *status,
                            rule_id: rule.id,
                        },
                        messages,
                    ));
                }
            }
        }
    }
    Ok((Outcome::Continue, messages))
}

fn evaluate_group(
    predicates: &[RuleCondition],
    method: &[u8],
    state: &mut TransactionState,
    ip_collection_key: &mut Option<String>,
    collections: &CollectionStore,
) -> Result<bool, TransactionError> {
    for predicate in predicates {
        let matched = match predicate {
            RuleCondition::Group(children) => {
                evaluate_group(children, method, state, ip_collection_key, collections)?
            }
            RuleCondition::Always => true,
            RuleCondition::Marker { .. } => false,
            RuleCondition::MethodOperator {
                operator,
                parameter,
                negated,
            } => {
                let matched = match operator {
                    MethodOperator::String(op) => op.evaluate(method, parameter.as_bytes()),
                    MethodOperator::Numeric(op) => op.evaluate(method, parameter.as_bytes()),
                    MethodOperator::Regex { regex, negated } => {
                        crate::operators::negate(regex.is_match(method)?, *negated)
                    }
                };
                if matches!(operator, MethodOperator::Regex { .. }) {
                    matched
                } else {
                    crate::operators::negate(matched, *negated)
                }
            }
            RuleCondition::TxValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = state.get_bytes(name)?;
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let (matched, present) = match value {
                    Some(value) => match operator {
                        MethodOperator::String(op) => (op.evaluate(value, &rhs), true),
                        MethodOperator::Numeric(op) => (op.evaluate(value, &rhs), true),
                        MethodOperator::Regex { regex, .. } => (regex.is_match(value)?, true),
                    },
                    None => (false, false),
                };
                present && crate::operators::negate(matched, *negated)
            }
            RuleCondition::TxCount {
                name,
                operator,
                parameter,
            } => {
                let reference_text = format!("&TX:{name}");
                let reference = crate::state::TxReference::parse(&reference_text)?;
                let count = state.lookup(reference)?.count.to_string();
                operator.evaluate(count.as_bytes(), parameter.as_bytes())
            }
            RuleCondition::TxRegex {
                regex,
                operator,
                parameter,
                negated,
            } => {
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let mut matched = false;
                let mut present = false;
                for (name, value) in state.entries() {
                    if regex.is_match(name.as_bytes())? {
                        present = true;
                        let current = match operator {
                            MethodOperator::String(op) => op.evaluate(value, &rhs),
                            MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                            MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                        };
                        matched |= current;
                    }
                }
                present && crate::operators::negate(matched, *negated)
            }
            RuleCondition::IpValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = if let Some(key) = ip_collection_key.as_deref() {
                    collections
                        .get(
                            Collection::Ip,
                            &format!("{key}:{}", name.to_ascii_lowercase()),
                        )
                        .map_err(StateError::from)?
                } else {
                    None
                };
                let matched = match value.as_deref() {
                    None => false,
                    Some(value) => match operator {
                        MethodOperator::String(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Numeric(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Regex { regex, .. } => regex.is_match(value)?,
                    },
                };
                crate::operators::negate(matched, *negated)
            }
        };
        if !matched {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::StateError;

    fn empty_store() -> CollectionStore {
        CollectionStore::default()
    }

    #[test]
    fn predicate_group_requires_every_condition_in_order() {
        let rule = Rule {
            condition: RuleCondition::Group(vec![
                RuleCondition::MethodOperator {
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                RuleCondition::TxValue {
                    name: "flag".into(),
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "yes".into(),
                    negated: false,
                },
            ]),
            actions: vec![RuleAction::Deny { status: 403 }],
            id: 42,
            phase: 1,
            log: true,
            message: None,
            logdata: None,
            tags: Vec::new(),
            version: None,
            severity: None,
            audit_logging: None,
        };
        let mut state = TransactionState::default();
        state.apply_setvar_bytes(b"setvar:TX.flag=yes").unwrap();
        let collections = empty_store();
        let mut ip_key = None;
        assert!(matches!(
            request_headers(
                true,
                std::slice::from_ref(&rule),
                b"POST",
                &mut state,
                &mut ip_key,
                &collections
            )
            .unwrap()
            .0,
            Outcome::Deny { rule_id: 42, .. }
        ));
        assert_eq!(
            request_headers(true, &[rule], b"GET", &mut state, &mut ip_key, &collections)
                .unwrap()
                .0,
            Outcome::Continue
        );
    }

    #[test]
    fn source_order_and_decline_are_preserved() {
        let rules = [
            Rule {
                condition: RuleCondition::MethodOperator {
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "PUT".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Pass, RuleAction::Deny { status: 401 }],
                id: 1,
                phase: 1,
                log: true,
                message: None,
                logdata: None,
                tags: Vec::new(),
                version: None,
                severity: None,
                audit_logging: None,
            },
            Rule {
                condition: RuleCondition::MethodOperator {
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Deny { status: 402 }],
                id: 2,
                phase: 1,
                log: true,
                message: None,
                logdata: None,
                tags: Vec::new(),
                version: None,
                severity: None,
                audit_logging: None,
            },
            Rule {
                condition: RuleCondition::MethodOperator {
                    operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                    parameter: "POST".into(),
                    negated: false,
                },
                actions: vec![RuleAction::Deny { status: 403 }],
                id: 3,
                phase: 1,
                log: true,
                message: None,
                logdata: None,
                tags: Vec::new(),
                version: None,
                severity: None,
                audit_logging: None,
            },
        ];
        assert_eq!(
            request_headers(
                true,
                &rules,
                b"POST",
                &mut TransactionState::default(),
                &mut None,
                &empty_store()
            )
            .unwrap()
            .0,
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(
                true,
                &rules,
                b"GET",
                &mut TransactionState::default(),
                &mut None,
                &empty_store()
            )
            .unwrap()
            .0,
            Outcome::Continue
        );
        assert_eq!(
            request_headers(
                false,
                &rules,
                b"POST",
                &mut TransactionState::default(),
                &mut None,
                &empty_store()
            )
            .unwrap()
            .0,
            Outcome::Continue
        );
    }

    #[test]
    fn matching_rules_run_setvar_in_action_and_source_order_and_propagate_errors() {
        let make = |id, actions| Rule {
            condition: RuleCondition::MethodOperator {
                operator: MethodOperator::String(crate::operators::StringOperator::Streq),
                parameter: "POST".into(),
                negated: false,
            },
            actions,
            id,
            phase: 1,
            log: true,
            message: None,
            logdata: None,
            tags: Vec::new(),
            version: None,
            severity: None,
            audit_logging: None,
        };
        let rules = [
            make(
                1,
                vec![
                    RuleAction::SetVar {
                        expression: b"setvar:TX.a=first".to_vec(),
                    },
                    RuleAction::SetVar {
                        expression: b"setvar:TX.a=%{TX.a}-second".to_vec(),
                    },
                    RuleAction::Pass,
                ],
            ),
            make(
                2,
                vec![
                    RuleAction::SetVar {
                        expression: b"setvar:TX.b=%{TX.a}".to_vec(),
                    },
                    RuleAction::Deny { status: 403 },
                ],
            ),
        ];
        let mut state = TransactionState::default();
        assert_eq!(
            request_headers(true, &rules, b"POST", &mut state, &mut None, &empty_store()).unwrap(),
            (
                Outcome::Deny {
                    status: 403,
                    rule_id: 2
                },
                vec![
                    crate::RuleMessage {
                        rule_id: 1,
                        message: None,
                        logdata: None,
                        tags: Vec::new(),
                        version: None,
                        severity: None,
                        audit_logging: None,
                    },
                    crate::RuleMessage {
                        rule_id: 2,
                        message: None,
                        logdata: None,
                        tags: Vec::new(),
                        version: None,
                        severity: None,
                        audit_logging: None,
                    },
                ]
            )
        );
        assert_eq!(state.get("a").unwrap(), Some(b"first-second".as_slice()));
        assert_eq!(state.get("b").unwrap(), Some(b"first-second".as_slice()));
        let bad = [make(
            3,
            vec![RuleAction::SetVar {
                expression: b"setvar:TX.x=%{TX.absent}".to_vec(),
            }],
        )];
        assert!(matches!(
            request_headers(true, &bad, b"POST", &mut state, &mut None, &empty_store()),
            Err(TransactionError::State(StateError::MissingVariable(_)))
        ));
        assert_eq!(state.get("x").unwrap(), None);
    }
}
