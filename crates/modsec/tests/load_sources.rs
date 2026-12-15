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
