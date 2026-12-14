//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{
    MethodOperator, Outcome, Rule, RuleAction, RuleCondition,
    state::{StateError, TransactionState},
};

/// Evaluate phase-one rules in source order; the first matching deny terminates.
pub(super) fn request_headers(
    enabled: bool,
    rules: &[Rule],
    method: &[u8],
    state: &mut TransactionState,
) -> Result<Outcome, StateError> {
    if !enabled {
        return Ok(Outcome::Continue);
    }
    let phase_rules: Vec<_> = rules.iter().filter(|rule| rule.phase == 1).collect();
    let mut skip_remaining = 0usize;
    let mut skip_to_marker: Option<&str> = None;
    for rule in phase_rules {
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
                    MethodOperator::String(op) => op.evaluate(method, parameter.as_bytes()),
                    MethodOperator::Numeric(op) => op.evaluate(method, parameter.as_bytes()),
                };
                crate::operators::negate(matched, *negated)
            }
        };
        if !matches {
            continue;
        }
        for action in &rule.actions {
            match action {
                RuleAction::Pass => {}
                RuleAction::Skip { count } => skip_remaining = *count,
                RuleAction::SkipAfter { marker } => skip_to_marker = Some(marker),
                RuleAction::SetVar { expression } => state.apply_setvar_bytes(expression)?,
                RuleAction::Deny { status } => {
                    return Ok(Outcome::Deny {
                        status: *status,
                        rule_id: rule.id,
                    });
                }
            }
        }
    }
    Ok(Outcome::Continue)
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
            },
        ];
        assert_eq!(
            request_headers(true, &rules, b"POST", &mut TransactionState::default()).unwrap(),
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(true, &rules, b"GET", &mut TransactionState::default()).unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            request_headers(false, &rules, b"POST", &mut TransactionState::default()).unwrap(),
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
            request_headers(true, &rules, b"POST", &mut state),
            Ok(Outcome::Deny {
                status: 403,
                rule_id: 2
            })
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
            request_headers(true, &bad, b"POST", &mut state),
            Err(StateError::MissingVariable(_))
        ));
        assert_eq!(state.get("x").unwrap(), None);
    }
}
