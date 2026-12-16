use modsec::{Engine, Request};

#[test]
fn phase_two_rule_does_not_inherit_phase_one_default_transform() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
            "SecRule REQUEST_METHOD \"@streq patch\" \"id:188201,phase:2,pass,log,msg:'cross-phase'\"\n",
            "SecRule REQUEST_METHOD \"@streq patch\" \"id:188202,phase:2,pass,log,t:lowercase,msg:'local'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("pAtCh"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [188202]
    );
}
