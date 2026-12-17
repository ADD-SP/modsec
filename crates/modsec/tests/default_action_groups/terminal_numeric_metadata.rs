use modsec::{Engine, Outcome, Request, RuleLabelLookup};

// Ordinary metadata-only examples: a single ruleset is reused by independent
// GET/POST/GET transactions. No interventions or external resources are used.
#[test]
fn terminal_bare_metadata_owns_log_suffix_and_later_default() {
    for metadata in ["accuracy:4,maturity:6", "maturity:6,accuracy:4"] {
        for suffix in ["", ",log", ",nolog"] {
            for default in ["", "phase:1,pass,log", "phase:1,pass,nolog"] {
                for later in [false, true] {
                    let declaration = if default.is_empty() {
                        String::new()
                    } else {
                        format!("SecDefaultAction \"{default}\"\n")
                    };
                    let (before, after) = if later {
                        ("", declaration.as_str())
                    } else {
                        (declaration.as_str(), "")
                    };
                    let source = format!(
                        "SecRuleEngine On\nSecAuditEngine Off\n{before}SecRule REQUEST_METHOD \"@streq GET\" \"id:251401,{metadata}{suffix}\"\n{after}"
                    );
                    let rules = Engine.load(&source).unwrap();
                    for method in ["GET", "POST", "GET"] {
                        let mut tx = rules.transaction(Request::new(method));
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        let expected_log =
                            method == "GET" && (later || !default.ends_with("nolog"));
                        assert_eq!(tx.messages().len(), usize::from(expected_log), "{source}");
                        if let Some(message) = tx.messages().first() {
                            assert_eq!(message.rule_id, 251401);
                            assert_eq!(
                                message.accuracy,
                                Some(if metadata.starts_with("accuracy") {
                                    4
                                } else {
                                    0
                                })
                            );
                            assert_eq!(
                                message.maturity,
                                Some(if metadata.starts_with("maturity") {
                                    6
                                } else {
                                    0
                                })
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn quoted_metadata_and_preceding_log_choice_remain_distinct() {
    for actions in [
        "accuracy:'4',maturity:'6',nolog",
        "nolog,accuracy:4,maturity:6",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,log\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:251402,{actions}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for method in ["GET", "POST", "GET"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert!(tx.messages().is_empty());
        }
    }
}

#[test]
fn terminal_numeric_errors_and_quoted_boundary_are_preserved() {
    for metadata in [
        "accuracy:apple",
        "accuracy:2147483648",
        "accuracy:4,maturity:'6'",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:251403,{metadata}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{source}");
    }
}

#[test]
fn bare_numeric_prefix_owns_following_apostrophe_free_rule() {
    // Exact former multi-rule numeric-prefix fixture, measured independently
    // through the unmodified native public API: one rule, not two.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:886,phase:1,pass,accuracy:12x,maturity:-7tail\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:887,phase:1,pass,accuracy:+9.ignored,maturity:0x\"\n",
    );
    let rules = Engine.load(source).unwrap();
    assert!(matches!(rules.rule_label(886), RuleLabelLookup::Rule(_)));
    assert!(matches!(rules.rule_label(887), RuleLabelLookup::Unknown));
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), usize::from(method == "POST"));
        if let Some(message) = tx.messages().first() {
            assert_eq!(message.rule_id, 886);
            assert_eq!((message.accuracy, message.maturity), (Some(12), Some(0)));
        }
    }
}
