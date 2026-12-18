use modsec::{Engine, Outcome, Request};

#[test]
fn xml_selector_before_body_does_not_poison_later_populated_phase() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:93001,phase:1,pass,nolog,ctl:requestBodyProcessor=XML\"\nSecRule XML:/* \"@streq pear\" \"id:93002,phase:1,pass,nolog,setvar:tx.early=hit\"\nSecRule XML:/* \"@streq pear\" \"id:93003,phase:2,pass,nolog,setvar:tx.later=hit\"\n",
        )
        .unwrap();
    let mut tx = rules
        .transaction(Request::new("POST").with_request_body(b"<fruit><name>pear</name></fruit>"));

    let headers = tx.process_request_headers();
    assert_eq!(headers.unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("early").unwrap(), None);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("later").unwrap(), Some(&b"hit"[..]));
}

#[test]
fn malformed_xml_is_still_an_error_when_the_body_phase_has_real_input() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:93011,phase:1,pass,nolog,ctl:requestBodyProcessor=XML\"\nSecRule XML:/* \"@streq pear\" \"id:93012,phase:2,pass,nolog\"\n",
        )
        .unwrap();
    let mut tx = rules
        .transaction(Request::new("POST").with_request_body(b"<fruit>"));

    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.process_request_body().is_err());
}
