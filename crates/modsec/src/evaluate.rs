//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{Outcome, Rule};

/// Evaluate phase-one rules in source order; the first matching deny terminates.
pub(super) fn request_headers(enabled: bool, rules: &[Rule], method: &[u8]) -> Outcome {
    if !enabled {
        return Outcome::Continue;
    }
    rules
        .iter()
        .find(|rule| {
            if rule.phase != 1 {
                return false;
            }
            let matched = rule
                .method
                .as_ref()
                .is_some_and(|value| method == value.as_bytes())
                || rule
                    .phrases
                    .as_ref()
                    .is_some_and(|phrases| phrases.is_match(method));
            matched ^ rule.negated
        })
        .map_or(Outcome::Continue, |rule| Outcome::Deny {
            status: rule.status,
            rule_id: rule.id,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_order_and_decline_are_preserved() {
        let rules = [
            Rule {
                method: Some("PUT".into()),
                phrases: None,
                negated: false,
                id: 1,
                status: 401,
                phase: 1,
            },
            Rule {
                method: Some("POST".into()),
                phrases: None,
                negated: false,
                id: 2,
                status: 402,
                phase: 1,
            },
            Rule {
                method: Some("POST".into()),
                phrases: None,
                negated: false,
                id: 3,
                status: 403,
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
