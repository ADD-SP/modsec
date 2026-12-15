use modsec::{Engine, Request};

#[test]
fn mixed_case_identifier_and_phase_are_recognized_without_rewriting_payloads() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"iD:93101,pHaSe:2,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecAction \"ID:93102,PHASE:2,pass,nolog,setvar:TX.action=pear\"\n",
        ))
        .unwrap();
    for (method, expected) in [("POST", Some(b"apple".as_slice())), ("GET", None)] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
        assert_eq!(tx.tx_get("TX.action").unwrap(), None);
        tx.process_request_body().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), expected);
        assert_eq!(tx.tx_get("TX.action").unwrap(), Some(b"pear".as_slice()));
    }
}

#[test]
fn unknown_action_names_remain_rejected() {
    for source in [
        "SecRuleEngine On\nSecAction \"IDENTIFIER:93103,phase:1,pass\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:93104,PHASEX:1,pass\"\n",
    ] {
        assert!(Engine.load(source).is_err(), "accepted {source:?}");
    }
}
