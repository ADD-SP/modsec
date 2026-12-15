use modsec::{ConfigSource, Engine, Outcome, Request, SourceError};

#[test]
fn first_explicit_mode_controls_distinct_method_unit() {
    let first = ConfigSource::new("mode.conf", "SecRuleEngine On\n");
    let second = ConfigSource::new(
        "methods.conf",
        "SecRuleEngine Off\nSecRule REQUEST_METHOD \"@streq APPLE\" \"id:995901,phase:1,deny,status:409,msg:'apple'\"\n",
    );
    let split = Engine.load_method_units(first, second).unwrap();
    let mut tx = split.transaction(Request::new("APPLE"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 995901
        }
    );

    let combined = Engine.load_sources(&[
        ConfigSource::new("mode.conf", "SecRuleEngine On\n"),
        ConfigSource::new("methods.conf", "SecRuleEngine Off\nSecRule REQUEST_METHOD \"@streq APPLE\" \"id:995902,phase:1,deny,status:409,msg:'apple'\"\n"),
    ]).unwrap();
    let mut tx = combined.transaction(Request::new("APPLE"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn empty_first_unit_and_second_unit_rule_origin_are_preserved() {
    let rules = Engine.load_method_units(ConfigSource::new("empty.conf", ""), ConfigSource::new("ordinary-fruit.conf", "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:995903,phase:1,deny,status:410,msg:'pear'\"\n")).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("pear"))
    );
}

#[test]
fn rejects_out_of_scope_directives_and_preserves_origin_diagnostic() {
    let error = Engine
        .load_method_units(
            ConfigSource::new("mode.conf", "SecRequestBodyAccess Off\n"),
            ConfigSource::new("ordinary-fruit.conf", ""),
        )
        .unwrap_err();
    assert!(
        matches!(error, SourceError::RuleAt { path, source } if path.ends_with("mode.conf") && source.kind() == modsec::LoadErrorKind::Unsupported)
    );

    let error = Engine.load_method_units(
        ConfigSource::new("mode.conf", "SecRuleEngine On\n"),
        ConfigSource::new("ordinary-fruit.conf", "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:995904,phase:1,deny,status:410,chain\"\n"),
    ).unwrap_err();
    assert!(
        matches!(error, SourceError::RuleAt { path, .. } if path.ends_with("ordinary-fruit.conf"))
    );
}

#[test]
fn literal_chain_in_message_is_not_chain_action() {
    let rules = Engine.load_method_units(
        ConfigSource::new("empty.conf", "SecRuleEngine On\n"),
        ConfigSource::new(
            "ordinary-fruit.conf",
            "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:995905,phase:1,deny,status:410,msg:'chain'\"\n",
        ),
    ).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 995905
        }
    );
}

#[test]
fn escaped_quotes_cannot_confuse_split_chain_detection() {
    // Escaped delimiters are deliberately outside this bounded API's subset.
    // Reject the whole source rather than risk identifying a quoted value as
    // the action list and dropping an unsupported chain directive.
    let source = concat!(
        "SecRule REQUEST_METHOD \"@streq PEAR\" ",
        "\"id:995906,phase:1,deny,status:410,msg:'quote: \\\" chain',chain\"\n",
    );
    let error = Engine
        .load_method_units(
            ConfigSource::new("empty.conf", ""),
            ConfigSource::new("escaped-method.conf", source),
        )
        .unwrap_err();
    assert!(
        matches!(error, SourceError::RuleAt { path, source } if path.ends_with("escaped-method.conf") && source.kind() == modsec::LoadErrorKind::Unsupported)
    );
}

#[test]
fn first_and_second_unit_rules_retain_source_order_and_origin() {
    let rules = Engine.load_method_units(
        ConfigSource::new("first-fruit.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:995910,phase:1,pass,log,msg:'first-fruit'\"\n"),
        ConfigSource::new("second-fruit.conf", "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:995911,phase:1,deny,status:411,msg:'second-fruit'\"\n"),
    ).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 411,
            rule_id: 995911
        }
    );
    let messages = tx.messages();
    let first = messages
        .iter()
        .position(|m| m.message.as_deref() == Some("first-fruit"))
        .unwrap();
    let second = messages
        .iter()
        .position(|m| m.message.as_deref() == Some("second-fruit"))
        .unwrap();
    assert!(first < second);
}

#[test]
fn first_matching_unit_rule_wins_before_later_deny() {
    let rules = Engine.load_method_units(
        ConfigSource::new("first-fruit.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:995910,phase:1,deny,status:410,msg:'first-fruit'\"\n"),
        ConfigSource::new("second-fruit.conf", "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:995911,phase:1,deny,status:411,msg:'second-fruit'\"\n"),
    ).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 995910
        }
    );
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("first-fruit"))
    );
    assert!(
        !tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("second-fruit"))
    );
}

#[test]
fn duplicate_ids_across_units_are_rejected() {
    let error = Engine.load_method_units(
        ConfigSource::new("first-fruit.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:995912,phase:1,pass\"\n"),
        ConfigSource::new("second-fruit.conf", "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:995912,phase:1,pass\"\n"),
    ).unwrap_err();
    assert!(
        matches!(error, SourceError::RuleAt { path, .. } if path.ends_with("second-fruit.conf"))
    );
}

#[test]
fn ordered_three_unit_sources_preserve_order_and_skip_nonmatching_middle() {
    let units = [
        ConfigSource::new(
            "one.conf",
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996001,phase:1,pass,log,msg:'one'\"\n",
        ),
        ConfigSource::new(
            "two.conf",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:996002,phase:1,pass,log,msg:'two'\"\n",
        ),
        ConfigSource::new(
            "three.conf",
            "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:996003,phase:1,deny,status:421,msg:'three'\"\n",
        ),
    ];
    let rules = Engine.load_method_sources(&units).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 996003
        }
    );
    let messages: Vec<_> = tx
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect();
    assert_eq!(messages, ["one", "three"]);
}
