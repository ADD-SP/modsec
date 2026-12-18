use modsec::{Engine, Outcome, Request, RuleEngineMode};

const SOURCE: &str = include_str!("../../../../verification/gaps/T1077-native-startup-fruit.conf");

#[test]
fn phase_one_ctl_applies_to_later_actions_and_phase_invocations() {
    let rules = Engine.load(SOURCE).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [82001, 82002, 82003, 82004, 82005]
    );
}

#[test]
fn repeated_and_interleaved_transactions_keep_the_shared_ruleset_unchanged() {
    let rules = Engine.load(SOURCE).unwrap();
    let mut switched = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    let baseline = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:107702,phase:1,deny,status:451\"\n").unwrap();
    let mut control = baseline.transaction(Request::new("GET"));
    assert_eq!(
        switched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        control.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 107702
        }
    );
    assert_eq!(switched.process_request_body().unwrap(), Outcome::Continue);
    let mut interleaved = rules.transaction(Request::with_uri(b"GET", b"/banana"));
    assert_eq!(
        interleaved.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        interleaved.process_request_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        interleaved.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(interleaved.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(
        interleaved
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [82001, 82005]
    );
    assert_eq!(
        switched
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [82001, 82002, 82003]
    );
    assert_eq!(control.process_request_body().unwrap(), Outcome::Continue);
    let mut repeated = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    assert_eq!(
        repeated.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(repeated.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        repeated.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(repeated.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(
        repeated
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [82001, 82002, 82003, 82004, 82005]
    );
}

#[test]
fn unsupported_rule_engine_ctl_values_remain_load_errors() {
    for value in ["Maybe", "Detection-Only", ""] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:107704,phase:1,pass,ctl:ruleEngine={value}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{value:?}");
    }
}

#[test]
fn rule_engine_ctl_on_and_off_are_supported_and_transaction_local() {
    for (value, mode) in [("On", RuleEngineMode::On), ("Off", RuleEngineMode::Off)] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:107704,phase:1,pass,ctl:ruleEngine={value}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.rule_engine_mode(), mode);
        let fresh = rules.transaction(Request::new("GET"));
        assert_eq!(fresh.rule_engine_mode(), RuleEngineMode::On);
    }
}

#[test]
fn rule_engine_ctl_in_sec_rule_changes_following_disruptive_delivery() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:107705,phase:1,pass,ctl:ruleEngine=DetectionOnly\"\n",
        "SecAction \"id:107706,phase:1,deny,status:451,msg:after\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut matched = rules.transaction(Request::new("GET"));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.rule_engine_mode(), RuleEngineMode::DetectionOnly);
    assert_eq!(matched.messages().last().unwrap().rule_id, 107706);
    let mut missed = rules.transaction(Request::new("POST"));
    assert_eq!(
        missed.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 107706
        }
    );
    assert_eq!(missed.rule_engine_mode(), RuleEngineMode::On);
}

#[test]
fn rule_engine_ctl_in_sec_rule_uses_current_detection_only_mode() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:107705,phase:1,deny,status:418,ctl:ruleEngine=DetectionOnly\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 107705);
}
