use modsec::{Engine, Request, RuleLabelLookup};

const EXACT: &str =
    include_str!("../../../../verification/numeric-open-framing/cases/tail-limits-crlf.conf");

fn apple_only(source: &str, field: &str, expected: i32) {
    let rules = Engine.load(source).unwrap();
    assert!(matches!(rules.rule_label(252101), RuleLabelLookup::Rule(_)));
    assert!(!matches!(
        rules.rule_label(252102),
        RuleLabelLookup::Rule(_)
    ));
    for method in ["HEAD", "GET", "HEAD"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(
            format!("{:?}", tx.process_request_headers().unwrap()),
            "Continue"
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"apple".as_slice()));
        assert_eq!(tx.messages().len(), 1);
        let message = &tx.messages()[0];
        assert_eq!(message.rule_id, 252101);
        assert_eq!(message.message.as_deref(), Some("apple"));
        let value = if field == "accuracy" {
            message.accuracy
        } else {
            message.maturity
        };
        assert_eq!(value, Some(expected));
    }
}

#[test]
fn archived_open_numeric_crlf_keeps_physical_suffix_in_operand() {
    assert_eq!(EXACT.len(), 243);
    apple_only(EXACT, "accuracy", i32::MAX);
}

#[test]
fn open_numeric_framing_handles_fields_limits_comments_and_endings() {
    for (field, value) in [
        ("accuracy", i32::MAX),
        ("maturity", i32::MIN),
        ("accuracy", 7),
    ] {
        for ending in ["\n", "\r\n"] {
            for terminal_ending in ["", ending] {
                for tail in [
                    "",
                    "\n# pear",
                    "\n# pear\nSecRule REQUEST_METHOD \"@streq HEAD\" \"id:252102,phase:1,deny,status:418,setvar:tx.fruit=pear,msg:pear\"",
                ] {
                    let source = format!("SecRuleEngine On\nSecAuditEngine Off\nSecAction \"id:252101,phase:1,pass,log,msg:'apple',setvar:tx.fruit=apple,{field}:{value}{tail}").replace('\n', ending) + terminal_ending;
                    apple_only(&source, field, value);
                }
            }
        }
    }
}

#[test]
fn open_numeric_framing_preserves_errors_and_does_not_admit_arbitrary_open_actions() {
    for ending in ["\n", "\r\n"] {
        for suffix in [
            "\n# 'pear'",
            "\nSecAction \"id:252102,phase:1,pass,msg:'pear'\"",
        ] {
            let source = format!("SecAction \"id:252101,phase:1,pass,accuracy:7{suffix}")
                .replace('\n', ending);
            assert!(Engine.load(&source).is_err(), "{source:?}");
        }
        for operand in [
            "accuracy:2147483648",
            "maturity:-2147483649",
            "accuracy:pear",
            "unknown:7",
            "msg:'apple'",
            "accuracy:'7'",
        ] {
            let source = format!("SecAction \"id:252101,phase:1,pass,{operand}{ending}");
            assert!(Engine.load(&source).is_err(), "{source:?}");
        }
    }
}
