//! Ordered evaluation of compiled rules, independent of the source frontend.

use crate::{Outcome, Rule};

/// Evaluate phase-one rules in source order; the first matching deny terminates.
pub(super) fn request_headers(
    enabled: bool,
    rules: &[Rule],
    method: &[u8],
) -> Result<Outcome, crate::regex::RegexError> {
    if !enabled {
        return Ok(Outcome::Continue);
    }
    for rule in rules.iter().filter(|r| r.phase == 1) {
        let matched = if let Some(regex) = &rule.regex {
            crate::operators::negate(regex.is_match(method)?, rule.negated)
        } else {
            method == rule.method.as_bytes()
        };
        if matched {
            return Ok(Outcome::Deny {
                status: rule.status,
                rule_id: rule.id,
            });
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
                method: "PUT".into(),
                regex: None,
                negated: false,
                id: 1,
                status: 401,
                phase: 1,
            },
            Rule {
                method: "POST".into(),
                regex: None,
                negated: false,
                id: 2,
                status: 402,
                phase: 1,
            },
            Rule {
                method: "POST".into(),
                regex: None,
                negated: false,
                id: 3,
                status: 403,
                phase: 1,
            },
        ];
        assert_eq!(
            request_headers(true, &rules, b"POST").unwrap(),
            Outcome::Deny {
                status: 402,
                rule_id: 2
            }
        );
        assert_eq!(
            request_headers(true, &rules, b"GET").unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            request_headers(false, &rules, b"POST").unwrap(),
            Outcome::Continue
        );
    }
}
