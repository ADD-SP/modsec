use modsec::{Engine, LoadErrorKind, Outcome, Request, RuleEngineMode};

fn phases(tx: &mut modsec::Transaction<'_, '_>) -> Vec<Outcome> {
    vec![
        tx.process_request_headers().unwrap(),
        tx.process_request_body().unwrap(),
        tx.process_response_headers().unwrap(),
        tx.process_response_body().unwrap(),
        tx.process_logging().unwrap(),
    ]
}

#[test]
fn rule_engine_controls_dispatch_for_rules_and_actions_and_are_transaction_local() {
    for kind in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
        for (initial, initial_mode) in [
            ("On", RuleEngineMode::On),
            ("DetectionOnly", RuleEngineMode::DetectionOnly),
            ("Off", RuleEngineMode::Off),
        ] {
            for (mode, expected_mode) in [
                ("On", RuleEngineMode::On),
                ("Off", RuleEngineMode::Off),
                ("DetectionOnly", RuleEngineMode::DetectionOnly),
            ] {
                let source = format!(
                    "SecRuleEngine {initial}\n{kind} \"id:101,phase:1,pass,ctl:ruleEngine={mode},msg:first\"\n{}",
                    (1..=5)
                        .map(|p| format!("SecAction \"id:{},phase:{p},pass,msg:p{p}\"\n", 200 + p))
                        .collect::<String>()
                );
                let rules = Engine.load(&source).unwrap();
                for _ in 0..2 {
                    let mut tx = rules.transaction(Request::new("GET"));
                    assert_eq!(tx.rule_engine_mode(), initial_mode);
                    assert_eq!(phases(&mut tx), vec![Outcome::Continue; 5]);
                    assert_eq!(
                        tx.rule_engine_mode(),
                        if initial == "Off" {
                            initial_mode
                        } else {
                            expected_mode
                        }
                    );
                    // Off takes effect at the next phase, not the next rule.
                    let expected = if initial == "Off" {
                        vec![]
                    } else if mode == "Off" {
                        vec![101, 201]
                    } else {
                        vec![101, 201, 202, 203, 205]
                    };
                    assert_eq!(
                        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                        expected,
                        "{source}"
                    );
                }
            }
        }
    }
}

#[test]
fn non_disruptive_mode_controls_precede_disruption_regardless_of_text_order() {
    for kind in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
        for (initial, mode, denied) in [
            ("On", "Off", false),
            ("On", "DetectionOnly", false),
            ("DetectionOnly", "On", true),
        ] {
            for actions in [
                format!("deny,status:417,ctl:ruleEngine={mode}"),
                format!("ctl:ruleEngine={mode},deny,status:417"),
            ] {
                let source = format!(
                    "SecRuleEngine {initial}\n{kind} \"id:101,phase:1,{actions},setvar:TX.fruit=pear,msg:first\"\nSecAction \"id:102,phase:1,pass,msg:after\"\n"
                );
                let rules = Engine.load(&source).unwrap();
                let mut tx = rules.transaction(Request::new("GET"));
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    if denied {
                        Outcome::Deny {
                            status: 417,
                            rule_id: 101,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
                assert_eq!(
                    tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                    if denied { vec![101] } else { vec![101, 102] }
                );
            }
        }
    }
}

#[test]
fn mode_control_order_and_unmatched_rules() {
    for actions in [
        "ctl:ruleEngine=Off,ctl:ruleEngine=On",
        "ctl:ruleEngine=DetectionOnly,ctl:ruleEngine=On",
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:11,phase:1,{actions},deny,status:418\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 418,
                rule_id: 11
            }
        );
        let mut unmatched = rules.transaction(Request::new("POST"));
        assert_eq!(
            unmatched.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(unmatched.rule_engine_mode(), RuleEngineMode::On);
    }
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:11,phase:1,ctl:ruleEngine=On,ctl:ruleEngine=Off,deny,status:418\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.rule_engine_mode(), RuleEngineMode::Off);
}

#[test]
fn invalid_modes_reject_and_case_insensitive_modes_load() {
    for kind in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
        for value in ["", "invalid", "On=Off", " On", "On ", "%{TX.mode}", "'On'"] {
            let source = format!(
                "SecRuleEngine On\n{kind} \"id:101,phase:1,pass,ctl:ruleEngine={value}\"\n"
            );
            assert_eq!(
                Engine.load(&source).unwrap_err().kind(),
                LoadErrorKind::Syntax,
                "{source}"
            );
        }
        for value in ["on", "OFF", "dEtEcTiOnOnLy", "On ,pass"] {
            let source =
                format!("SecRuleEngine On\n{kind} \"id:101,phase:1,ctl:ruleEngine={value}\"\n");
            assert!(Engine.load(&source).is_ok(), "{source}");
        }
    }
}

#[test]
fn original_ctl_rule_engine_texts_remain_permanent_regressions() {
    for (source, status) in [
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-1.conf"),
            None,
        ),
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-2.conf"),
            None,
        ),
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-3.conf"),
            Some(302),
        ),
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-4.conf"),
            Some(302),
        ),
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-5.conf"),
            None,
        ),
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-6.conf"),
            None,
        ),
        (
            include_str!("../../../../verification/gaps/evidence/T2803/original-7.conf"),
            None,
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/test?test=test"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_response_headers().unwrap(),
            status.map_or(Outcome::Continue, |status| Outcome::Deny {
                status,
                rule_id: if source.contains("id:2") { 2 } else { 1 }
            })
        );
    }
}

#[test]
fn phase_one_mode_control_updates_transaction_body_limit_policy() {
    for (initial, mode, reject) in [
        ("On", "DetectionOnly", false),
        ("DetectionOnly", "On", true),
        ("On", "Off", false),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine {initial}\nSecRequestBodyAccess On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\nSecAction \"id:101,phase:1,pass,ctl:ruleEngine={mode}\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_request_body(b"pear"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            if reject {
                Outcome::RequestBodyRejected { status: 403 }
            } else {
                Outcome::Continue
            }
        );
    }
}
