//! Ordinary physical-source framing for bare numeric metadata and quoted labels.
use modsec::{Engine, LoadErrorKind, Outcome, Request};

#[test]
fn following_quoted_fruit_message_rejects_after_first_bare_numeric_operand() {
    for numeric in [
        "accuracy:7",
        "maturity:3",
        "accuracy:7,maturity:3",
        "maturity:3,accuracy:7",
        "accuracy:'7',maturity:3",
        "maturity:'3',accuracy:7",
        "msg:'apple',accuracy:7",
    ] {
        for following in [
            "msg:'peach'",
            "msg:'green pear'",
            "msg:'plum',logdata:'fruit'",
            "accuracy:'4',msg:'apricot'",
        ] {
            for separator in ["\n", "\r\n", "\n\n"] {
                let source = format!(
                    "SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252101,phase:1,pass,{numeric}\"{separator}SecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,pass,{following}\"\n"
                );
                let error = Engine.load(&source).unwrap_err();
                assert_eq!(error.kind(), LoadErrorKind::Syntax, "{source}");
            }
        }
    }
}

#[test]
fn numeric_quotation_and_order_preserve_fields_and_repeated_transactions() {
    for numeric in ["accuracy:'7',maturity:'3'", "maturity:'3',accuracy:'7'"] {
        for following in ["msg:'peach'", "msg:'green pear',logdata:'fruit'"] {
            let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252101,phase:1,pass,{numeric}\"\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,pass,{following}\"\n")).unwrap();
            assert!(matches!(
                rules.rule_label(252102),
                modsec::RuleLabelLookup::Rule(_)
            ));
            for method in ["HEAD", "GET", "HEAD"] {
                let mut tx = rules.transaction(Request::new(method));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.messages().len(), if method == "HEAD" { 2 } else { 0 });
                if method == "HEAD" {
                    let first = &tx.messages()[0];
                    assert_eq!((first.accuracy, first.maturity), (Some(7), Some(3)));
                    assert_eq!(
                        tx.messages()[1].message.as_deref(),
                        Some(if following.contains("green") {
                            "green pear"
                        } else {
                            "peach"
                        })
                    );
                }
            }
        }
    }
}

#[test]
fn apostrophe_free_following_rule_remains_numeric_operand_text() {
    for (numeric, expected) in [
        ("accuracy:7", (Some(7), Some(0))),
        ("maturity:3", (Some(0), Some(3))),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252101,phase:1,pass,{numeric},nolog\"\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,pass,msg:peach\"\n")).unwrap();
        assert!(matches!(
            rules.rule_label(252102),
            modsec::RuleLabelLookup::Unknown
        ));
        let mut tx = rules.transaction(Request::new("HEAD"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            (tx.messages()[0].accuracy, tx.messages()[0].maturity),
            expected
        );
    }
}

#[test]
fn original_combined_metadata_fixtures_retain_native_rejection() {
    for source in [
        include_str!(
            "../../../../verification/numeric-following-message/accuracy_maturity_first_action_wins_for_both_loader_paths.conf"
        ),
        include_str!(
            "../../../../verification/numeric-following-message/descriptive_metadata_names_accept_ascii_case_variants_on_rules_and_actions.conf"
        ),
    ] {
        assert!(Engine.load(source).is_err());
    }
}

#[test]
fn quoted_then_bare_numeric_fields_are_independent_on_retained_messages() {
    for (numeric, expected) in [
        ("accuracy:'7',maturity:3", (7, 3)),
        ("maturity:'3',accuracy:7", (7, 3)),
        ("accuracy:'7',accuracy:4", (4, 0)),
        ("maturity:'3',maturity:6", (0, 6)),
        ("accuracy:'0',maturity:-1", (0, -1)),
        ("maturity:'0',accuracy:2147483647", (2147483647, 0)),
        ("accuracy:'7',maturity:3,accuracy:4", (7, 3)),
        ("maturity:'3',accuracy:7,maturity:6", (7, 3)),
    ] {
        for directive in ["SecRule REQUEST_METHOD \"@streq HEAD\"", "SecAction"] {
            // SecAction source framing is outside this fix; the standalone
            // terminal form exercises its numeric lowering without a suffix.
            for ending in ["\n", "\r\n"] {
                let source = format!(
                    "SecRuleEngine On\nSecAuditEngine Off\n{directive} \"id:253101,phase:1,pass,log,msg:'apple',logdata:'pear',tag:'plum',rev:'r1',ver:'v1',severity:NOTICE,{numeric}\"{ending}"
                );
                let rules = Engine.load(&source).unwrap();
                for method in ["HEAD", "GET", "HEAD"] {
                    let mut tx = rules.transaction(Request::new(method));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    let matches = directive == "SecAction" || method == "HEAD";
                    assert_eq!(tx.messages().len(), usize::from(matches), "{source}");
                    if let Some(message) = tx.messages().first() {
                        assert_eq!(message.rule_id, 253101);
                        assert_eq!(
                            (message.accuracy, message.maturity),
                            (Some(expected.0), Some(expected.1)),
                            "{source}"
                        );
                        assert_eq!(message.message.as_deref(), Some("apple"));
                        assert_eq!(message.logdata.as_deref(), Some("pear"));
                        assert_eq!(message.tags, ["plum"]);
                        assert_eq!(message.revision.as_deref(), Some("r1"));
                        assert_eq!(message.version.as_deref(), Some("v1"));
                        assert_eq!(message.severity, Some(modsec::Severity::Notice));
                    }
                }
            }
        }
    }
}

#[test]
fn mixed_numeric_fields_survive_consumed_suffix_and_following_bare_label() {
    // The six original residual projections, plus standalone and nolog suffix
    // controls. All retain one rule; consumed text cannot change its log flag.
    for numeric in ["accuracy:'7',maturity:3", "maturity:'3',accuracy:7"] {
        for separator in ["\n", "\r\n", "\n\n"] {
            for suffix in ["", ",nolog", ",msg:peach"] {
                let rules = Engine.load(&format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252101,phase:1,pass,msg:'apple',logdata:'pear',{numeric}{suffix}\"{separator}SecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,pass,msg:peach\"\n")).unwrap();
                assert!(matches!(
                    rules.rule_label(252102),
                    modsec::RuleLabelLookup::Unknown
                ));
                for method in ["HEAD", "GET", "HEAD"] {
                    let mut tx = rules.transaction(Request::new(method));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    assert_eq!(tx.messages().len(), usize::from(method == "HEAD"));
                    if let Some(message) = tx.messages().first() {
                        assert_eq!((message.accuracy, message.maturity), (Some(7), Some(3)));
                        assert_eq!(message.message.as_deref(), Some("apple"));
                        assert_eq!(message.logdata.as_deref(), Some("pear"));
                    }
                }
            }
        }
    }
}

#[test]
fn mixed_numeric_invalid_second_field_still_rejects() {
    for numeric in [
        "accuracy:'7',maturity:apple",
        "maturity:'3',accuracy:2147483648",
    ] {
        for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq HEAD\""] {
            let source = format!(
                "SecRuleEngine On\n{directive} \"id:253102,phase:1,pass,msg:'apple',{numeric}\"\n"
            );
            assert!(Engine.load(&source).is_err(), "{source}");
        }
    }
}
