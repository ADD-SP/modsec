//! Ordinary single-quoted labels inside the SecRule action envelope.
use modsec::{Engine, Outcome, Request, Severity};

#[test]
fn single_quoted_message_and_tag_retain_literal_quotes_and_commas() {
    for (field, value) in [
        ("msg", "lychee \"note\""),
        ("tag", "lychee \"stamp\""),
        ("msg", "quince, \"note\""),
        ("tag", "pear, \"stamp\""),
        ("msg", "quince \"red, note\""),
        ("tag", "pear \"red, stamp\""),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD \"@streq PATCH\" \"id:826431,phase:1,pass,log,{field}:'{value}'\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for method in ["PATCH", "GET", "PATCH"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            if method == "GET" {
                assert!(tx.messages().is_empty());
                continue;
            }
            assert_eq!(tx.messages().len(), 1);
            let message = &tx.messages()[0];
            assert_eq!(message.rule_id, 826431);
            if field == "msg" {
                assert_eq!(message.message.as_deref(), Some(value));
                assert!(message.tags.is_empty());
            } else {
                assert_eq!(message.tags, [value]);
            }
        }
    }
}

#[test]
fn quoted_labels_preserve_adjacent_logdata_numeric_and_short_controls() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/SECRULE-LABEL-INNER-QUOTE-001/combined.conf"
        ))
        .unwrap();
    for method in ["PATCH", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == "GET" {
            assert!(tx.messages().is_empty());
            continue;
        }
        assert_eq!(tx.messages().len(), 2);
        let first = &tx.messages()[0];
        assert_eq!(first.message.as_deref(), Some("quince, \"note\""));
        assert_eq!(first.tags, ["pear, \"stamp\""]);
        assert_eq!(first.logdata.as_deref(), Some("plum, \"crate\""));
        assert_eq!((first.accuracy, first.maturity), (Some(7), Some(3)));
        assert_eq!(first.message_severity(), Severity::Numeric(5));
        let second = &tx.messages()[1];
        assert_eq!(second.rule_id, 826442);
        assert_eq!(second.message.as_deref(), Some("a"));
        assert_eq!(second.tags, ["b"]);
        assert_eq!(second.logdata.as_deref(), Some("apricot"));
        assert_eq!(second.message_severity(), Severity::Numeric(0));
    }
}

#[test]
fn malformed_label_envelopes_and_unquoted_nested_double_quotes_still_reject() {
    for action in [
        r#"msg:"pear label""#,
        r#"tag:"pear label""#,
        r#"msg:'pear "label""#,
        r#"tag:'pear "label""#,
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PATCH\" \"id:826431,phase:1,pass,{action}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{source}");
    }
}
