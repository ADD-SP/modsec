use modsec::{Engine, Request};

#[test]
fn rule_tx_hyphen_names_support_assignment_case_overwrite_and_readback() {
    let engine = Engine
        .load(
            "SecRuleEngine On\n\
             SecAction \"id:935001,phase:1,pass,nolog,setvar:TX.fruit-label=apple\"\n\
             SecRule TX:FRUIT-LABEL \"@streq apple\" \"id:935002,phase:1,pass,nolog,setvar:TX.Fruit-Label=pear\"\n\
             SecRule TX:fruit-label \"@streq pear\" \"id:935003,phase:1,deny,status:431\"\n",
        )
        .expect("bounded rule-language TX names should load");
    let mut tx = engine.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 431,
            rule_id: 935003
        }
    );
    assert!(tx.tx_get("fruit-label").is_err());
}

#[test]
fn literal_hyphenated_tx_declaration_is_readable_by_later_rule() {
    let engine = Engine
        .load(
            "SecRuleEngine On\n\
             SecAction \"id:935010,phase:1,pass,nolog,setvar:TX.fruit-label=apple\"\n\
             SecRule TX:fruit-label \"@streq apple\" \"id:935011,phase:1,deny,status:432\"\n",
        )
        .unwrap();
    let mut tx = engine.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 432,
            rule_id: 935011
        }
    );
}
