//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{Outcome, Request, RequestVariables, Rule};

/// Evaluate phase-one rules in source order; the first matching deny terminates.
pub(super) fn request_headers(enabled: bool, rules: &[Rule], request: &Request<'_>) -> Outcome {
    if !enabled {
        return Outcome::Continue;
    }
    rules
        .iter()
        .find(|rule| {
            rule.phase == 1
                && rule.variables.iter().any(|variable| {
                    RequestVariables::resolve(request, variable.as_bytes())
                        .is_some_and(|values| values.iter().any(|v| v.bytes.as_ref() == rule.expected))
                })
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
                variables: vec!["REQUEST_METHOD".into()],
                expected: b"PUT".to_vec(),
                id: 1,
                status: 401,
                phase: 1,
            },
            Rule {
                variables: vec!["REQUEST_METHOD".into()],
                expected: b"POST".to_vec(),
                id: 2,
                status: 402,
                phase: 1,
            },
            Rule {
                variables: vec!["REQUEST_METHOD".into()],
                expected: b"POST".to_vec(),
                id: 3,
                status: 403,
                phase: 1,
            },
        ];
        assert_eq!(
            request_headers(true, &rules, &Request::new("POST")),
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(true, &rules, &Request::new("GET")),
            Outcome::Continue
        );
        assert_eq!(
            request_headers(false, &rules, &Request::new("POST")),
            Outcome::Continue
        );
    }
}
