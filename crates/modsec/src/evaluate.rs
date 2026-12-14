//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{
    MethodOperator, Outcome, Rule, RuleAction, RuleCondition,
    state::{StateError, TransactionState},
};

/// Evaluate phase-one rules in source order; each matching rule runs until deny.
pub(super) struct PhaseInputs<'a> {
    pub method: &'a [u8],
    pub response_status: Option<u16>,
    pub response_body: Option<&'a [u8]>,
    pub response_body_access: bool,
    pub request_body_processor: &'a mut &'static str,
}

pub(super) fn phase(
    phase: u8,
    enabled: bool,
    rules: &[Rule],
    inputs: PhaseInputs<'_>,
    state: &mut TransactionState,
) -> Result<(Outcome, Vec<crate::RuleMessage>), StateError> {
    if !enabled {
        return Ok((Outcome::Continue, Vec::new()));
    }
    let mut messages = Vec::new();
    let mut skip_remaining = 0usize;
    let mut skip_to_marker: Option<&str> = None;
    // Flow controls apply only within their originating phase; rules in another
    // phase cannot be skipped by a prior phase's pass.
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
        let matches = match &rule.condition {
            RuleCondition::Always => true,
            RuleCondition::Marker { .. } => false,
            RuleCondition::MethodOperator {
                operator,
                parameter,
                negated,
            } => {
                let matched = match operator {
                    MethodOperator::String(op) => op.evaluate(inputs.method, parameter.as_bytes()),
                    MethodOperator::Numeric(op) => op.evaluate(inputs.method, parameter.as_bytes()),
                };
                crate::operators::negate(matched, *negated)
            }
            RuleCondition::TxValue {
                name,
                operator,
                parameter,
                negated,
            } => {
                let value = state.get_bytes(name)?;
                let rhs = state.expand_bytes(parameter.as_bytes())?;
                let matched = value.is_some_and(|value| match operator {
                    MethodOperator::String(op) => op.evaluate(value, &rhs),
                    MethodOperator::Numeric(op) => op.evaluate(value, &rhs),
                });
                crate::operators::negate(matched, *negated)
            }
            RuleCondition::ResponseStatus {
                operator,
                parameter,
                negated,
            } => {
                let value = inputs.response_status.map(|v| v.to_string());
                let matched = value.as_deref().is_some_and(|value| match operator {
                    MethodOperator::String(op) => {
                        op.evaluate(value.as_bytes(), parameter.as_bytes())
                    }
                    MethodOperator::Numeric(op) => {
                        op.evaluate(value.as_bytes(), parameter.as_bytes())
                    }
                });
                crate::operators::negate(matched, *negated)
            }
            RuleCondition::ResponseBody {
                operator,
                parameter,
                negated,
            } => {
                let matched = inputs.response_body_access
                    && inputs.response_body.is_some_and(|value| match operator {
                        MethodOperator::String(op) => op.evaluate(value, parameter.as_bytes()),
                        MethodOperator::Numeric(op) => op.evaluate(value, parameter.as_bytes()),
                    });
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
        };
        if !matches {
            continue;
        }
        if rule.log {
            messages.push(crate::RuleMessage {
                rule_id: rule.id,
                message: rule.message.clone(),
                logdata: rule.logdata.clone(),
            });
        }
        for action in &rule.actions {
            match action {
                RuleAction::Pass => {}
                RuleAction::Skip { count } => skip_remaining = *count,
                RuleAction::SkipAfter { marker } => skip_to_marker = Some(marker),
                RuleAction::SetVar { expression } => state.apply_setvar_bytes(expression)?,
                RuleAction::RequestBodyProcessor { name } => *inputs.request_body_processor = *name,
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
            },
        ];
        assert_eq!(
            phase(
                1,
                true,
                &rules,
                PhaseInputs {
                    method: b"POST",
                    response_status: None,
                    response_body: None,
                    response_body_access: false,
                    request_body_processor: &mut ""
                },
                &mut TransactionState::default()
            )
            .unwrap()
            .0,
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            phase(
                1,
                true,
                &rules,
                PhaseInputs {
                    method: b"GET",
                    response_status: None,
                    response_body: None,
                    response_body_access: false,
                    request_body_processor: &mut ""
                },
                &mut TransactionState::default()
            )
            .unwrap()
            .0,
            Outcome::Continue
        );
        assert_eq!(
            phase(
                1,
                false,
                &rules,
                PhaseInputs {
                    method: b"POST",
                    response_status: None,
                    response_body: None,
                    response_body_access: false,
                    request_body_processor: &mut ""
                },
                &mut TransactionState::default()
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
            phase(
                1,
                true,
                &rules,
                PhaseInputs {
                    method: b"POST",
                    response_status: None,
                    response_body: None,
                    response_body_access: false,
                    request_body_processor: &mut "",
                },
                &mut state
            ),
            Ok((
                Outcome::Deny {
                    status: 403,
                    rule_id: 2
                },
                vec![
                    crate::RuleMessage {
                        rule_id: 1,
                        message: None,
                        logdata: None
                    },
                    crate::RuleMessage {
                        rule_id: 2,
                        message: None,
                        logdata: None
                    },
                ]
            ))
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
            phase(
                1,
                true,
                &bad,
                PhaseInputs {
                    method: b"POST",
                    response_status: None,
                    response_body: None,
                    response_body_access: false,
                    request_body_processor: &mut "",
                },
                &mut state
            ),
            Err(StateError::MissingVariable(_))
        ));
        assert_eq!(state.get("x").unwrap(), None);
    }
}
