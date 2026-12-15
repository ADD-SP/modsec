use modsec::{Engine, Header, Outcome, Request};

#[test]
fn literal_selected_response_header_compares_as_number_in_phase_three() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@gt 10\" \"id:69301,phase:3,deny,status:451\"\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@streq 12\" \"id:69302,phase:3,deny,status:452\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"X-Fruit-Count",
        value: b"12",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 69301,
        }
    );

    let control = Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@streq 12\" \"id:69302,phase:3,deny,status:452\"\n")
        .unwrap();
    let mut tx = control.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 69302,
        }
    );
}

#[test]
fn numeric_zero_and_missing_selected_response_headers_differ_in_phase_three() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule RESPONSE_HEADERS:X-Fruit-Count \"@eq 0\" \"id:69303,phase:3,deny,status:453\"\n",
        )
        .unwrap();
    let zero = [Header {
        name: b"X-Fruit-Count",
        value: b"0",
    }];
    let mut zero_tx = rules.transaction(Request::new("GET").with_response_headers(&zero));
    assert_eq!(
        zero_tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 69303,
        }
    );

    let mut missing_tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing_tx.process_response_headers().unwrap(),
        Outcome::Continue
    );
}
