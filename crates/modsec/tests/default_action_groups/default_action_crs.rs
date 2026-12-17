//! Optional checks against the pinned OWASP CRS checkout in §A.

use modsec::defaults;

#[test]
fn split_phase_default_loads_and_applies_transforms_with_reset_control() {
    use modsec::{Engine, Header, Request};

    // Exact original four-line fixture from the independent #621 comparison.
    let original = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:71101,phase:1,pass,log,msg:'late-default-match'\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq APPLE\" \"id:71102,phase:1,pass,log,t:none,msg:'explicit-reset'\"\n",
        "SecDefaultAction phase:1 \"pass,log,t:lowercase\"\n",
    );
    let rules = Engine.load(original).unwrap();
    for (fruit, expected) in [
        (b"aPpLe".as_slice(), &[71101][..]),
        (b"pear", &[][..]),
        (b"APPLE", &[71101, 71102][..]),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        assert_eq!(ids, expected, "fruit={}", String::from_utf8_lossy(fruit));
    }

    // Minimized positive case; the quoted whole-list spelling remains supported.
    let minimized = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:71103,phase:1,pass,log\"\n",
            "SecDefaultAction phase:1 \"pass,log,t:lowercase\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"aPpLe",
    }];
    let mut tx = minimized.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);

    for invalid in [
        "SecDefaultAction phase:1 pass,log\n",
        "SecDefaultAction phase:bogus \"pass,log\"\n",
        "SecDefaultAction phase:1 \"pass,not-an-action\"\n",
    ] {
        let source = format!("SecRuleEngine On\n{invalid}");
        assert!(Engine.load(&source).is_err(), "accepted {invalid:?}");
    }
}

/// Verify each original SecDefaultAction directive in the pinned setup file.
///
/// Run with `cargo test -p modsec --test default_action_crs -- --ignored`.
#[test]
#[ignore = "requires the pinned §A CRS checkout"]
fn lowers_unmodified_crs_default_action_lines() {
    let setup = std::fs::read_to_string("/opt/owasp-crs-4.31.0/crs-setup.conf.example")
        .expect("pinned CRS setup file");
    let mut found = 0;
    for line in setup
        .lines()
        .filter(|line| line.starts_with("SecDefaultAction "))
    {
        let body = line.strip_prefix("SecDefaultAction ").unwrap();
        let lowered = defaults::lower(body)
            .unwrap_or_else(|error| panic!("failed to lower unchanged CRS line `{line}`: {error}"));
        assert_eq!(lowered.phase as u8, (found + 1) as u8);
        assert_eq!(lowered.disruptive, defaults::DisruptiveAction::Pass);
        assert!(lowered.log);
        assert!(lowered.audit_log);
        assert!(lowered.transformations.is_empty());
        found += 1;
    }
    assert_eq!(found, 5, "expected all five CRS defaults");
}

/// Phase 2 rules are not executed by the current engine, but their real CRS
/// default is semantically lowered and rule-level disruptive overrides apply.
#[test]
fn phase_two_crs_default_inheritance_is_component_semantics() {
    let default = defaults::lower(r#""phase:2,log,auditlog,pass""#).unwrap();
    assert_eq!(default.phase, defaults::Phase::RequestBody);
    let inherited = defaults::inherit(&default, "id:1").unwrap();
    assert_eq!(inherited.disruptive, defaults::DisruptiveAction::Pass);
    assert!(inherited.log && inherited.audit_log);

    let explicit = defaults::inherit(&default, "id:2,deny,nolog").unwrap();
    assert_eq!(explicit.disruptive, defaults::DisruptiveAction::Deny);
    assert!(!explicit.log);
    assert!(explicit.audit_log);
}

#[test]
fn late_phase_two_default_admits_ordinary_rules_without_phase_two_transforms() {
    use modsec::{Engine, Header, Request};

    // A phase-2 default declared after the rule contributes its ordinary
    // pass/log actions to loading, but its transform must not be applied to
    // this implicit phase-1 rule.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq kiwi\" \"id:71901\"\n",
            "SecDefaultAction phase:2 \"pass,log,t:lowercase\"\n",
        ))
        .unwrap();
    for (fruit, expected) in [(b"kiwi".as_slice(), 1), (b"KIWI", 0), (b"pear", 0)] {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), expected, "fruit={fruit:?}");
    }
}

#[test]
fn late_phase_two_default_ordinary_controls_preserve_precedence_and_scope() {
    use modsec::{ConfigSource, Engine, Header, Request};

    let base = "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pomelo\" \"id:71911,msg:'late-pomelo'\"\n";
    let late = format!("{base}SecDefaultAction \"phase:2,pass,log,t:lowercase\"\n");
    let early = format!(
        "SecRuleEngine On\nSecDefaultAction \"phase:2,pass,log,t:lowercase\"\n{}",
        &base["SecRuleEngine On\n".len()..]
    );
    let rules = Engine.load(&late).unwrap();
    let early_rules = Engine.load(&early).unwrap();
    for (fruit, expected) in [
        (b"pomelo".as_slice(), true),
        (b"pOmElO", false),
        (b"apricot", false),
        (b"POMELO", false),
    ] {
        for rules in [&rules, &early_rules] {
            let headers = [Header {
                name: b"X-Fruit",
                value: fruit,
            }];
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages().iter().any(|m| m.rule_id == 71911),
                expected,
                "{fruit:?}"
            );
            if expected {
                assert_eq!(tx.messages()[0].message.as_deref(), Some("late-pomelo"));
            }
        }
    }

    assert!(
        Engine.load(base).is_ok(),
        "metadata-only rules use native built-in defaults without a declaration"
    );

    // The deliberately restricted method-unit loader remains restricted; this
    // engine behavior does not silently broaden its accepted grammar.
    assert!(
        Engine
            .load_method_sources(&[
                ConfigSource::new("rule.conf", base),
                ConfigSource::new("default.conf", "SecDefaultAction \"phase:2,pass,log\"\n"),
            ])
            .is_err()
    );
}

#[test]
fn late_phase_two_default_respects_phase_one_default_and_local_actions() {
    use modsec::{Engine, Header, Request};

    let source = concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction phase:1 \"pass,log,t:lowercase\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq lime\" \"id:71921\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq plum\" \"id:71922,pass,log\"\n",
        "SecDefaultAction phase:2 \"pass,log,t:lowercase\"\n",
    );
    let rules = Engine.load(source).unwrap();
    for (fruit, expected) in [(b"LIME".as_slice(), [71921]), (b"plum", [71922])] {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn joined_ordinary_load_accepts_late_default_but_method_sources_stay_scoped() {
    use modsec::{ConfigSource, Engine};

    let rule = "SecRule REQUEST_HEADERS:X-Fruit \"@streq mango\" \"id:71931\"\n";
    let default = "SecDefaultAction \"phase:2,pass,log\"\n";
    let joined = format!("SecRuleEngine On\n{rule}{default}");
    assert!(Engine.load(&joined).is_ok());
    assert!(
        Engine
            .load_method_sources(&[
                ConfigSource::new("rule.conf", rule),
                ConfigSource::new("default.conf", default)
            ])
            .is_err()
    );
}

#[test]
fn phase_metadata_order_and_rule_message_are_ordinary() {
    use modsec::{Engine, Request};

    // Multiple phase actions in one declaration are not duplicate default
    // directives: the last phase selects the slot, as in the native parser.
    let phase_one = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:2,phase:1,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7008,msg:'fruit apple'\"\n",
        ))
        .unwrap();
    let mut tx = phase_one.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit apple"));

    let phase_two = defaults::lower(r#""phase:1,phase:2,pass""#).unwrap();
    assert_eq!(phase_two.phase, defaults::Phase::RequestBody);
    assert!(defaults::lower(r#""phase:bogus,pass""#).is_err());
}

#[test]
fn native_named_phase_spellings_use_measured_schedule_boundaries() {
    use modsec::{Engine, Request};

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7096,phase:ReQuEsT,pass,log,msg:'fruit request'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7096]
    );

    for (kind, source) in [
        (
            "rule",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7097,phase:request_body,pass\"\n",
        ),
        (
            "default",
            "SecDefaultAction \"phase:REQUEST_BODY,pass\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7098,pass\"\n",
        ),
    ] {
        assert!(
            Engine.load(&format!("SecRuleEngine On\n{source}")).is_err(),
            "{kind}"
        );
    }
}

#[test]
fn phase_defaults_do_not_schedule_rules_without_an_explicit_phase() {
    use modsec::{Engine, Request};

    for (metadata, expected_phase, rule_phase) in [
        ("phase:1,phase:1", "headers", "phase:1"),
        ("phase:1,phase:2", "body", "phase:2"),
    ] {
        let rules = Engine
            .load(&format!(
            "SecRuleEngine On\nSecDefaultAction \"{metadata},pass\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7019,{rule_phase},msg:'fruit apple'\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        if expected_phase == "headers" {
            tx.process_request_headers().unwrap();
        } else {
            tx.process_request_headers().unwrap();
            tx.process_request_body().unwrap();
        }
        assert_eq!(tx.messages().len(), 1, "{metadata}");
        assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit apple"));
    }
}

#[test]
fn engine_compiles_phase_one_default_and_rule_overrides() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,deny,status:401,log\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7001\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:7002,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:7003,deny,status:418,nolog\"\n",
        ))
        .unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    let mut put = rules.transaction(Request::new("PUT"));
    assert_eq!(put.process_request_headers().unwrap(), Outcome::Continue);
    let mut patch = rules.transaction(Request::new("PATCH"));
    assert_eq!(
        patch.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 7003
        }
    );
}

#[test]
fn validator_match_without_block_does_not_inherit_deny() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,deny,status:409,log\"\n",
            "SecRule REQUEST_METHOD \"@validateByteRange 65-90\" \"id:7041\"\n",
        ))
        .unwrap();
    let mut matching = rules.transaction(Request::new("post"));
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matching.messages().len(), 1);

    let mut non_matching = rules.transaction(Request::new("POST"));
    assert_eq!(
        non_matching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(non_matching.messages().is_empty());
}

#[test]
fn default_logging_is_inherited_and_explicit_rule_action_overrides_it() {
    use modsec::{Engine, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7011,msg:'hidden'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7012,log,msg:'visible'\"\n",
        ))
        .unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert!(get.messages().is_empty());
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(post.messages().len(), 1);
    assert_eq!(post.messages()[0].message.as_deref(), Some("visible"));
}

#[test]
fn executable_compiler_rejects_block_default_without_silent_loss() {
    use modsec::Engine;
    for rule_actions in ["id:7021", "id:7022,msg:'present'"] {
        let config = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,block\"\nSecRule REQUEST_METHOD \"@streq POST\" \"{rule_actions}\"\n"
        );
        let error = Engine.load(&config).unwrap_err();
        assert!(error.to_string().contains("block"));
    }
}

#[test]
fn crs_audit_default_and_rule_block_are_effective_decisions() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,log,auditlog,pass\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7031,msg:'inherited'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7032,block,status:418,noauditlog,msg:'blocked'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:7033,deny,noauditlog\"\n",
    )).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(get.messages()[0].audit_logging, Some(true));
    assert_eq!(get.messages()[0].message.as_deref(), Some("inherited"));

    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert!(post.messages().is_empty());

    let mut put = rules.transaction(Request::new("PUT"));
    assert_eq!(
        put.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7033
        }
    );
    assert!(put.messages().is_empty());
}

#[test]
fn default_deny_is_not_implicit_for_matching_rule_but_explicit_block_uses_it() {
    use modsec::{Engine, Outcome, Request};

    for (actions, expected) in [
        ("id:7042", Outcome::Continue),
        (
            "id:7043,block",
            Outcome::Deny {
                status: 418,
                rule_id: 7043,
            },
        ),
    ] {
        let config = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,deny,status:418,log\"\nSecRule REQUEST_METHOD \"@streq POST\" \"{actions}\"\n"
        );
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(tx.process_request_headers().unwrap(), expected, "{actions}");
        assert_eq!(tx.messages().len(), 1, "{actions}");
    }
}

#[test]
fn earlier_explicit_phase_ordinary_rule_uses_implicit_action_and_later_tags() {
    use modsec::{Engine, Request};

    for default in ["", "SecDefaultAction \"phase:1,pass,tag:'fruit:apple'\"\n"] {
        let config = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7410,phase:1,msg:'early plum',tag:'fruit:pear'\"\n{default}"
        );
        let rules = Engine.load(&config).unwrap();
        for (method, should_log) in [("GET", true), ("POST", false), ("GET", true)] {
            let mut tx = rules.transaction(Request::new(method));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.messages().len(), usize::from(should_log));
            if should_log {
                let message = &tx.messages()[0];
                assert_eq!(message.rule_id, 7410);
                assert_eq!(message.message.as_deref(), Some("early plum"));
                assert_eq!(
                    message.tags,
                    if default.is_empty() {
                        vec!["fruit:pear".to_owned()]
                    } else {
                        vec!["fruit:apple".to_owned(), "fruit:pear".to_owned()]
                    }
                );
            }
        }
    }
}

#[test]
fn block_uses_inherited_disruptive_default_but_explicit_action_overrides() {
    use modsec::{Engine, Outcome, Request};
    for (default, expected) in [("pass", false), ("deny", true)] {
        let config = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,{default}\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:7040,block\"\n"
        );
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        let result = tx.process_request_headers().unwrap();
        assert_eq!(
            matches!(result, Outcome::Deny { .. }),
            expected,
            "default {default}"
        );
    }
    for (ordering, expected) in [
        ("block,deny", true),
        ("deny,block", true),
        ("block,pass", false),
    ] {
        let config = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,pass\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:7041,{ordering}\"\n"
        );
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        let result = tx.process_request_headers().unwrap();
        assert_eq!(
            matches!(result, Outcome::Deny { .. }),
            expected,
            "actions {ordering}"
        );
    }
}

#[test]
fn each_rule_inherits_the_default_for_its_explicit_phase() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,deny,status:401,nolog\"\n",
            "SecDefaultAction \"phase:2,deny,status:418,log\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7091,phase:2,block,msg:'phase two'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 7091
        }
    );
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("phase two"));
}

#[test]
fn duplicate_default_for_same_phase_is_rejected() {
    use modsec::Engine;
    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:2,deny,status:401,nolog\"\n",
            "SecDefaultAction \"phase:2,deny,status:419,log\"\n",
        ))
        .unwrap_err();
    assert!(error.to_string().contains("once per phase"));
}

#[test]
fn omitted_and_repeated_default_phases_resolve_like_v3() {
    use modsec::{Engine, Outcome, Request};

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"deny,status:418\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7093,block\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 7093
        }
    );

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,phase:2,deny,status:419\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7094,phase:2,block\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 7094
        }
    );
}

#[test]
fn explicit_block_without_default_action_does_not_intervene() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7095,phase:1,block,status:409\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].rule_id, 7095);
}

/// Compile the entire unchanged setup file through the public engine API.
#[test]
#[ignore = "requires the pinned §A CRS checkout"]
fn public_engine_loads_unmodified_setup_without_trimming() {
    let setup = std::fs::read_to_string("/opt/owasp-crs-4.31.0/crs-setup.conf.example")
        .expect("pinned CRS setup file");
    modsec::Engine
        .load(&setup)
        .expect("unmodified CRS setup should compile through Engine");
}

#[test]
fn explicit_response_phase_defaults_and_implicit_phase_schedule_separately() {
    use modsec::{Engine, Header, Request};

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess On\n",
            "SecResponseBodyMimeType text/plain\n",
            "SecDefaultAction \"phase:RESPONSE,pass,log,msg:'fruit default'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7099,phase:RESPONSE,pass,log,msg:'fruit response'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7100,phase:4,pass,log,msg:'fruit numeric response'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7101\"\n",
        ))
        .unwrap();
    let response_headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let response_body = b"ordinary fruit body";
    let request = Request::new("GET")
        .with_response_headers(&response_headers)
        .with_response_body(response_body);
    let mut tx = rules.transaction(request);
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7101]
    );
    tx.process_response_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7101, 7099, 7100]
    );
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit default"));
}

#[test]
fn named_defaults_schedule_implicit_rules_at_headers_and_match_explicit_phases() {
    use modsec::{Engine, Header, Request};

    // Contrasting declarations prove metadata selection, while the implicit
    // rule's first message proves defaults do not change its schedule.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess On\n",
            "SecResponseBodyMimeType text/plain\n",
            "SecDefaultAction \"phase:REQUEST,pass,log,msg:'fruit request default'\"\n",
            "SecDefaultAction \"phase:RESPONSE,pass,log,msg:'fruit response default'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7110\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7111,phase:RESPONSE\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7112,phase:4\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_body(b"ordinary fruit body"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7110]
    );
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("fruit response default")
    );
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7110, 7111, 7112]
    );
    assert_eq!(
        tx.messages()[1].message.as_deref(),
        Some("fruit response default")
    );
    assert_eq!(
        tx.messages()[2].message.as_deref(),
        Some("fruit response default")
    );
}

#[test]
fn default_action_retains_its_original_public_struct_literal_shape() {
    let action = defaults::DefaultAction {
        phase: defaults::Phase::RequestHeaders,
        transformations: Vec::new(),
        disruptive: defaults::DisruptiveAction::Pass,
        log: true,
        audit_log: false,
        audit_log_explicit: false,
        status: 403,
    };
    assert_eq!(action, defaults::lower(r#""phase:1,pass""#).unwrap());
}

#[test]
fn literal_default_logdata_inherits_only_for_matching_logged_rules() {
    use modsec::{Engine, Request};

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7101,phase:1,pass,log,msg:'early apple'\"\n",
        "SecDefaultAction \"phase:1,pass,logdata:'default pear'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7102,phase:1,pass,log,msg:'own apple'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7103,phase:1,pass,log,msg:'own apple',logdata:'own plum'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7104,phase:1,pass,log,msg:'own apple'\"\n",
        "SecDefaultAction \"phase:2,pass,logdata:'body pear'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7105,phase:2,pass,log,msg:'body apple'\"\n",
    )).unwrap();

    let no_default = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7100,phase:1,pass,log,msg:'no default apple'\"\n",
    )).unwrap();
    let mut no_default_tx = no_default.transaction(Request::new("GET"));
    no_default_tx.process_request_headers().unwrap();
    assert_eq!(no_default_tx.messages().len(), 1);
    assert_eq!(no_default_tx.messages()[0].logdata, None);

    for method in ["GET", "PUT", "GET"] {
        let mut tx = rules.transaction(Request::new(method).with_request_body(b"fruit"));
        tx.process_request_headers().unwrap();
        let messages = tx.messages();
        if method == "PUT" {
            assert!(messages.is_empty());
            continue;
        }
        assert_eq!(
            messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [7101, 7102, 7103]
        );
        assert_eq!(messages[0].message.as_deref(), Some("early apple"));
        assert_eq!(messages[0].logdata.as_deref(), Some("default pear"));
        assert_eq!(messages[1].logdata.as_deref(), Some("default pear"));
        assert_eq!(messages[2].logdata.as_deref(), Some("own plum"));
        assert!(messages.iter().all(|m| m.rule_id != 7105));
        tx.process_request_body().unwrap();
        let body_rule = tx.messages().last().unwrap();
        assert_eq!(body_rule.rule_id, 7105);
        assert_eq!(body_rule.logdata.as_deref(), Some("body pear"));
    }
}
