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
fn retained_logdata_treats_rule_message_as_empty_in_projection_context() {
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
            assert_eq!(event.logdata.as_deref(), Some("self="));
        }
    }
}

#[test]
fn unknown_rule_member_in_retained_logdata_expands_empty_without_masking_other_errors() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@streq PATCH" "id:975940,phase:1,pass,log,msg:'apricot',logdata:'self=%{RULE:unknown}tail'"#,
            "\n",
        ))
        .unwrap();

    for method in ["PATCH", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == "PATCH" {
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("self=tail"));
        } else {
            assert!(tx.messages().is_empty());
        }
    }
}

#[test]
fn retained_logdata_rule_member_family_is_case_and_delimiter_insensitive() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:975950,phase:1,pass,log,msg:'fruit',logdata:'a=%{RULE:unknown};b=%{rUlE:GuAvA};c=%{RULE.guava};d=%{RULE}'\"\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975951,phase:1,pass,log,msg:'rule-hit',logdata:'x%{RULE:unknown}y'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("PATCH"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let data: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.logdata.as_deref())
        .collect();
    assert_eq!(data, [Some("a=;b=;c=;d="), Some("xy")]);
}

#[test]
fn retained_logdata_rejects_unknown_families_and_empty_rule_selectors_at_load() {
    for macro_text in ["%{REQUEST_BASENMAE}", "%{RULE:}", "%{RULE.}"] {
        let rule = format!(
            "SecRuleEngine On\nSecAction \"id:975960,phase:1,pass,log,msg:'fruit',logdata:'{macro_text}'\"\n"
        );
        let error = Engine.load(&rule).expect_err(macro_text);
        assert_eq!(error.line(), 2, "{macro_text}");
        assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax, "{macro_text}");
    }
}
