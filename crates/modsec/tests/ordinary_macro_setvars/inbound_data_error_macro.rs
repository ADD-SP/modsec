use modsec::{Engine, Header, Outcome, Request, RuleSet};

const RULES: &str = include_str!("../../../../verification/gaps/t1318/inbound-error-common.conf");

fn transaction<'s, 'r>(
    engine: &'s RuleSet,
    headers: &'r [Header<'r>],
    body: &'r [u8],
) -> modsec::Transaction<'s, 'r> {
    engine.transaction(
        Request::with_uri(b"POST", b"/fruit?q=plum")
            .with_headers(headers)
            .with_request_body(body),
    )
}

#[test]
fn inbound_data_error_distinguishes_absent_empty_from_measured_literal_zero_and_one() {
    let engine = Engine.load(RULES).unwrap();
    let cases = [
        (
            b"application/json".as_slice(),
            include_bytes!("../../../../verification/gaps/t1318/below.json").as_slice(),
            false,
            "fig",
        ),
        (
            b"application/json",
            include_bytes!("../../../../verification/gaps/t1318/equal.json"),
            false,
            "pear",
        ),
        (
            b"application/json",
            include_bytes!("../../../../verification/gaps/t1318/inbound-error-over.json"),
            true,
            "",
        ),
        (
            b"text/plain",
            include_bytes!("../../../../verification/gaps/t1318/inbound-error-over.json"),
            false,
            "",
        ),
    ];

    for (content_type, body, expected_error, expected_fruit) in cases {
        let headers = [Header {
            name: b"Content-Type",
            value: content_type,
        }];
        let mut tx = transaction(&engine, &headers, body);
        tx.process_request_headers().unwrap();
        let phase1 = tx.messages().iter().find(|m| m.rule_id == 1347011).unwrap();
        // Before request-body processing, an unset value expands to empty text;
        // after processing, false is the literal `0`, not an empty placeholder.
        assert_eq!(phase1.message.as_deref(), Some("p1:I<>Q<plum>"));
        assert_eq!(phase1.logdata.as_deref(), Some("I<>F<>"));

        let outcome = tx.process_request_body().unwrap();
        assert_eq!(outcome, Outcome::Continue);
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        let phase2 = tx.messages().iter().find(|m| m.rule_id == 1347012).unwrap();
        let projected = if expected_error { "1" } else { "0" };
        assert_eq!(
            phase2.message.as_deref(),
            Some(format!("p2:I<{projected}>Q<plum>").as_str())
        );
        assert_eq!(
            phase2.logdata.as_deref(),
            Some(format!("I<{projected}>F<{expected_fruit}>").as_str())
        );
        let phase5 = tx.messages().iter().find(|m| m.rule_id == 1347015).unwrap();
        assert_eq!(
            phase5.message.as_deref(),
            Some(format!("p5:I<{projected}>Q<plum>").as_str())
        );
        assert_eq!(
            phase5.logdata.as_deref(),
            Some(format!("I<{projected}>F<{expected_fruit}>").as_str())
        );
        assert!(!tx.request_body_decision().unwrap().rejected());
    }
}

#[test]
fn fresh_transaction_resets_macro_and_explicit_rule_intervention_is_separate() {
    let engine = Engine.load(RULES).unwrap();
    let oversized_headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut oversized = transaction(
        &engine,
        &oversized_headers,
        include_bytes!("../../../../verification/gaps/t1318/inbound-error-over.json"),
    );
    oversized.process_request_headers().unwrap();
    assert_eq!(oversized.process_request_body().unwrap(), Outcome::Continue);
    let fresh_headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut fresh = transaction(
        &engine,
        &fresh_headers,
        include_bytes!("../../../../verification/gaps/t1318/equal.json"),
    );
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        fresh
            .messages()
            .iter()
            .find(|m| m.rule_id == 1347012)
            .unwrap()
            .message
            .as_deref(),
        Some("p2:I<0>Q<plum>")
    );

    let blocking = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1347099,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let blocked_headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    let mut blocked = transaction(
        &blocking,
        &blocked_headers,
        include_bytes!("../../../../verification/gaps/t1318/inbound-error-over.json"),
    );
    blocked.process_request_headers().unwrap();
    assert_eq!(
        blocked.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1347099
        }
    );
}
