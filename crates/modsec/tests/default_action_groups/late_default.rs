use modsec::{ConfigSource, Engine, Header, Outcome, Request};

const RULE: &str = "SecRule REQUEST_HEADERS:X-Fruit \"@streq kiwi\" \"id:986400,msg:'late'\"\n";
const DEFAULT: &str = "SecDefaultAction \"pass,log,t:lowercase\"\n";

#[test]
fn late_phase_one_default_applies_to_preceding_ordinary_rule() {
    let rules = Engine
        .load(&format!("SecRuleEngine On\n{RULE}{DEFAULT}"))
        .unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"KiWi",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("late"));
}

#[test]
fn late_default_is_available_across_composed_ordinary_units() {
    let rule_source = format!("SecRuleEngine On\n{RULE}");
    let units = [
        ConfigSource::new("rule.conf", &rule_source),
        ConfigSource::new("defaults.conf", DEFAULT),
    ];
    for rules in [
        Engine.load_sources(&units).unwrap(),
        Engine.load_sources_composed(&units).unwrap(),
    ] {
        let headers = [Header {
            name: b"X-Fruit",
            value: b"KiWi",
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("late"));
    }
}

#[test]
fn late_default_controls_preserve_matching_and_local_transform_precedence() {
    let source = format!(
        "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq kiwi\" \"id:986401,msg:'local',t:none\"\n{DEFAULT}"
    );
    let rules = Engine.load(&source).unwrap();
    let matching = [Header {
        name: b"X-Fruit",
        value: b"kiwi",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&matching));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("local"));

    let nonmatching = [Header {
        name: b"X-Fruit",
        value: b"plum",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&nonmatching));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
}

#[test]
fn an_omitted_rule_action_uses_native_builtin_defaults() {
    // The earlier rejection assertion was disproved by unmodified v3.0.17.
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq kiwi\" \"id:986402,msg:'late'\"\n")
        .unwrap();
    for fruit in [b"kiwi".as_slice(), b"plum", b"kiwi"] {
        let headers = [Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), usize::from(fruit == b"kiwi"));
        if let Some(message) = tx.messages().first() {
            assert_eq!(message.message.as_deref(), Some("late"));
        }
    }
}

#[test]
fn standalone_id_only_predicate_uses_default_phase_actions() {
    let source = "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,log\"\nSecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:986499\"\n";
    let rules = Engine.load(source).unwrap();
    let apple = [Header {
        name: b"X-Fruit",
        value: b"apple",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&apple));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);

    let pear = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&pear));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
}

#[test]
fn late_phase_one_transform_does_not_leak_to_explicit_phase_two() {
    let source = format!(
        "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq kiwi\" \"id:986404,phase:2,pass,log,msg:'phase two'\"\n{DEFAULT}"
    );
    let rules = Engine.load(&source).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"KiWi",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
}
