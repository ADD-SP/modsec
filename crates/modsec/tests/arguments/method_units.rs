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

#[test]
fn reordering_and_repeated_labels_keep_input_order() {
    let a = ConfigSource::new(
        "same.conf",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996010,phase:1,pass,log,msg:'alpha'\"\n",
    );
    let b = ConfigSource::new(
        "same.conf",
        "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:996011,phase:1,pass,log,msg:'beta'\"\n",
    );
    for (units, expected) in [
        ([a.clone(), b.clone()], ["alpha", "beta"]),
        ([b, a], ["beta", "alpha"]),
    ] {
        let set = Engine.load_method_sources(&units).unwrap();
        let mut tx = set.transaction(Request::new("PEAR"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages: Vec<_> = tx
            .messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect();
        assert_eq!(messages, expected);
    }
}

#[test]
fn repeated_unit_names_do_not_hide_duplicate_id_diagnostic() {
    let error = Engine.load_method_sources(&[
        ConfigSource::new("duplicate.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996020,phase:1,pass\"\n"),
        ConfigSource::new("duplicate.conf", "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:996020,phase:1,pass\"\n"),
    ]).unwrap_err();
    assert!(matches!(error, SourceError::RuleAt { path, .. } if path.ends_with("duplicate.conf")));
}

#[test]
fn continuation_stops_at_each_unit_boundary_and_failed_candidate_is_atomic() {
    let set = Engine.load_method_sources(&[
        ConfigSource::new("a.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996030,phase:1,pass,log,msg:'first'\"\n"),
        ConfigSource::new("b.conf", "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:996031,phase:1,pass,log,msg:'middle'\"\n"),
        ConfigSource::new("c.conf", "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:996032,phase:1,pass,log,msg:'last'\"\n"),
    ]).unwrap();
    let mut live = set.transaction(Request::new("PEAR"));
    let error = Engine.load_method_sources(&[
        ConfigSource::new("valid.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996033,phase:1,pass\"\n"),
        ConfigSource::new("invalid.conf", "SecRequestBodyAccess Off\n"),
    ]).unwrap_err();
    assert!(matches!(error, SourceError::RuleAt { path, .. } if path.ends_with("invalid.conf")));
    assert_eq!(live.process_request_headers().unwrap(), Outcome::Continue);
    let messages: Vec<_> = live
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect();
    assert_eq!(messages, ["first", "last"]);
}

#[test]
fn one_phase_one_default_transforms_matching_methods_across_units() {
    let rules = Engine.load_method_sources(&[
        ConfigSource::new("before.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq pear\" \"id:996040,phase:1,pass,log,msg:'before'\"\n"),
        ConfigSource::new("defaults.conf", "SecDefaultAction \"phase:1,pass,log,t:lowercase,t:trim\"\n"),
        ConfigSource::new("after.conf", "SecRule REQUEST_METHOD \"@streq apple\" \"id:996041,phase:1,pass,log,msg:'after'\"\n"),
    ]).unwrap();
    let mut pear = rules.transaction(Request::new(" PEAR "));
    assert_eq!(pear.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        pear.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("before"))
    );

    let mut apple = rules.transaction(Request::new(" APPLE "));
    assert_eq!(apple.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        apple
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("after"))
    );

    let mut miss = rules.transaction(Request::new("PLUM"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
}

#[test]
fn composed_phase_defaults_preserve_unit_transform_order_and_t_none() {
    let units = [
        ConfigSource::new(
            "same.conf",
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq apple\" \"id:996050,phase:1,pass,log,msg:'inherited'\"\n",
        ),
        ConfigSource::new(
            "same.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "third.conf",
            "SecDefaultAction \"phase:1,pass,log,t:trim\"\n",
        ),
    ];
    let check = Engine.load_method_sources_composed(&units).unwrap();
    let mut check_tx = check.transaction(Request::new(" APPLE "));
    assert_eq!(
        check_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(
        check_tx
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("inherited"))
    );

    let mut tx = check.transaction(Request::new(" APPLE "));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        ["inherited"]
    );
}

#[test]
fn ordinary_sources_still_reject_duplicate_defaults_and_composed_units_are_reusable() {
    let units = [
        ConfigSource::new(
            "a.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new("b.conf", "SecDefaultAction \"phase:1,pass,log,t:trim\"\n"),
        ConfigSource::new(
            "c.conf",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:996052,phase:1,pass,log,msg:'fresh'\"\n",
        ),
    ];
    assert!(Engine.load_method_sources(&units).is_err());
    let rules = Engine.load_method_sources_composed(&units).unwrap();
    let mut tx = rules.transaction(Request::new(" APPLE "));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("fresh"))
    );
}

#[test]
fn composed_defaults_apply_hex_encode_in_unit_order_and_keep_t_none_reset() {
    let units = [
        ConfigSource::new(
            "fruit.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\nSecRule REQUEST_METHOD \"@streq 6170706c65\" \"id:996053,phase:1,pass,log,msg:'encoded fruit'\"\n",
        ),
        ConfigSource::new(
            "colour.conf",
            "SecDefaultAction \"phase:1,pass,log,t:hexEncode\"\n",
        ),
        ConfigSource::new(
            "reset.conf",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:996054,phase:1,pass,log,t:none,msg:'reset'\"\n",
        ),
    ];
    let rules = Engine.load_method_sources_composed(&units).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("APPLE"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages: Vec<_> = tx
            .messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect();
        assert_eq!(messages, ["encoded fruit", "reset"]);
    }
}

#[test]
fn composed_defaults_do_not_shift_rule_message_origin_lines() {
    let units = [
        ConfigSource::new("mode.conf", "SecRuleEngine On\n"),
        ConfigSource::new(
            "fruit.conf",
            "# source heading\nSecDefaultAction \"phase:1,pass,log,t:trim\"\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996060,phase:1,pass,log,msg:'fruit'\"\n",
        ),
    ];
    let rules = Engine.load_method_sources_composed(&units).unwrap();
    let mut tx = rules.transaction(Request::new(" PEAR "));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.message_contexts()[0].origin.as_ref().unwrap().path,
        std::path::Path::new("fruit.conf")
    );
    assert_eq!(tx.message_contexts()[0].origin.as_ref().unwrap().line, 3);
}

#[test]
fn composed_default_does_not_change_rules_before_its_declaration() {
    let units = [
        ConfigSource::new("mode.conf", "SecRuleEngine On\n"),
        ConfigSource::new(
            "fruit.conf",
            "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:996061,phase:1,pass,log,msg:'before'\"\nSecDefaultAction \"phase:1,pass,log,t:trim\"\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:996062,phase:1,pass,log,msg:'after'\"\n",
        ),
    ];
    let rules = Engine.load_method_sources_composed(&units).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let contexts = tx.message_contexts();
    assert_eq!(contexts.len(), 2);
    assert_eq!(contexts[0].origin.as_ref().unwrap().line, 1);
    assert_eq!(contexts[1].origin.as_ref().unwrap().line, 3);
}

#[test]
fn composed_default_message_origins_follow_each_source_unit_not_synthetic_order() {
    // Reusing a label must not collapse source identity: the same physical
    // line number in independently supplied units belongs to each rule.
    let units = [
        ConfigSource::new("mode.conf", "SecRuleEngine On\r\n"),
        ConfigSource::new(
            "fruit.conf",
            "# first unit\r\nSecDefaultAction \"phase:1,pass,log,t:trim\"\r\nSecRule REQUEST_METHOD \"@streq pear\" \"id:996071,phase:1,pass,log,msg:'first'\"\r\n",
        ),
        ConfigSource::new(
            "fruit.conf",
            "# second unit\r\nSecDefaultAction \"phase:1,pass,log,t:lowercase\"\r\nSecRule REQUEST_METHOD \"@streq pear\" \"id:996072,phase:1,pass,log,msg:'second'\"",
        ),
    ];
    let rules = Engine.load_method_sources_composed(&units).unwrap();
    let mut tx = rules.transaction(Request::new("PEAR"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let contexts = tx.message_contexts();
    assert_eq!(contexts.len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 996071);
    assert_eq!(tx.messages()[1].rule_id, 996072);
    for context in contexts {
        let origin = context.origin.as_ref().unwrap();
        assert_eq!(origin.path, std::path::Path::new("fruit.conf"));
        assert_eq!(origin.line, 3);
    }
}

#[test]
fn composed_defaults_preserve_noncommuting_and_repeated_transform_order() {
    let sources = [
        ConfigSource::new(
            "lower.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "upper.conf",
            "SecDefaultAction \"phase:1,pass,log,t:uppercase\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            concat!(
                "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:996055,phase:1,pass,log,msg:'lower then upper'\"\n",
                "SecRule REQUEST_METHOD \"@streq apple\" \"id:996056,phase:1,pass,log,msg:'upper then lower'\"\n",
            ),
        ),
    ];
    let rules = Engine.load_method_sources_composed(&sources).unwrap();
    let mut tx = rules.transaction(Request::new("Apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        ["lower then upper"]
    );

    let reversed = [
        ConfigSource::new(
            "upper.conf",
            "SecDefaultAction \"phase:1,pass,log,t:uppercase\"\n",
        ),
        ConfigSource::new(
            "lower.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:996058,phase:1,pass,log,msg:'upper then lower'\"\n",
        ),
    ];
    let rules = Engine.load_method_sources_composed(&reversed).unwrap();
    let mut tx = rules.transaction(Request::new("Apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        ["upper then lower"]
    );

    let twice = [
        ConfigSource::new(
            "hex-one.conf",
            "SecDefaultAction \"phase:1,pass,log,t:hexEncode\"\n",
        ),
        ConfigSource::new(
            "hex-two.conf",
            "SecDefaultAction \"phase:1,pass,log,t:hexEncode\"\n",
        ),
        ConfigSource::new(
            "hex-rules.conf",
            "SecRule REQUEST_METHOD \"@streq 363636393637\" \"id:996057,phase:1,pass,log,msg:'double hex'\"\n",
        ),
    ];
    let rules = Engine.load_method_sources_composed(&twice).unwrap();
    let mut tx = rules.transaction(Request::new("fig"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        ["double hex"]
    );
}

#[test]
fn unsupported_or_duplicate_candidate_defaults_keep_source_typed_diagnostics() {
    for sources in [
        vec![ConfigSource::new(
            "unsupported.conf",
            r#"SecDefaultAction "phase:1,deny,t:lowercase""#,
        )],
        vec![
            ConfigSource::new(
                "first.conf",
                r#"SecDefaultAction "phase:1,pass,log,t:lowercase""#,
            ),
            ConfigSource::new(
                "second.conf",
                r#"SecDefaultAction "phase:1,pass,log,t:trim""#,
            ),
        ],
    ] {
        let error = Engine.load_method_sources(&sources).unwrap_err();
        assert!(
            matches!(error, SourceError::RuleAt { source, .. } if source.kind() == modsec::LoadErrorKind::Unsupported)
        );
    }
}

#[test]
fn named_query_text_units_match_trimmed_lowercase_values_in_order() {
    let rules = Engine
        .load_method_sources(&[
            ConfigSource::new(
                "mode.conf",
                include_str!("../../../../verification/argument-text-units/mode.conf"),
            ),
            ConfigSource::new(
                "pear.conf",
                include_str!("../../../../verification/argument-text-units/pear.conf"),
            ),
            ConfigSource::new(
                "miss.conf",
                include_str!("../../../../verification/argument-text-units/miss.conf"),
            ),
        ])
        .unwrap();
    let mut hit = rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=%20PEAR%20"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        hit.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("pear-hit"))
    );
    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=plum"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());

    let ordered = Engine.load_method_sources(&[
        ConfigSource::new("a.conf", "SecRuleEngine On\nSecRule ARGS_GET:fruit \"@streq pear\" \"id:996042,phase:1,t:trim,t:lowercase,deny,status:423,msg:'first'\"\n"),
        ConfigSource::new("same.conf", "SecRule ARGS_GET:fruit \"@streq pear\" \"id:996043,phase:1,t:trim,t:lowercase,deny,status:424,msg:'second'\"\n"),
    ]).unwrap();
    let mut tx = ordered.transaction(Request::with_uri(b"GET", b"/?fruit=PEAR"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 423,
            rule_id: 996042
        }
    );
}
