use modsec::{ConfigSource, Engine, Outcome, Request, SourceError};

fn check_order(reverse: bool) {
    let a = ConfigSource::new(
        "fruit-a.conf",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:88001,phase:1,deny,status:418,msg:'fuji'\"\n",
    );
    let b = ConfigSource::new(
        "fruit-b.conf",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:88002,phase:1,deny,status:419,msg:'pear'\"\n",
    );
    let sources = if reverse { vec![b, a] } else { vec![a, b] };
    let rules = Engine.load_sources(&sources).unwrap();
    for (method, expected) in [("POST", 418), ("PUT", 419)] {
        let mut tx = rules.transaction(Request::new(method));
        assert!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { status, .. } if status == expected)
        );
    }
}

#[test]
fn both_orders_compile_and_fire_rules_from_each_labeled_source() {
    check_order(false);
    check_order(true);
}

#[test]
fn rule_message_provenance_survives_ordered_sources() {
    let rules = Engine.load_sources(&[
        ConfigSource::new("fruit-early.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:88011,phase:1,deny,status:418,msg:'early fruit'\"\n"),
        ConfigSource::new("fruit-late.conf", "SecRule REQUEST_METHOD \"@streq PUT\" \"id:88012,phase:1,deny,status:419,msg:'late fruit'\"\n"),
    ]).unwrap();
    for (method, message) in [("POST", "early fruit"), ("PUT", "late fruit")] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().iter().any(|record| {
            record
                .message
                .as_deref()
                .is_some_and(|text| text.contains(message))
        }));
    }
}

#[test]
fn source_specific_parse_error_and_duplicate_id_are_reported() {
    let err = Engine
        .load_sources(&[
            ConfigSource::new("good.conf", "SecRuleEngine On\n"),
            ConfigSource::new("broken.conf", "NotASecDirective value\n"),
        ])
        .unwrap_err();
    match err {
        SourceError::RuleAt { path, .. } => assert_eq!(path.to_string_lossy(), "broken.conf"),
        other => panic!("unexpected error: {other}"),
    }
    let rule = |path| {
        ConfigSource::new(
            path,
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:88003,phase:1,pass,nolog\"\n",
        )
    };
    assert!(
        Engine
            .load_sources(&[
                ConfigSource::new("a.conf", "SecRuleEngine On\n"),
                rule("a.conf"),
                rule("b.conf")
            ])
            .is_err()
    );
}

#[test]
fn earlier_and_middle_source_errors_keep_their_own_path() {
    for sources in [
        vec![
            ConfigSource::new("early.conf", "NotASecDirective value\n"),
            ConfigSource::new("later.conf", "SecRuleEngine On\n"),
        ],
        vec![
            ConfigSource::new("first.conf", "SecRuleEngine On\n"),
            ConfigSource::new("middle.conf", "SecRequestBodyLimit nope\n"),
            ConfigSource::new("last.conf", "SecRequestBodyLimit 10\n"),
        ],
    ] {
        let error = Engine.load_sources(&sources).unwrap_err();
        let expected = if sources.len() == 2 {
            "early.conf"
        } else {
            "middle.conf"
        };
        assert!(
            matches!(error, SourceError::RuleAt { ref path, .. } if path.to_string_lossy() == expected),
            "{error}"
        );
    }
}

#[test]
fn source_local_typed_lines_match_the_labeled_physical_source() {
    use modsec::{EngineConfig, LoadErrorKind};
    use std::error::Error;

    let bad = ConfigSource::new(
        "third-fruit.conf",
        "\n# comment\nSecRequestBodyLimit nope\n",
    );
    let units = [
        ConfigSource::new("first-fruit.conf", "SecRuleEngine On\n"),
        ConfigSource::new("empty-fruit.conf", ""),
        bad,
    ];
    for error in [
        Engine
            .load_sources_with_config(&units, &EngineConfig::default())
            .unwrap_err(),
        Engine
            .load_sources_with_config_and_phrase_receipts(&units, &EngineConfig::default())
            .unwrap_err(),
    ] {
        let SourceError::RuleAt { path, source } = error else {
            panic!("expected source-labeled error")
        };
        assert_eq!(path.to_string_lossy(), "third-fruit.conf");
        assert_eq!(source.line(), 3);
        assert_eq!(source.kind(), LoadErrorKind::Configuration);
        if let Some(range) = source.diagnostic_range() {
            assert_eq!(range.start.line, 3);
        }
        assert!(Error::source(&source).is_none());
    }

    let parse = Engine
        .load_sources(&[
            ConfigSource::new("good-fruit.conf", "SecRuleEngine On\n"),
            ConfigSource::new("parse-fruit.conf", "# note\n\nNotASecDirective value\n"),
        ])
        .unwrap_err();
    let SourceError::RuleAt { path, source } = parse else {
        panic!("expected parse error")
    };
    assert_eq!(path.to_string_lossy(), "parse-fruit.conf");
    assert_eq!(source.line(), 3);
    assert_eq!(source.kind(), LoadErrorKind::Syntax);
}

#[test]
fn empty_source_has_no_fabricated_origin_for_later_error() {
    assert!(Engine.load_sources(&[]).is_ok());
    let error = Engine
        .load_sources(&[
            ConfigSource::new("empty.conf", ""),
            ConfigSource::new("bad.conf", "NotASecDirective value\n"),
        ])
        .unwrap_err();
    assert!(
        matches!(error, SourceError::RuleAt { path, .. } if path.to_string_lossy() == "bad.conf")
    );
}

#[test]
fn combined_setting_control_is_one_compilation_not_repeated_load() {
    let source = [
        ConfigSource::new("on.conf", "SecRuleEngine On\n"),
        ConfigSource::new(
            "rule.conf",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:88004,phase:1,deny,status:418\"\n",
        ),
        ConfigSource::new("off.conf", "SecRuleEngine Off\n"),
    ];
    let rules = Engine.load_sources(&source).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn memory_roots_expand_same_child_spelling_from_each_explicit_base_in_order() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let dir = std::env::temp_dir().join(format!(
        "modsec-memory-roots-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::create_dir_all(dir.join("b")).unwrap();
    fs::write(dir.join("a/fruit.conf"), "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:88101,phase:1,deny,status:418,msg:'apple'\"\n").unwrap();
    fs::write(
        dir.join("b/fruit.conf"),
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:88102,phase:1,deny,status:419,msg:'pear'\"\n",
    )
    .unwrap();
    let roots = vec![
        ("Include fruit.conf\n", dir.join("a/root.conf")),
        ("Include fruit.conf\n", dir.join("b/root.conf")),
    ];
    let rules = Engine.load_with_sources_and_includes(&roots).unwrap();
    for (method, status, label) in [("POST", 418, "apple"), ("PUT", 419, "pear")] {
        let mut tx = rules.transaction(Request::new(method));
        assert!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { status: got, .. } if got == status)
        );
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref().is_some_and(|s| s.contains(label)))
        );
    }
    let reversed = vec![roots[1].clone(), roots[0].clone()];
    assert!(Engine.load_with_sources_and_includes(&reversed).is_ok());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn memory_root_include_empty_single_missing_invalid_and_origin_controls() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let dir = std::env::temp_dir().join(format!(
        "modsec-memory-root-controls-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let roots: Vec<(&str, std::path::PathBuf)> = Vec::new();
    assert!(Engine.load_with_sources_and_includes(&roots).is_ok());
    let one = [("SecRuleEngine On\n", dir.join("single.conf"))];
    assert!(Engine.load_with_sources_and_includes(&one).is_ok());

    let missing = [("Include missing.conf\n", dir.join("root.conf"))];
    assert!(
        matches!(Engine.load_with_sources_and_includes(&missing), Err(SourceError::Io { ref path, .. }) if path.ends_with("missing.conf"))
    );
    fs::write(dir.join("invalid.conf"), "NotASecDirective value\n").unwrap();
    let invalid = [("Include invalid.conf\n", dir.join("root.conf"))];
    assert!(
        matches!(Engine.load_with_sources_and_includes(&invalid), Err(SourceError::RuleAt { ref path, .. }) if path.ends_with("invalid.conf"))
    );
    let bad_root = [("NotASecDirective value\n", dir.join("typed-root.conf"))];
    assert!(
        matches!(Engine.load_with_sources_and_includes(&bad_root), Err(SourceError::RuleAt { ref path, .. }) if path.ends_with("typed-root.conf"))
    );
    fs::remove_dir_all(dir).unwrap();
}

#[derive(Debug)]
struct ExactFruit;
impl modsec::Operator for ExactFruit {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, modsec::OperatorError> {
        Ok(value == parameter)
    }
}

#[test]
fn configured_operator_is_used_for_rules_from_multiple_memory_roots() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let dir = std::env::temp_dir().join(format!(
        "modsec-memory-configured-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("rule.conf"), "SecRule REQUEST_METHOD \"@fruit_eq POST\" \"id:88111,phase:1,deny,status:422,msg:'custom fruit'\"\n").unwrap();
    let roots = [
        ("Include rule.conf\n", dir.join("one.conf")),
        ("SecRuleEngine On\n", dir.join("two.conf")),
    ];
    let mut config = modsec::EngineConfig::new();
    config
        .operators_mut()
        .register("fruit_eq", ExactFruit)
        .unwrap();
    let rules = Engine
        .load_with_sources_and_includes_and_config(&roots, &config)
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 422,
            rule_id: 88111
        }
    );
    assert!(tx.messages().iter().any(|m| {
        m.message
            .as_deref()
            .is_some_and(|s| s.contains("custom fruit"))
    }));

    let absent = modsec::EngineConfig::new();
    assert!(
        Engine
            .load_with_sources_and_includes_and_config(&roots, &absent)
            .is_err()
    );
    fs::remove_dir_all(dir).unwrap();
}
