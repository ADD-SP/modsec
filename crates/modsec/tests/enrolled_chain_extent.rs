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
fn rejects_uncompleted_chain_followed_by_another_statement() {
    let source = "SecRule REQUEST_METHOD \"@streq GET\" \"id:8810,phase:1,chain\"\nSecAction \"id:8811,phase:1,pass\"";
    assert!(Engine.load(source).is_err());
}
