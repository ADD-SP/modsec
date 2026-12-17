//! Ordinary closed tags: CR is framing, never part of a label or next rule.
use modsec::{Engine, LoadErrorKind, Request, RuleLabelLookup};

#[test]
fn closed_cr_keeps_next_rule_bytes_order_and_physical_origin_in_both_loads() {
    for padding in ["", " ", "\t", " \t"] {
        for ending in [
            "\r",
            "\r\r",
            "\r\r\r\r\r\r\r",
            "\r\n",
            "\r\r\n",
            "\r\r\n\n\r\n",
        ] {
            for with_next in [false, true] {
                let mut source = format!(
                    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213001,phase:1,pass,log,msg:'citrus',tag:'fig'\"\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213002,phase:1,pass,log,msg:'date',logdata:'raisin',tag:'grape',tag:'grape',tag:'nectarine'\"{padding}{ending}"
                );
                if with_next {
                    source.push_str("SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213003,phase:1,pass,log,msg:'melon',tag:'currant'\"\n");
                }
                let path = std::env::temp_dir().join(format!(
                    "closed-tag-cr-{}-{}.conf",
                    std::process::id(),
                    super::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                ));
                std::fs::write(&path, &source).unwrap();
                let file = Engine.load_file(&path).unwrap();
                std::fs::remove_file(&path).unwrap();
                let text = Engine.load(&source).unwrap();
                let ids: &[u64] = if with_next {
                    &[213001, 213002, 213003]
                } else {
                    &[213001, 213002]
                };
                for rules in [&file, &text] {
                    let enrolled: Vec<_> = rules
                        .enrolled_declarations()
                        .map(|r| r.enrollment.declared_id.unwrap())
                        .collect();
                    assert_eq!(enrolled, ids, "{source:?}");
                    assert!(
                        matches!(rules.rule_label(213002), RuleLabelLookup::Rule(label) if label.tags == ["grape", "grape", "nectarine"] && label.message == Some("date") && label.logdata == Some("raisin"))
                    );
                    if with_next {
                        assert!(
                            matches!(rules.rule_label(213003), RuleLabelLookup::Rule(label) if label.tags == ["currant"] && label.message == Some("melon"))
                        );
                    }
                    for method in ["OPTIONS", "GET", "OPTIONS", "POST"] {
                        let mut tx =
                            rules.transaction(Request::with_uri(method.as_bytes(), b"/pear"));
                        tx.process_request_headers().unwrap();
                        let got: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
                        assert_eq!(
                            got,
                            if method == "OPTIONS" { ids } else { &[] },
                            "{source:?}"
                        );
                    }
                }
                for (i, id) in ids.iter().enumerate() {
                    let origin = file.rule_origin(*id).unwrap();
                    assert_eq!(origin.path(), path);
                    let line = if i < 2 {
                        i + 2
                    } else {
                        3 + ending.bytes().filter(|b| *b == b'\n').count()
                    };
                    assert_eq!(origin.line(), line, "{source:?}");
                    assert!(text.rule_origin(*id).is_none());
                }
            }
        }
    }
}

#[test]
fn cr_boundary_does_not_recover_open_tag_or_swallow_a_malformed_next_rule() {
    for ending in ["\r", "\r\r", "\r\r\n"] {
        let source = format!(
            "SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213002,phase:1,pass,log,tag:'nectarine\"{ending}SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213003,phase:1,pass,log,tag:'currant'\"\n"
        );
        assert_eq!(
            Engine.load(&source).unwrap_err().kind(),
            LoadErrorKind::Syntax
        );
        let source = format!(
            "SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213002,phase:1,pass,log,tag:'nectarine'\"{ending}SecRule fruit\n"
        );
        assert_eq!(
            Engine.load(&source).unwrap_err().kind(),
            LoadErrorKind::Syntax
        );
    }
}

#[test]
fn embedded_cr_in_following_terminal_tag_word_is_retained_and_rules_execute() {
    for (separator, ending) in [("\n", ""), ("\n", "\n"), ("\r\n", ""), ("\r\n", "\r\n")] {
        let label = "fruit\rlabel";
        let source = format!(
            "SecRuleEngine On{separator}SecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:213010,phase:1,pass,log,tag:'pear\"{separator}{label}{ending}"
        );
        let rules = Engine.load(&source).unwrap();
        let expected = format!("pear\"{separator}{label}{ending}");
        assert!(
            matches!(rules.rule_label(213010), RuleLabelLookup::Rule(row) if row.tags == [expected.as_str()])
        );
        let mut tx = rules.transaction(Request::with_uri(b"OPTIONS", b"/fruit"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [213010]
        );
        assert_eq!(tx.messages()[0].tags, [expected]);
    }
}
