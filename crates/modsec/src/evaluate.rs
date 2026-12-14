//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{Outcome, Rule};

/// Evaluate phase-one rules in source order; the first matching deny terminates.
pub(super) fn request_headers(
    enabled: bool,
    rules: &[Rule],
    method: &[u8],
) -> (Outcome, Option<crate::RuleMessage>) {
    if !enabled {
        return (Outcome::Continue, None);
    }
    rules
        .iter()
        .find(|rule| rule.phase == 1 && method == rule.method.as_bytes())
        .map_or((Outcome::Continue, None), |rule| {
            let record = rule.log.then(|| crate::RuleMessage {
                rule_id: rule.id,
                message: rule.message.clone(),
                logdata: rule.logdata.clone(),
            });
            let out = if rule.disruptive {
                Outcome::Deny {
                    status: rule.status,
                    rule_id: rule.id,
                }
            } else {
                Outcome::Continue
            };
            (out, record)
        })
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
                Some(crate::RuleMessage {
                    rule_id: 2,
                    message: None,
                    logdata: None
                })
            )
        );
        assert_eq!(
            request_headers(true, &rules, b"GET"),
            (Outcome::Continue, None)
        );
        assert_eq!(
            request_headers(false, &rules, b"POST"),
            (Outcome::Continue, None)
        );
    }
}
