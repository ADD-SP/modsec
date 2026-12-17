use modsec::{Engine, Header, Outcome, Request};

const RULES: &str = include_str!("../../../../../verification/gaps/evidence/T1323/rules.conf");

#[test]
fn phase_two_length_candidate_is_measured_after_body_processing() {
    let rules = Engine.load(RULES).unwrap();
    for (name, body, expected) in [
        (
            "omitted",
            None,
            Outcome::Deny {
                status: 461,
                rule_id: 971401,
            },
        ),
        (
            "empty",
            Some(&b""[..]),
            Outcome::Deny {
                status: 461,
                rule_id: 971401,
            },
        ),
        (
            "apple",
            Some(&b"apple"[..]),
            Outcome::Deny {
                status: 462,
                rule_id: 971402,
            },
        ),
    ] {
        let headers = [Header {
            name: b"content-type",
            value: b"text/plain",
        }];
        let mut request = Request::new("POST").with_headers(&headers);
        if let Some(body) = body {
            request = request.with_request_body(body);
        }
        let mut tx = rules.transaction(request);
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{name}"
        );
        assert_eq!(tx.process_request_body().unwrap(), expected, "{name}");
    }

    // A missing collection member has no candidate; it must not match @eq 0.
    let missing = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Missing \"@eq 0\" \"id:971404,phase:2,deny,status:464\"\n",
        ))
        .unwrap();
    let mut tx = missing.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
}
