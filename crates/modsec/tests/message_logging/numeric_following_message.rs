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
