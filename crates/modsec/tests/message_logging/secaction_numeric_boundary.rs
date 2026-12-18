//! Shared physical numeric-token framing for conditional and unconditional rules.
use modsec::{Engine, LoadErrorKind, Outcome, Request, RuleLabelLookup};

fn declaration(conditional: bool) -> &'static str {
    if conditional {
        "SecRule REQUEST_METHOD \"@streq HEAD\""
    } else {
        "SecAction"
    }
}

#[test]
fn numeric_apostrophe_boundaries_reject_same_list_and_later_declarations() {
    for conditional in [false, true] {
        for numeric in [
            "accuracy:9",
            "maturity:-2",
            "accuracy:9,maturity:'3'",
            "maturity:3,accuracy:'7'",
        ] {
            for tail in [
                ",msg:'pear'\"\n",
                "\"\nSecAction \"id:252102,phase:1,pass,msg:'pear'\"\n",
                "\"\n# pear's label\n",
            ] {
                let source = format!(
                    "SecRuleEngine On\n{} \"id:252101,phase:1,pass,msg:'apple',{numeric}{tail}",
                    declaration(conditional)
                );
                let error = Engine.load(&source).unwrap_err();
                assert_eq!(error.kind(), LoadErrorKind::Syntax, "{source}: {error}");
                assert_eq!(error.line(), 2, "{source}: {error}");
            }
        }
    }
}

#[test]
fn apostrophe_free_tail_is_operand_text_not_actions_or_statements() {
    for conditional in [false, true] {
        for (numeric, expected) in [
            ("accuracy:9", (9, 0)),
            ("maturity:-2", (0, -2)),
            ("accuracy:'7',maturity:3", (7, 3)),
            ("maturity:'3',accuracy:7", (7, 3)),
            ("accuracy:2147483647", (i32::MAX, 0)),
            ("maturity:-2147483648", (0, i32::MIN)),
        ] {
            for ending in ["\n", "\r\n"] {
                for tail in [
                    format!(",nolog,setvar:tx.fruit=pear,deny,status:418\"{ending}"),
                    format!("\"{ending}# pear{ending}"),
                    format!(
                        "\"{ending}SecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,deny,status:418,setvar:tx.fruit=pear,msg:pear\"{ending}"
                    ),
                ] {
                    let source = format!(
                        "SecRuleEngine On\nSecAuditEngine Off\n{} \"id:252101,phase:1,pass,log,msg:'apple',setvar:tx.fruit=apple,{numeric}{tail}",
                        declaration(conditional)
                    );
                    let rules = Engine.load(&source).unwrap();
                    assert!(matches!(rules.rule_label(252102), RuleLabelLookup::Unknown));
                    for method in ["HEAD", "GET", "HEAD"] {
                        let mut tx = rules.transaction(Request::new(method));
                        assert_eq!(tx.tx_get("fruit").unwrap(), None);
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        let matched = !conditional || method == "HEAD";
                        assert_eq!(
                            tx.tx_get("fruit").unwrap(),
                            matched.then_some(&b"apple"[..])
                        );
                        assert_eq!(tx.messages().len(), usize::from(matched), "{source}");
                        if matched {
                            let message = &tx.messages()[0];
                            assert_eq!(message.rule_id, 252101);
                            assert_eq!(message.message.as_deref(), Some("apple"));
                            assert_eq!(
                                (message.accuracy, message.maturity),
                                (Some(expected.0), Some(expected.1))
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn quoted_numeric_control_preserves_following_bare_statement() {
    for conditional in [false, true] {
        let source = format!(
            "SecRuleEngine On\n{} \"id:252101,phase:1,pass,msg:'apple',accuracy:'9',maturity:'3'\"\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,pass,msg:pear,setvar:tx.fruit=pear\"\n",
            declaration(conditional)
        );
        let rules = Engine.load(&source).unwrap();
        assert!(matches!(rules.rule_label(252102), RuleLabelLookup::Rule(_)));
        for method in ["HEAD", "GET", "HEAD"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().len(),
                if method == "HEAD" {
                    2
                } else {
                    usize::from(!conditional)
                }
            );
            assert_eq!(
                tx.tx_get("fruit").unwrap(),
                (method == "HEAD").then_some(&b"pear"[..])
            );
        }
    }
}

#[test]
fn original_mixed_150_through_155_reject_at_numeric_apostrophe_boundary() {
    for source in [
        include_str!(
            "../../../../verification/secaction-numeric-boundary/evidence/cases/mixed-150.conf"
        ),
        include_str!(
            "../../../../verification/secaction-numeric-boundary/evidence/cases/mixed-151.conf"
        ),
        include_str!(
            "../../../../verification/secaction-numeric-boundary/evidence/cases/mixed-152.conf"
        ),
        include_str!(
            "../../../../verification/secaction-numeric-boundary/evidence/cases/mixed-153.conf"
        ),
        include_str!(
            "../../../../verification/secaction-numeric-boundary/evidence/cases/mixed-154.conf"
        ),
        include_str!(
            "../../../../verification/secaction-numeric-boundary/evidence/cases/mixed-155.conf"
        ),
    ] {
        assert_eq!(
            Engine.load(source).unwrap_err().kind(),
            LoadErrorKind::Syntax
        );
    }
}
