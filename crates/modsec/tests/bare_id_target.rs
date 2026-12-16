use modsec::{Engine, Outcome, Request};

#[test]
fn bare_operand_applies_and_preserves_following_declaration_and_fresh_transactions() {
    let source = include_str!("../../../verification/bare-id-target/lf.conf");
    let rules = Engine.load(source).expect("bare target update loads");
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert!(messages.iter().any(|m| m.rule_id == 91501));
        assert!(messages.iter().any(|m| m.rule_id == 91502));
    }
}

#[test]
fn target_update_operand_profiles_keep_error_and_quoted_behavior() {
    let base = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq /fruit\" \"id:91511,phase:1,pass,log,msg:'target label'\"\n";
    let profiles = [
        (
            format!("{base}SecRuleUpdateTargetById 91511 REQUEST_URI\r\n"),
            true,
        ),
        (
            format!("{base}SecRuleUpdateTargetById 91511 REQUEST_URI"),
            true,
        ),
        (
            format!("{base}SecRuleUpdateTargetById 91511 \"REQUEST_URI\"\n"),
            true,
        ),
        (format!("{base}SecRuleUpdateTargetById 91511\n"), false),
    ];
    for (text, succeeds) in profiles {
        assert_eq!(Engine.load(&text).is_ok(), succeeds, "{text:?}");
    }
}
