use modsec::{Engine, Outcome, Request};

#[test]
fn response_status_and_protocol_macros_are_live_in_phase_three_assignments() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:91601,phase:3,pass,nolog,setvar:TX.status=%{RESPONSE_STATUS},setvar:TX.alias=%{STATUS},setvar:TX.protocol=%{RESPONSE_PROTOCOL}\"\n",
            "SecRule TX:status \"@streq 201\" \"id:91602,phase:3,deny,status:419\"\n",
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
            status: 419,
            rule_id: 91602
        }
    );
    assert_eq!(tx.tx_get("status").unwrap(), Some(b"201".as_slice()));
    assert_eq!(tx.tx_get("alias").unwrap(), Some(b"201".as_slice()));
    assert_eq!(tx.tx_get("protocol").unwrap(), Some(b"HTTP/1.1".as_slice()));
}
