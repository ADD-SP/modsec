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
