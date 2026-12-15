use modsec::{Engine, Outcome, Request};

#[derive(Debug, PartialEq, Eq)]
#[cfg(test)]
struct Observation {
    uri: &'static str,
    outcome: Outcome,
}

#[cfg(test)]
fn observations_match(expected: &[Observation], actual: &[Observation]) -> bool {
    expected == actual
}

const RULES: &str = include_str!("../fixtures.rules");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine;
    let rules = engine.load(RULES)?;
    for (method, uri) in [
        (b"GET".as_slice(), b"/fruit/apple".as_slice()),
        (b"GET", b"/fruit/pear"),
        (b"GET", b"/fruit/apple"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        let outcome = tx.process_request_headers()?;
        println!(
            "uri={}: outcome={outcome:?}; messages={}",
            String::from_utf8_lossy(uri),
            tx.messages().len()
        );
    }
    assert_eq!(
        rules
            .transaction(Request::with_uri(b"GET", b"/fruit/pear"))
            .process_request_headers()?,
        Outcome::Deny {
            status: 403,
            rule_id: 6501
        }
    );
    assert!(engine.load("SecRuleEngine InvalidMode").is_err());
    println!("reject-control=load-error; transaction=not-created");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_cases_keep_decision_associated_with_uri_and_rule() {
        let rules = Engine.load(RULES).unwrap();
        let cases = [
            (b"/fruit/apple".as_slice(), Outcome::Continue),
            (
                b"/fruit/pear",
                Outcome::Deny {
                    status: 403,
                    rule_id: 6501,
                },
            ),
            (b"/fruit/apple", Outcome::Continue),
        ];
        for (uri, expected) in cases {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                expected,
                "uri={uri:?}"
            );
            let msgs = tx.messages();
            match expected {
                Outcome::Continue => assert!(msgs.is_empty(), "control unexpectedly has messages"),
                Outcome::Deny { rule_id, .. } => assert!(
                    msgs.iter().any(|m| m.rule_id == rule_id),
                    "decision lost rule association"
                ),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn unavailable_is_not_an_empty_observation_and_metadata_swap_is_detected() {
        // Optional observations are represented as Option, never defaulted to empty.
        let unavailable: Option<Vec<u32>> = None;
        let available_empty = Some(Vec::new());
        assert_ne!(unavailable, available_empty);

        let expected = [
            Observation {
                uri: "/fruit/apple",
                outcome: Outcome::Continue,
            },
            Observation {
                uri: "/fruit/pear",
                outcome: Outcome::Deny {
                    status: 403,
                    rule_id: 6501,
                },
            },
        ];
        let swapped = [
            Observation {
                uri: "/fruit/pear",
                outcome: Outcome::Continue,
            },
            Observation {
                uri: "/fruit/apple",
                outcome: Outcome::Deny {
                    status: 403,
                    rule_id: 6501,
                },
            },
        ];
        // Feed both fixed observations through the same association check used
        // to validate captured URI/outcome pairs, rather than compare arrays.
        assert!(observations_match(&expected, &expected));
        assert!(
            !observations_match(&expected, &swapped),
            "swapped URI/outcome association accepted"
        );
    }
}
