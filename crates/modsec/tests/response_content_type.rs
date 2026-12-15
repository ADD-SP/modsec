use modsec::{Engine, Header, Outcome, Request};

fn rules() -> modsec::RuleSet {
    Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@streq text/html\" \"id:53701,phase:3,deny,status:451\"\n")
        .unwrap()
}

#[test]
fn exposes_media_type_token_at_response_header_phase_only() {
    let rules = rules();
    let headers = [Header {
        name: b"cOnTeNt-TyPe",
        value: b"  text/html ; charset=utf-8",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 53701
        }
    );

    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_response_headers().unwrap(),
        Outcome::Continue
    );

    let mut reused = rules.transaction(Request::new("GET").with_response_headers(&[Header {
        name: b"Content-Type",
        value: b"application/json; charset=utf-8",
    }]));
    assert_eq!(
        reused.process_response_headers().unwrap(),
        Outcome::Continue
    );
}
