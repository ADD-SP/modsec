use modsec::{Engine, Header, Outcome, Request};

#[test]
fn full_request_aggregates_header_lines_and_body_only_after_body_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule FULL_REQUEST_LENGTH \"@eq 31\" \"id:927901,phase:2,deny,status:410\"\n",
            "SecRule FULL_REQUEST \"@contains pear\" \"id:927902,phase:2,deny,status:410\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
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
