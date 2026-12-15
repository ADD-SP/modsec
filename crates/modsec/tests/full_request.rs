use modsec::{Engine, EngineConfig, Header, Operator, OperatorError, Outcome, Request};

#[derive(Debug)]
struct ExactAggregate;

impl Operator for ExactAggregate {
    fn evaluate(&self, value: &[u8], _parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == b"Content-Type: text/plain\nX-Fruit: pear\n\n\npear")
    }
}

#[test]
fn full_request_aggregates_header_lines_and_body_only_after_body_phase() {
    let mut config = EngineConfig::new();
    config
        .operators_mut()
        .register("exactbytes", ExactAggregate)
        .unwrap();
    let rules = Engine.load_with_config(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST \"@exactbytes ignored\" \"id:927902,phase:2,deny,status:410\"\n",
        ), &config)
        .unwrap();
    let headers = [
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&headers)
            .with_request_body(b"pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 927902
        }
    );

    // Exact byte comparison rejects the same headers in reverse insertion order.
    let reversed = [headers[1], headers[0]];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&reversed)
            .with_request_body(b"pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);

    let length_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 45\" \"id:927901,phase:2,deny,status:410\"\n",
        ))
        .unwrap();
    let mut tx = length_rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&headers)
            .with_request_body(b"pear"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 927901
        }
    );
}

#[test]
fn full_request_variables_are_not_available_before_body_publication() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 1\" \"id:927903,phase:1,deny,status:411\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn bodyless_phase_two_publishes_headers_and_keeps_transactions_isolated() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 27\" \"id:927904,phase:2,deny,status:412\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for _ in 0..2 {
        let mut tx =
            rules.transaction(Request::with_uri(b"POST", b"/fruit").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 412,
                rule_id: 927904
            }
        );
    }
}
