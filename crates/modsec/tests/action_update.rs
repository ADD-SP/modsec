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
        "SecRuleUpdateActionById 42301 \"severity:purple\"",
    ] {
        assert!(Engine.load(input).is_err(), "accepted {input}");
    }
}

#[test]
fn explicit_severity_wins_updates_while_message_and_other_metadata_are_preserved() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42310,phase:1,pass,msg:'apple',tag:'orchard',severity:4\"\n",
            "SecRuleUpdateActionById 42310 \"severity:WARNING\"\n",
            "SecRuleUpdateActionById 42310 \"severity:4\"\n",
            "SecRuleUpdateActionById 42310 \"severity:CRITICAL\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42313,phase:1,pass,msg:'pear',severity:4\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 2);
    let message = &tx.messages()[0];
    assert_eq!(message.rule_id, 42310);
    assert_eq!(message.message.as_deref(), Some("apple"));
    // Native v3.0.17 applies the action update before the rule's explicit
    // severity action, so the declared value remains authoritative.
    assert_eq!(message.severity, Some(modsec::Severity::Numeric(4)));
    assert_eq!(message.tags, ["orchard"]);
    assert_eq!(tx.messages()[1].message.as_deref(), Some("pear"));
    assert_eq!(
        tx.messages()[1].severity,
        Some(modsec::Severity::Numeric(4))
    );
}

#[test]
fn updates_still_apply_when_the_rule_omits_severity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42312,phase:1,pass,msg:'apple',tag:'orchard'\"\n",
            "SecRuleUpdateActionById 42312 \"severity:WARNING\"\n",
            "SecRuleUpdateActionById 42312 \"severity:CRITICAL\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    let message = &tx.messages()[0];
    assert_eq!(message.message.as_deref(), Some("apple"));
    assert_eq!(message.severity, Some(modsec::Severity::Critical));
    assert_eq!(message.tags, ["orchard"]);
}

#[test]
fn severity_update_without_message_preserves_original_message_and_missing_id_is_noop() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42311 \"severity:4\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42311,phase:1,pass,msg:'apple',tag:'fruit'\"\n",
            "SecRuleUpdateActionById 42399 \"severity:CRITICAL\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    let message = &tx.messages()[0];
    assert_eq!(message.rule_id, 42311);
    assert_eq!(message.message.as_deref(), Some("apple"));
    assert_eq!(message.severity, Some(modsec::Severity::Numeric(4)));
    assert_eq!(message.tags, ["fruit"]);
}
