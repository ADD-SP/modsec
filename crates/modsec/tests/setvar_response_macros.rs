use modsec::{Engine, Outcome, Request};

#[test]
fn response_status_and_protocol_macros_are_live_in_phase_three_assignments() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91601,phase:3,pass,nolog,setvar:TX.status=%{RESPONSE_STATUS},setvar:TX.alias=%{STATUS},setvar:TX.protocol=%{RESPONSE_PROTOCOL}\"\n",
            // Keep the status observation non-intervening so the following
            // protocol rule is reached and independently observes its TX value.
            "SecRule TX:status \"@streq 201\" \"id:91602,phase:3,pass,nolog\"\n",
            "SecRule TX:protocol \"@streq HTTP/1.1\" \"id:91603,phase:3,deny,status:420\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.attach_response_status(201).unwrap();
    tx.attach_response_protocol(b"HTTP/1.1").unwrap();
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 91603
        }
    );
    assert_eq!(tx.tx_get("status").unwrap(), Some(b"201".as_slice()));
    assert_eq!(tx.tx_get("alias").unwrap(), Some(b"201".as_slice()));
    assert_eq!(tx.tx_get("protocol").unwrap(), Some(b"HTTP/1.1".as_slice()));
}

#[test]
fn response_assignment_missing_values_are_empty_and_transaction_local() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91611,phase:3,pass,nolog,setvar:TX.status=%{RESPONSE_STATUS},setvar:TX.protocol=%{RESPONSE_PROTOCOL}\"\n",
        "SecRule TX:status \"@streq 201\" \"id:91612,phase:3,deny,status:421\"\n",
        "SecRule TX:protocol \"@streq HTTP/1.1\" \"id:91613,phase:3,deny,status:422\"\n",
    )).unwrap();
    let mut absent = rules.transaction(Request::new("GET"));
    absent.process_request_headers().unwrap();
    assert_eq!(
        absent.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(absent.tx_get("status").unwrap(), Some(b"".as_slice()));
    assert_eq!(absent.tx_get("protocol").unwrap(), Some(b"".as_slice()));

    let mut observed = rules.transaction(Request::new("GET"));
    observed.process_request_headers().unwrap();
    observed.attach_response_status(201).unwrap();
    observed.attach_response_protocol(b"HTTP/1.1").unwrap();
    assert_eq!(
        observed.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 91612
        }
    );
    assert_eq!(observed.tx_get("status").unwrap(), Some(b"201".as_slice()));
    assert_eq!(
        observed.tx_get("protocol").unwrap(),
        Some(b"HTTP/1.1".as_slice())
    );

    let mut isolated = rules.transaction(Request::new("GET"));
    isolated.process_request_headers().unwrap();
    isolated.process_response_headers().unwrap();
    assert_eq!(isolated.tx_get("status").unwrap(), Some(b"".as_slice()));
}

#[test]
fn response_assignment_is_unavailable_before_response_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91621,phase:1,pass,nolog,setvar:TX.status=%{RESPONSE_STATUS}\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_status(201).unwrap();
    // Assignment is not evaluated until its declared phase; response metadata
    // is provided only to response-header and later stage evaluation.
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("status").unwrap(), Some(b"".as_slice()));
}

#[test]
fn response_status_and_protocol_empty_scalars_match_direct_and_assigned_predicates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_STATUS \"@rx ^$\" \"id:91631,phase:1,pass,nolog,setvar:TX.status=%{RESPONSE_STATUS}\"\n",
            "SecRule TX:status \"@rx ^$\" \"id:91632,phase:1,pass,nolog\"\n",
            "SecRule RESPONSE_PROTOCOL \"@rx ^$\" \"id:91633,phase:1,pass,nolog,setvar:TX.protocol=%{RESPONSE_PROTOCOL}\"\n",
            "SecRule TX:protocol \"@rx ^$\" \"id:91634,phase:1,pass,nolog\"\n",
            "SecRule RESPONSE_STATUS \"@streq 201\" \"id:91635,phase:3,pass,nolog\"\n",
            "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:91636,phase:3,deny,status:423\"\n",
        ))
        .unwrap();
    let mut request_phase = rules.transaction(Request::new("GET"));
    // Even pre-attached future response values are invisible at phase 1.
    request_phase.attach_response_status(201).unwrap();
    request_phase.attach_response_protocol(b"HTTP/1.1").unwrap();
    assert_eq!(
        request_phase.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        request_phase.tx_get("status").unwrap(),
        Some(b"".as_slice())
    );
    assert_eq!(
        request_phase.tx_get("protocol").unwrap(),
        Some(b"".as_slice())
    );

    let mut response_phase = rules.transaction(Request::new("GET"));
    response_phase.process_request_headers().unwrap();
    response_phase.attach_response_status(201).unwrap();
    response_phase
        .attach_response_protocol(b"HTTP/1.1")
        .unwrap();
    assert_eq!(
        response_phase.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 91636
        }
    );
}
