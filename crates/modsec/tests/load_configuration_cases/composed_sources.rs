use modsec::{ConfigSource, Engine, Header, Outcome, Request};

#[test]
fn ordinary_rules_use_ordered_composed_defaults_and_fresh_transactions() {
    let units = [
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
            concat!(
                "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:995001,msg:'header'\"\n",
                "SecAction \"id:995002,phase:1,pass,nolog,setvar:TX.fruit=Apple\"\n",
                "SecRule TX:fruit \"@streq apple\" \"id:995003,msg:'tx'\"\n",
                "SecRule REQUEST_HEADERS:X-Fruit \"@streq ApPlE\" \"id:995004,msg:'local reset',t:none\"\n",
            ),
        ),
    ];
    let rules = Engine.load_sources_composed(&units).unwrap();
    for _ in 0..2 {
        let headers = [Header {
            name: b"X-Fruit",
            value: b"ApPlE",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("header"))
        );
        assert!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("tx"))
        );
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("local reset"))
        );
    }
}

#[test]
fn ordinary_composition_preserves_order_repetition_origins_and_empty_units() {
    let units = [
        ConfigSource::new("empty.conf", ""),
        ConfigSource::new(
            "hex-a.conf",
            "SecDefaultAction \"phase:1,pass,log,t:hexEncode\"\n",
        ),
        ConfigSource::new(
            "hex-b.conf",
            "SecDefaultAction \"phase:1,pass,log,t:hexEncode\"\n",
        ),
        ConfigSource::new(
            "ordinary.conf",
            concat!(
                "SecRule REQUEST_HEADERS:X-Fruit \"@streq 363636393637\" \"id:995011,msg:'double header hex'\"\n",
                "SecRule REQUEST_HEADERS:X-Fruit \"@streq fig\" \"id:995012,msg:'local reset',t:none\"\n",
            ),
        ),
    ];
    let rules = Engine.load_sources_composed(&units).unwrap();
    for _ in 0..2 {
        let headers = [Header {
            name: b"X-Fruit",
            value: b"fig",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("double header hex"))
        );
        assert_eq!(
            tx.messages()
                .iter()
                .find(|m| m.message.as_deref() == Some("double header hex"))
                .unwrap()
                .rule_id,
            995011
        );
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("local reset"))
        );
    }

    let noncommuting = [
        ConfigSource::new(
            "first.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "second.conf",
            "SecDefaultAction \"phase:1,pass,log,t:uppercase\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq APPLE\" \"id:995013,msg:'ordered'\"\n",
        ),
    ];
    let rules = Engine.load_sources_composed(&noncommuting).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"Apple",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("ordered"))
    );
}

#[test]
fn ordinary_composition_keeps_combined_duplicate_and_unit_local_errors() {
    let joined = [ConfigSource::new(
        "joined.conf",
        concat!(
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
            "SecDefaultAction \"phase:1,pass,log,t:uppercase\"\n",
        ),
    )];
    assert!(Engine.load_sources_composed(&joined).is_err());
    let duplicate_in_unit = [ConfigSource::new(
        "one.conf",
        concat!(
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
            "SecDefaultAction \"phase:1,pass,log,t:uppercase\"\n",
        ),
    )];
    assert!(
        matches!(Engine.load_sources_composed(&duplicate_in_unit), Err(modsec::SourceError::RuleAt { path, .. }) if path.ends_with("one.conf"))
    );
    assert!(Engine.load_sources_composed(&[]).is_ok());
}

#[derive(Debug)]
struct RustOnly;
impl modsec::CustomTransformation for RustOnly {
    fn transform(&self, input: &[u8]) -> Result<Vec<u8>, modsec::TransformationError> {
        let mut output = b"rust:".to_vec();
        output.extend_from_slice(input);
        Ok(output)
    }
}

#[derive(Debug)]
struct FailingRustOnly;
impl modsec::CustomTransformation for FailingRustOnly {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, modsec::TransformationError> {
        Err(modsec::TransformationError(
            "configured fruit failure".into(),
        ))
    }
}

#[test]
fn composed_ordinary_load_uses_registered_rust_transformation() {
    let mut config = modsec::EngineConfig::new();
    config
        .transformations_mut()
        .register("rustOnly", RustOnly)
        .unwrap();
    let sources = [
        ConfigSource::new(
            "default.conf",
            "SecDefaultAction \"phase:1,pass,log,t:rustOnly\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq rust:fig\" \"id:995021,msg:'extension'\"\n",
        ),
    ];
    let rules = Engine
        .load_sources_composed_with_config(&sources, &config)
        .unwrap();
    assert!(Engine.load_sources_composed(&sources).is_err());
    let headers = [Header {
        name: b"X-Fruit",
        value: b"fig",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("extension"))
    );
}

#[test]
fn composed_inherited_provider_failure_remains_a_typed_runtime_error() {
    let mut config = modsec::EngineConfig::new();
    config
        .transformations_mut()
        .register("brokenFruit", FailingRustOnly)
        .unwrap();
    let sources = [
        ConfigSource::new(
            "default.conf",
            "SecDefaultAction \"phase:1,pass,log,t:brokenFruit\"\n",
        ),
        ConfigSource::new(
            "rule.conf",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:995024,msg:'failure'\"\n",
        ),
    ];
    let rules = Engine
        .load_sources_composed_with_config(&sources, &config)
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::Transformation(_))
    ));
}

#[test]
fn composed_defaults_resolve_other_builtins_and_are_loader_scoped() {
    let sources = [
        ConfigSource::new(
            "encoded.conf",
            "SecDefaultAction \"phase:1,pass,log,t:base64Encode\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Zmln\" \"id:995022,msg:'base64 inherited'\"\n",
        ),
    ];
    let rules = Engine.load_sources_composed(&sources).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"fig",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().any(|m| m.rule_id == 995022));

    // The ordinary loader does not inherit composed-source defaults.
    let ordinary = Engine
        .load_sources(&[ConfigSource::new(
            "rule.conf",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq Zmln\" \"id:995023,phase:1,pass,log,msg:'base64 inherited'\"\n",
        )])
        .unwrap();
    let mut tx = ordinary.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert!(!tx.messages().iter().any(|m| m.rule_id == 995022));

    let malformed = [ConfigSource::new(
        "bad-name.conf",
        "SecDefaultAction \"phase:1,pass,log,t:bad-name\"\n",
    )];
    let error = Engine.load_sources_composed(&malformed).unwrap_err();
    assert!(matches!(error, modsec::SourceError::RuleAt { path, source }
        if path.ends_with("bad-name.conf") && source.kind() == modsec::LoadErrorKind::Unsupported));
}

#[test]
fn composed_route_rejects_unsupported_default_and_keeps_origin() {
    let units = [
        ConfigSource::new(
            "ok.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new("bad.conf", "SecDefaultAction \"phase:2,deny,log\"\n"),
    ];
    let error = Engine.load_sources_composed(&units).unwrap_err();
    assert!(
        matches!(error, modsec::SourceError::RuleAt { path, .. } if path.ends_with("bad.conf"))
    );
}

#[test]
fn composed_default_accepts_physical_continuation_and_executes_all_transformations() {
    let sources = [
        ConfigSource::new(
            "continued.conf",
            "SecDefaultAction \"phase:1,pass,log,\\\n    t:lowercase,\\\n    t:trim\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:995080,msg:'continued default'\"\n",
        ),
    ];
    let rules = Engine.load_sources_composed(&sources).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b" Apple ",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("continued default"))
    );
}

#[test]
fn composed_default_continuation_does_not_cross_source_units_or_accept_unsupported_forms() {
    let sources = [
        ConfigSource::new("first.conf", "SecDefaultAction \\\n"),
        ConfigSource::new("second.conf", "\"phase:1,pass,log\"\n"),
    ];
    assert!(Engine.load_sources_composed(&sources).is_err());
    let unsupported = [ConfigSource::new(
        "unsupported.conf",
        "SecDefaultAction \"phase:2,deny,log,\\\n    t:lowercase\"\n",
    )];
    assert!(Engine.load_sources_composed(&unsupported).is_err());
}

#[test]
fn later_phase_defaults_compose_by_phase_and_preserve_order_and_reset() {
    let units = [
        ConfigSource::new(
            "p1.conf",
            "SecDefaultAction \"phase:1,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "p2a.conf",
            "SecDefaultAction \"phase:2,pass,log,t:lowercase\"\n",
        ),
        ConfigSource::new(
            "p2b.conf",
            "SecDefaultAction \"phase:2,pass,log,t:uppercase\"\n",
        ),
        ConfigSource::new(
            "rules.conf",
            concat!(
                "SecRule REQUEST_METHOD \"@streq pear\" \"id:995089,phase:1,msg:'phase one control'\"\n",
                "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:995090,phase:2,msg:'phase two'\"\n",
                "SecRule REQUEST_METHOD \"@streq PeAr\" \"id:995091,phase:2,msg:'reset',t:none\"\n",
            ),
        ),
    ];
    let rules = Engine.load_sources_composed(&units).unwrap();
    let mut tx = rules.transaction(Request::new("PeAr"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().any(|m| m.rule_id == 995089));
    tx.process_request_body().unwrap();
    assert!(tx.messages().iter().any(|m| m.rule_id == 995090));
    assert!(tx.messages().iter().any(|m| m.rule_id == 995091));
}

#[test]
fn one_unit_composes_distinct_phase_defaults_in_either_order_and_isolates_phases() {
    for (name, defaults) in [
        (
            "forward.conf",
            "SecDefaultAction \"phase:2,pass,log,t:lowercase\"\nSecDefaultAction \"phase:3,pass,log,t:uppercase\"\n",
        ),
        (
            "reverse.conf",
            "SecDefaultAction \"phase:3,pass,log,t:uppercase\"\nSecDefaultAction \"phase:2,pass,log,t:lowercase\"\n",
        ),
    ] {
        let source = format!(
            "{defaults}SecRule REQUEST_METHOD \"@streq CiTrOn\" \"id:995100,phase:1,pass,log,msg:'phase one'\"\nSecRule REQUEST_METHOD \"@streq citron\" \"id:995101,phase:2,pass,log,msg:'phase two'\"\nSecRule REQUEST_METHOD \"@streq CITRON\" \"id:995102,phase:3,pass,log,msg:'phase three'\"\n"
        );
        let rules = Engine
            .load_sources_composed(&[ConfigSource::new(name, &source)])
            .unwrap();
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::new("CiTrOn"));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [995100]
            );
            tx.process_request_body().unwrap();
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [995100, 995101]
            );
            tx.process_response_headers().unwrap();
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [995100, 995101, 995102]
            );
        }
    }
}

#[test]
fn native_t1985_physical_fixtures_match_across_composed_unit_boundaries() {
    const CONTINUED: &str = include_str!("../fixtures/t1985-defaults-continued.conf");
    const RULE: &str = include_str!("../fixtures/t1985-rule.conf");
    const FRESH: &str = include_str!("../fixtures/t1985-fresh.conf");
    const EXPLICIT: &str = include_str!("../fixtures/t1985-rule-explicit.conf");

    let composed = Engine
        .load_sources_composed(&[
            ConfigSource::new("defaults-continued.conf", CONTINUED),
            ConfigSource::new("rule.conf", RULE),
        ])
        .unwrap();
    for (method, expected) in [("PeAr", true), ("PlUm", false), ("pear", true)] {
        let mut tx = composed.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .any(|message| message.rule_id == 198501),
            expected,
            "method {method}"
        );
    }

    let fresh = Engine
        .load_sources_composed(&[
            ConfigSource::new("fresh.conf", FRESH),
            ConfigSource::new("rule.conf", RULE),
        ])
        .unwrap();
    let mut tx = fresh.transaction(Request::new("PeAr"));
    tx.process_request_headers().unwrap();
    assert!(
        !tx.messages()
            .iter()
            .any(|message| message.rule_id == 198501)
    );

    let explicit = Engine
        .load_sources_composed(&[ConfigSource::new("rule-explicit.conf", EXPLICIT)])
        .unwrap();
    let mut tx = explicit.transaction(Request::new("PeAr"));
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|message| message.rule_id == 198502)
    );

    assert!(
        Engine
            .load_sources_composed(&[
                ConfigSource::new("first-defaults.conf", CONTINUED),
                ConfigSource::new("second-defaults.conf", CONTINUED),
                ConfigSource::new("rule.conf", RULE),
            ])
            .is_ok()
    );
    let joined = format!("{CONTINUED}{CONTINUED}{RULE}");
    assert!(
        Engine
            .load_sources_composed(&[ConfigSource::new("combined-physical.conf", &joined)])
            .is_err()
    );
}

#[test]
fn composed_routes_reject_default_metadata_instead_of_dropping_it() {
    let sources = [
        ConfigSource::new(
            "first.conf",
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:995030,phase:1,pass,log,msg:'local label'\"\n",
        ),
        ConfigSource::new(
            "defaults.conf",
            "SecDefaultAction \"phase:1,pass,log,msg:'inherited label'\"\n",
        ),
        ConfigSource::new(
            "last.conf",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:995031\"\n",
        ),
    ];

    for result in [
        Engine.load_sources_composed(&sources),
        Engine.load_sources_composed_with_config(&sources, &modsec::EngineConfig::default()),
    ] {
        let error = result.expect_err("metadata must not be silently discarded");
        match error {
            modsec::SourceError::RuleAt { path, source } => {
                assert!(path.ends_with("defaults.conf"));
                assert_eq!(source.line(), 1);
                assert_eq!(source.kind(), modsec::LoadErrorKind::Unsupported);
            }
            other => panic!("expected source-attributed unsupported error, got {other:?}"),
        }
    }

    // The ordinary combined-stream loader continues to preserve default labels.
    let ordinary = Engine.load_sources(&sources).unwrap();
    let mut tx = ordinary.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|m| { m.rule_id == 995030 && m.message.as_deref() == Some("local label") })
    );
    assert!(
        tx.messages()
            .iter()
            .any(|m| { m.rule_id == 995031 && m.message.as_deref() == Some("inherited label") })
    );

    let joined = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:995030,phase:1,pass,log,msg:'local label'\"\n",
        "SecDefaultAction \"phase:1,pass,log,msg:'inherited label'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:995031\"\n",
    );
    let combined = Engine.load(joined).unwrap();
    let mut tx = combined.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|m| { m.rule_id == 995031 && m.message.as_deref() == Some("inherited label") })
    );
}
