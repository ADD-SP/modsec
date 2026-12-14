//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{
    MethodOperator, Outcome, Rule, RuleAction, RuleCondition, TransactionError,
    collections::{Collection, CollectionStore},
    state::{StateError, TransactionState},
};

/// Evaluate phase-one rules in source order; each matching rule runs until deny.
pub(super) struct EvaluationContext<'a> {
    pub phase: u8,
    pub enabled: bool,
    pub rules: &'a [Rule],
    pub method: &'a [u8],
    pub response_status: Option<u16>,
    pub response_body: Option<&'a [u8]>,
    pub state: &'a mut TransactionState,
    pub ip_collection_key: &'a mut Option<String>,
    pub collections: &'a CollectionStore,
}

pub(super) fn request_headers(
    context: EvaluationContext<'_>,
) -> Result<(Outcome, Vec<crate::RuleMessage>), TransactionError> {
    let EvaluationContext {
        phase,
        enabled,
        rules,
        method,
        response_status,
        response_body,
        state,
        ip_collection_key,
        collections,
    } = context;
    if !enabled {
        return Ok((Outcome::Continue, Vec::new()));
    }
    let mut messages = Vec::new();
    let mut skip_remaining = 0usize;
    let mut skip_to_marker: Option<&str> = None;
    for rule in rules.iter().filter(|rule| rule.phase == phase) {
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
        let mut captures = None;
        // Capture ranges belong to the exact subject matched, not mutable TX
        // state after this rule's earlier actions have run.
        let mut capture_subject: Option<Vec<u8>> = None;
        let matches = match &rule.condition {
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
                    MethodOperator::ValidateByteRange(range) => range.matches(method),
                    MethodOperator::ValidateUrlEncoding => {
                        crate::validation::invalid_url_encoding(method)
                    }
                    MethodOperator::ValidateUtf8Encoding => {
                        crate::validation::invalid_utf8_encoding(method)
                    }
                    MethodOperator::Regex { regex, negated } => {
                        if !negated {
                            captures = regex.captures(method)?;
                            if captures.is_some() {
                                capture_subject = Some(method.to_vec());
                            }
                            captures.is_some()
                        } else {
                            crate::operators::negate(regex.is_match(method)?, *negated)
                        }
                    }
                };
                if matches!(operator, MethodOperator::Regex { .. }) {
                    matched
                } else {
                    crate::operators::negate(matched, *negated)
                }
            }
            RuleCondition::ResponseStatus {
                operator,
                parameter,
                negated,
            } => response_status
                .map(|status| {
                    let value = status.to_string();
                    let matched = match operator {
                        MethodOperator::String(op) => {
                            op.evaluate(value.as_bytes(), parameter.as_bytes())
                        }
                        MethodOperator::Numeric(op) => {
                            op.evaluate(value.as_bytes(), parameter.as_bytes())
                        }
                        _ => false,
                    };
                    crate::operators::negate(matched, *negated)
                })
                .unwrap_or(false),
            RuleCondition::ResponseBody {
                operator,
                parameter,
                negated,
            } => match response_body {
                Some(body) => {
                    let matched = match operator {
                        MethodOperator::String(op) => op.evaluate(body, parameter.as_bytes()),
                        MethodOperator::Numeric(op) => op.evaluate(body, parameter.as_bytes()),
                        MethodOperator::ValidateByteRange(range) => range.matches(body),
                        MethodOperator::ValidateUrlEncoding => {
                            crate::validation::invalid_url_encoding(body)
                        }
                        MethodOperator::ValidateUtf8Encoding => {
                            crate::validation::invalid_utf8_encoding(body)
                        }
                        MethodOperator::Regex { regex, negated } => {
                            if !negated {
                                captures = regex.captures(body)?;
                                if captures.is_some() {
                                    capture_subject = Some(body.to_vec());
                                }
                                captures.is_some()
                            } else {
                                crate::operators::negate(regex.is_match(body)?, *negated)
                            }
                        }
                    };
                    if matches!(operator, MethodOperator::Regex { .. }) {
                        matched
                    } else {
                        crate::operators::negate(matched, *negated)
                    }
                }
                None => false,
            },
            RuleCondition::TxValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = state.get_bytes(name)?;
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let (present, matched) = match value {
                    None => (false, false),
                    Some(value) => {
                        let matched = match operator {
                            MethodOperator::String(op) => op.evaluate(value, &rhs),
                            MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                            MethodOperator::ValidateByteRange(range) => range.matches(value),
                            MethodOperator::ValidateUrlEncoding => {
                                crate::validation::invalid_url_encoding(value)
                            }
                            MethodOperator::ValidateUtf8Encoding => {
                                crate::validation::invalid_utf8_encoding(value)
                            }
                            MethodOperator::Regex {
                                regex,
                                negated: op_negated,
                            } => {
                                if !op_negated {
                                    captures = regex.captures(value)?;
                                    if captures.is_some() {
                                        capture_subject = Some(value.to_vec());
                                    }
                                    captures.is_some()
                                } else {
                                    crate::operators::negate(regex.is_match(value)?, *op_negated)
                                }
                            }
                        };
                        (true, matched)
                    }
                };
                if !present {
                    false
                } else if matches!(operator, MethodOperator::Regex { .. }) {
                    matched
                } else {
                    crate::operators::negate(matched, *negated)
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
                    let selector = regex
                        .as_ref()
                        .map_err(|pattern| TransactionError::InvalidTxSelector(pattern.clone()))?;
                    if selector.is_match(name.as_bytes())? {
                        let current = match operator {
                            MethodOperator::String(op) => op.evaluate(value, &rhs),
                            MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                            MethodOperator::ValidateByteRange(range) => range.matches(value),
                            MethodOperator::ValidateUrlEncoding => {
                                crate::validation::invalid_url_encoding(value)
                            }
                            MethodOperator::ValidateUtf8Encoding => {
                                crate::validation::invalid_utf8_encoding(value)
                            }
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
                        MethodOperator::ValidateByteRange(range) => range.matches(value),
                        MethodOperator::ValidateUrlEncoding => {
                            crate::validation::invalid_url_encoding(value)
                        }
                        MethodOperator::ValidateUtf8Encoding => {
                            crate::validation::invalid_utf8_encoding(value)
                        }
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
                RuleAction::Capture => {
                    if let Some(captures) = &captures {
                        for (index, range) in captures.iter().enumerate() {
                            if let (Some(range), Some(subject)) =
                                (range, capture_subject.as_deref())
                            {
                                state.set_bytes(
                                    &index.to_string(),
                                    subject[range.clone()].to_vec(),
                                )?;
                            }
                        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::StateError;

    fn empty_store() -> CollectionStore {
        CollectionStore::default()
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
            request_headers(EvaluationContext {
                phase: 1,
                enabled: true,
                rules: &rules,
                method: b"POST",
                response_status: None,
                response_body: None,
                state: &mut TransactionState::default(),
                ip_collection_key: &mut None,
                collections: &empty_store()
            })
            .unwrap()
            .0,
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(EvaluationContext {
                phase: 1,
                enabled: true,
                rules: &rules,
                method: b"GET",
                response_status: None,
                response_body: None,
                state: &mut TransactionState::default(),
                ip_collection_key: &mut None,
                collections: &empty_store()
            })
            .unwrap()
            .0,
            Outcome::Continue
        );
        assert_eq!(
            request_headers(EvaluationContext {
                phase: 1,
                enabled: false,
                rules: &rules,
                method: b"POST",
                response_status: None,
                response_body: None,
                state: &mut TransactionState::default(),
                ip_collection_key: &mut None,
                collections: &empty_store()
            })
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
            request_headers(EvaluationContext {
                phase: 1,
                enabled: true,
                rules: &rules,
                method: b"POST",
                response_status: None,
                response_body: None,
                state: &mut state,
                ip_collection_key: &mut None,
                collections: &empty_store()
            })
            .unwrap(),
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
            request_headers(EvaluationContext {
                phase: 1,
                enabled: true,
                rules: &bad,
                method: b"POST",
                response_status: None,
                response_body: None,
                state: &mut state,
                ip_collection_key: &mut None,
                collections: &empty_store()
            }),
            Err(TransactionError::State(StateError::MissingVariable(_)))
        ));
        assert_eq!(state.get("x").unwrap(), None);
    }
}
