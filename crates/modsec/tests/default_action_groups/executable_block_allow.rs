use modsec::{Engine, LoadErrorKind, Outcome, Request};

#[test]
fn executable_block_marker_requires_and_runs_a_real_default() {
    for extra in ["block,deny", "deny,block", "block,block,deny"] {
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,log,{extra},status:400\"\nSecRule REQUEST_URI \"@contains path1\" \"phase:1,block,id:5\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/path1"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 400,
                rule_id: 5
            }
        );
        let mut control = rules.transaction(Request::with_uri(b"GET", b"/other"));
        assert_eq!(
            control.process_request_headers().unwrap(),
            Outcome::Continue
        );
    }
    let error = Engine
        .load("SecDefaultAction \"phase:1,log,block,status:404\"\n")
        .unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Syntax);
}

fn phase_source(action: &str, mode: &str) -> String {
    let mut source =
        format!("SecRuleEngine {mode}\nSecAction \"phase:1,id:101,{action},msg:'allowed'\"\n");
    for phase in 1..=5 {
        source.push_str(&format!(
            "SecAction \"phase:{phase},id:{},pass,msg:'p{phase}'\"\n",
            200 + phase
        ));
    }
    source
}

#[test]
fn ordinary_allow_progression_and_transaction_isolation() {
    for (action, expected) in [
        ("allow", vec![101, 205]),
        ("allow:request", vec![101, 203, 205]),
        ("allow:phase", vec![101, 202, 203, 205]),
        ("allow:PHASE", vec![101, 202, 203, 205]),
    ] {
        let rules = Engine.load(&phase_source(action, "On")).unwrap();
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::new("GET"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                expected,
                "{action}"
            );
        }
    }
}

#[test]
fn allow_honors_mode_controls_and_preserves_matching_action_effects() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:101,phase:1,allow:phase,setvar:TX.fruit=pear,log,msg:'allowed'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:102,phase:1,deny,status:409\"\n",
        "SecRule TX:fruit \"@streq pear\" \"id:103,phase:2,deny,status:418\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("allowed"));
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 103
        }
    );
    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.process_request_body().unwrap(), Outcome::Continue);
    for mode in ["DetectionOnly", "Off"] {
        let rules = Engine.load(&phase_source("allow", mode)).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), if mode == "Off" { 0 } else { 2 });
    }
    {
        let control = "DetectionOnly";
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:100,phase:1,ctl:ruleEngine={control},allow,msg:'first'\"\nSecAction \"id:101,phase:1,pass,msg:'after'\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().any(|m| m.rule_id == 101),
            control == "DetectionOnly"
        );
    }
}

#[test]
fn invalid_allow_is_a_typed_syntax_error_and_chain_member_is_rejected() {
    for action in ["allow:", "allow:bogus"] {
        for prefix in [
            "SecAction \"id:101,phase:1,",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:101,phase:1,",
        ] {
            let source = format!("{prefix}{action}\"\n");
            assert_eq!(
                Engine.load(&source).unwrap_err().kind(),
                LoadErrorKind::Syntax
            );
        }
    }
    let error = Engine.load("SecRule REQUEST_METHOD \"@streq GET\" \"id:101,phase:1,chain,pass\"\nSecRule REQUEST_METHOD \"@streq GET\" \"allow\"\n").unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Syntax);
}

#[test]
fn standalone_deny_and_last_disruptive_allow_controls() {
    for (actions, denied, after) in [
        ("allow,deny", true, false),
        ("deny,allow", false, false),
        ("allow,pass", false, true),
        ("pass,allow", false, false),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:101,phase:1,{actions},status:417,msg:'first'\"\nSecAction \"id:102,phase:1,pass,msg:'after'\"\n"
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
        assert_eq!(tx.messages().iter().any(|m| m.rule_id == 102), after);
    }
}

#[test]
fn original_rule_texts_preserve_native_ordinary_phase_results() {
    for (source, expected) in [
        (
            include_str!(
                "../../../../verification/gaps/evidence/T2785/original-action-allow-1.conf"
            ),
            [0, 0, 0, 0, 0],
        ),
        (
            include_str!(
                "../../../../verification/gaps/evidence/T2785/original-action-allow-2.conf"
            ),
            [0, 0, 500, 0, 0],
        ),
        (
            include_str!(
                "../../../../verification/gaps/evidence/T2785/original-action-allow-3.conf"
            ),
            [0, 0, 500, 0, 0],
        ),
        (
            include_str!(
                "../../../../verification/gaps/evidence/T2785/original-action-block-2.conf"
            ),
            [400, 0, 0, 0, 0],
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/path1?key=value"));
        let outcomes = [
            tx.process_request_headers().unwrap(),
            tx.process_request_body().unwrap(),
            tx.process_response_headers().unwrap(),
            tx.process_response_body().unwrap(),
            tx.process_logging().unwrap(),
        ];
        assert_eq!(
            outcomes.map(|outcome| match outcome {
                Outcome::Deny { status, .. } => status,
                _ => 0,
            }),
            expected
        );
    }
}

#[test]
fn act001_absent_disruption_and_explicit_block_remain_distinct() {
    for operator in ["@streq GET", "@validateByteRange 65-70"] {
        for block in ["", ",block"] {
            let source = format!(
                "SecRuleEngine On\nSecDefaultAction \"phase:1,deny,status:418,log\"\nSecRule REQUEST_METHOD \"{operator}\" \"id:301,phase:1{block},msg:'matched'\"\nSecAction \"id:302,phase:1,pass,msg:'after'\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                if block.is_empty() {
                    Outcome::Continue
                } else {
                    Outcome::Deny {
                        status: 418,
                        rule_id: 301,
                    }
                }
            );
            assert_eq!(
                tx.messages().iter().any(|m| m.rule_id == 302),
                block.is_empty()
            );
        }
    }
}
