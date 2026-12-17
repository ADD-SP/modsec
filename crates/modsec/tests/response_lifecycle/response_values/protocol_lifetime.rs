use modsec::{Engine, Outcome, Request};

#[test]
fn protocol_predicate_visibility_tracks_response_phase_lifecycle() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69101,phase:1,deny,status:461\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69102,phase:3,pass,nolog\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69103,phase:4,deny,status:463\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69104,phase:5,deny,status:464\"\n",
        ))
        .unwrap();
    let protocol = b"HTTP/1.1";
    let mut tx = rules.transaction(Request::new("GET").with_response_protocol(protocol));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.response_protocol(), Some(&protocol[..]));
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 463,
            rule_id: 69103
        }
    );
}

#[test]
fn protocol_predicate_remains_visible_in_phase_five() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69104,phase:5,deny,status:464\"\n",
        ))
        .unwrap();
    let protocol = b"HTTP/1.1";
    let mut tx = rules.transaction(Request::new("GET").with_response_protocol(protocol));
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(
        tx.process_logging().unwrap(),
        Outcome::Deny {
            status: 464,
            rule_id: 69104
        }
    );

    let mut different = rules.transaction(Request::new("GET").with_response_protocol(b"HTTP/2"));
    different.process_request_headers().unwrap();
    different.process_response_headers().unwrap();
    assert_eq!(
        different.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(different.process_logging().unwrap(), Outcome::Continue);

    let mut omitted = rules.transaction(Request::new("GET"));
    omitted.process_request_headers().unwrap();
    assert_eq!(
        omitted.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(omitted.response_protocol(), None);
    omitted.process_response_body().unwrap();
    assert_eq!(omitted.process_logging().unwrap(), Outcome::Continue);
}
