//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{Outcome, Rule};

/// Evaluate phase-one rules in source order; each matching rule runs until deny.
pub(super) fn request_headers(
    enabled: bool,
    rules: &[Rule],
    method: &[u8],
) -> (Outcome, Vec<crate::RuleMessage>) {
    if !enabled {
        return (Outcome::Continue, Vec::new());
    }
    let mut messages = Vec::new();
    for rule in rules {
        if rule.phase != 1 || method != rule.method.as_bytes() {
            continue;
        }
        if rule.log {
            messages.push(crate::RuleMessage {
                rule_id: rule.id,
                message: rule.message.clone(),
                logdata: rule.logdata.clone(),
            });
        }
        if rule.disruptive {
            return (
                Outcome::Deny {
                    status: rule.status,
                    rule_id: rule.id,
                },
                messages,
            );
        }
    }
    (Outcome::Continue, messages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_order_and_decline_are_preserved() {
        let rules = [
            Rule {
                method: "PUT".into(),
                id: 1,
                status: 401,
                phase: 1,
                disruptive: true,
                log: true,
                message: None,
                logdata: None,
            },
            Rule {
                method: "POST".into(),
                id: 2,
                status: 402,
                phase: 1,
                disruptive: true,
                log: true,
                message: None,
                logdata: None,
            },
            Rule {
                method: "POST".into(),
                id: 3,
                status: 403,
                phase: 1,
                disruptive: true,
                log: true,
                message: None,
                logdata: None,
            },
        ];
        assert_eq!(
            request_headers(true, &rules, b"POST"),
            (
                Outcome::Deny {
                    status: 402,
                    rule_id: 2
                },
                vec![crate::RuleMessage {
                    rule_id: 2,
                    message: None,
                    logdata: None
                }]
            )
        );
        assert_eq!(
            request_headers(true, &rules, b"GET"),
            (Outcome::Continue, vec![])
        );
        assert_eq!(
            request_headers(false, &rules, b"POST"),
            (Outcome::Continue, vec![])
        );
    }
}
