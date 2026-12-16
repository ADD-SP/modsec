use modsec::{Engine, Outcome, Request};

#[test]
fn current_rule_logdata_expands_tx_for_ordinary_rules_and_preserves_controls() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:logdata \"@streq fruit=apple\" \"id:61002,phase:1,pass,log,msg:'dynamic-hit',logdata:'fruit=%{TX.fruit}'\"\n",
            "SecRule RULE:logdata \"@streq literal-fruit\" \"id:61004,phase:1,pass,log,msg:'literal-hit',logdata:'literal-fruit'\"\n",
            "SecRule RULE:logdata \"@streq fruit=\" \"id:61006,phase:1,pass,log,msg:'absent-is-empty',logdata:'fruit=%{TX.absent}'\"\n",
        ))
        .unwrap();

    for (fruit, expected_id) in [
        (b"apple".as_slice(), Some(61002)),
        (b"pear".as_slice(), None),
        (b"plum".as_slice(), Some(61006)),
    ] {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.tx_set("fruit", fruit).unwrap();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        assert_eq!(
            expected_id.is_some_and(|id| ids.contains(&id)),
            expected_id.is_some(),
            "{ids:?}"
        );
    }
}

#[test]
fn inherited_parent_logdata_is_expanded_when_later_chain_member_selects_it() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:fruit \"@streq apple\" \"id:61010,phase:1,pass,chain,log,logdata:'fruit=%{TX.fruit}'\"\n",
            "SecRule RULE:logdata \"@streq fruit=apple\" \"log,msg:'inherited-hit'\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:61011,phase:1,pass,chain,log,logdata:'fruit=%{TX.fruit}'\"\n",
            "SecRule RULE:logdata \"@streq fruit=apple\" \"log,msg:'must-not-match'\"\n",
        ))
        .unwrap();

    for (fruit, should_match) in [(b"apple".as_slice(), true), (b"pear".as_slice(), false)] {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.tx_set("fruit", fruit).unwrap();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("inherited-hit")),
            should_match
        );
    }
}

#[test]
fn retained_logdata_can_reference_the_declared_current_rule_message() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975930,phase:1,pass,log,msg:'longan',logdata:'self=%{RULE:msg}'\"\n",
        ))
        .unwrap();

    for method in ["PATCH", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let matched = method == "PATCH";
        assert_eq!(tx.messages().len(), usize::from(matched));
        if matched {
            let event = &tx.messages()[0];
            assert_eq!(event.message.as_deref(), Some("longan"));
            assert_eq!(event.logdata.as_deref(), Some("self=longan"));
        }
    }
}
