use modsec::{Engine, Request};

#[test]
fn message_update_applies_in_declaration_order_and_only_when_original_is_absent() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42301,phase:1,pass\"\n",
            "SecRuleUpdateActionById 42301 \"msg:'cherry'\"\n",
            "SecRuleUpdateActionById 42301 \"msg:'date'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42302,phase:1,pass,msg:'banana'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| (m.rule_id, m.message.as_deref()))
            .collect::<Vec<_>>(),
        [(42301, Some("date")), (42302, Some("banana"))]
    );
}

#[test]
fn explicit_message_wins_and_unmatched_update_is_ineffective() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42301 \"msg:'cherry'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42301,phase:1,pass,msg:'apple'\"\n",
            "SecRuleUpdateActionById 42399 \"msg:'date'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("apple"));
}

#[test]
fn malformed_or_unsupported_update_is_rejected() {
    for input in [
        "SecRuleUpdateActionById nope \"msg:'x'\"",
        "SecRuleUpdateActionById 42301 \"unknown:'x'\"",
        "SecRuleUpdateActionById 42301 \"\"",
    ] {
        assert!(Engine.load(input).is_err(), "accepted {input}");
    }
}
