//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{Outcome, Rule, RuleAction, RuleCondition};

/// Evaluate phase-one rules in source order; the first matching deny terminates.
pub(super) fn request_headers(enabled: bool, rules: &[Rule], method: &[u8]) -> Outcome {
    if !enabled {
        return Outcome::Continue;
    }
    for rule in rules.iter().filter(|rule| rule.phase == 1) {
        let matches = match &rule.condition {
            RuleCondition::MethodEquals(expected) => method == expected.as_bytes(),
        };
        if !matches {
            continue;
        }
        for action in &rule.actions {
            match action {
                RuleAction::Pass => {}
                RuleAction::Deny { status } => {
                    return Outcome::Deny {
                        status: *status,
                        rule_id: rule.id,
                    };
                }
            }
        }
    }
    Outcome::Continue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_order_and_decline_are_preserved() {
        let rules = [
            Rule {
                condition: RuleCondition::MethodEquals("PUT".into()),
                actions: vec![RuleAction::Pass, RuleAction::Deny { status: 401 }],
                id: 1,
                phase: 1,
            },
            Rule {
                condition: RuleCondition::MethodEquals("POST".into()),
                actions: vec![RuleAction::Deny { status: 402 }],
                id: 2,
                phase: 1,
            },
            Rule {
                condition: RuleCondition::MethodEquals("POST".into()),
                actions: vec![RuleAction::Deny { status: 403 }],
                id: 3,
                phase: 1,
            },
        ];
        assert_eq!(
            request_headers(true, &rules, b"POST"),
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(request_headers(true, &rules, b"GET"), Outcome::Continue);
        assert_eq!(request_headers(false, &rules, b"POST"), Outcome::Continue);
    }
}
