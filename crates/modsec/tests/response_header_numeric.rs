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
