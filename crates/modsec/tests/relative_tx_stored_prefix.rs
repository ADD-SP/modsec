use modsec::{Engine, Outcome, Request};

#[test]
fn stored_numeric_prefix_is_used_by_later_phase_after_relative_setvar() {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/T948-relative.rules"
        ))
        .unwrap();
    for (method, expected) in [
        (b"GET".as_slice(), Outcome::Continue),
        (b"POST".as_slice(), Outcome::Continue),
        (
            b"PUT".as_slice(),
            Outcome::Deny {
                status: 453,
                rule_id: 94823,
            },
        ),
        (
            b"HEAD".as_slice(),
            Outcome::Deny {
                status: 454,
                rule_id: 94833,
            },
        ),
        (b"DELETE".as_slice(), Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), expected);
    }
}
