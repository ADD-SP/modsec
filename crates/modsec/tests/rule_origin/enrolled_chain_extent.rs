use modsec::{Engine, EnrolledRuleKind};

#[test]
fn enrollment_reports_completed_chain_extent_in_source_order() {
    let source = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:8801,phase:1,pass,nolog,chain"
SecRule REQUEST_METHOD "@streq GET" "chain"
SecRule REQUEST_METHOD "@streq GET" "nolog"
SecAction "id:8802,phase:2,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:8803,phase:5,pass,nolog,chain"
SecRule REQUEST_METHOD "@streq GET" "nolog"
"#;
    let rules = Engine.load(source).unwrap();
    let enrolled: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(enrolled.len(), 3);
    assert_eq!(enrolled[0].kind, EnrolledRuleKind::SecRule);
    assert_eq!((enrolled[0].phase, enrolled[0].member_count), (1, 3));
    assert!(enrolled[0].chain_starter);
    assert_eq!(enrolled[1].kind, EnrolledRuleKind::SecAction);
    assert_eq!((enrolled[1].phase, enrolled[1].member_count), (2, 1));
    assert!(!enrolled[1].chain_starter);
    assert_eq!((enrolled[2].phase, enrolled[2].member_count), (5, 2));
}

#[test]
fn open_chain_before_action_is_enrolled_and_executes_independently() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8810,phase:1,pass,chain,setvar:TX.starter=hit\"\n",
        "SecAction \"id:8811,phase:1,pass,nolog,setvar:TX.action=ran\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let enrolled: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(enrolled.len(), 2);
    assert_eq!(
        (enrolled[0].kind, enrolled[0].member_count),
        (EnrolledRuleKind::SecRule, 1)
    );
    assert!(enrolled[0].chain_starter);
    assert_eq!(
        (enrolled[1].kind, enrolled[1].declared_id),
        (EnrolledRuleKind::SecAction, Some(8811))
    );
    for (method, matched) in [("GET", true), ("POST", false)] {
        let mut tx = rules.transaction(modsec::Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.tx_get("starter").unwrap(),
            matched.then_some(b"hit".as_slice())
        );
        assert_eq!(tx.tx_get("action").unwrap(), Some(b"ran".as_slice()));
    }
}

#[test]
fn open_chain_before_later_ordinary_rule_remains_rejected() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8812,phase:1,pass,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:8813,phase:1,pass\"\n",
    );
    assert!(Engine.load(source).is_err());
}
