use modsec::{Engine, Request};

#[test]
fn omitted_rule_phase_uses_request_header_transform_slot_not_latest_default() {
    // A phase-2 default must not move an ordinary implicit rule out of phase
    // one or apply its transform there. Explicit phase controls still inherit
    // their matching phase defaults; declaration order is immaterial.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:2,pass,nolog,t:lowercase\"\n",
        "SecDefaultAction \"phase:1,pass,nolog,t:none\"\n",
        "SecRule REQUEST_METHOD \"@streq get\" \"id:984831,pass,log,msg:'implicit'\"\n",
        "SecRule REQUEST_METHOD \"@streq get\" \"id:984832,phase:1,pass,log,msg:'explicit-one'\"\n",
        "SecRule REQUEST_METHOD \"@streq get\" \"id:984833,phase:2,pass,log,msg:'explicit-two'\"\n",
        "SecDefaultAction \"phase:1,pass,nolog,t:lowercase\"\n",
        "SecRule REQUEST_METHOD \"@streq get\" \"id:984834,pass,log,msg:'implicit-after'\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [984832]
    );
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [984832, 984833]
    );
    assert!(tx.messages().iter().all(|m| m.rule_id != 984831));
    assert!(tx.messages().iter().any(|m| m.rule_id == 984834));

    let mut negative = rules.transaction(Request::new("HEAD"));
    negative.process_request_headers().unwrap();
    negative.process_request_body().unwrap();
    assert!(negative.messages().is_empty());
}
