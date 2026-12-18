use modsec::{Engine, Request};

#[test]
fn ordinary_open_message_uses_physical_eof_and_available_outer_quote() {
    for log in ["", "log,"] {
        for close in ["", "\""] {
            for ending in ["", "\n", "\r\n"] {
                let source = format!(
                    "SecRuleEngine On\nSecAction \"id:277301,phase:1,pass,{log}msg:'plum{close}{ending}"
                );
                let rules = Engine.load(&source).unwrap();
                for method in ["HEAD", "GET", "HEAD"] {
                    let mut tx = rules.transaction(Request::new(method));
                    assert_eq!(
                        tx.process_request_headers().unwrap(),
                        modsec::Outcome::Continue
                    );
                    assert_eq!(tx.messages().len(), 1, "{source:?}");
                    assert_eq!(tx.messages()[0].rule_id, 277301);
                    assert_eq!(
                        tx.messages()[0].message.as_deref(),
                        Some(format!("plum{close}{ending}").as_str()),
                        "{source:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn complete_prefix_and_closed_quote_controls() {
    for prefix in ["msg:'pear',", "logdata:'pear',", ""] {
        let source =
            format!("SecRuleEngine On\nSecAction \"id:277302,phase:1,pass,log,{prefix}msg:'plum");
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages()[0].message.as_deref(), Some("plum"));
    }
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:277302,phase:1,pass,log,msg:'plum'\"\r\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("plum"));
}

#[test]
fn open_message_does_not_bypass_action_or_document_validation() {
    for source in [
        "SecAction \"id:bad,phase:1,pass,msg:'plum",
        "SecAction \"id:277303,phase:bad,pass,msg:'plum",
        "SecAction \"id:277303,unknown,msg:'plum",
        "SecAction \"id:277303,phase:1,pass,msg:'plum\"\nSecRule REQUEST_METHOD",
        "SecAction \"id:277303,phase:1,pass,accuracy:7,msg:'plum",
        "SecAction \"id:277303,phase:1,pass,maturity:7,msg:'plum",
        "SecAction \"id:277303,phase:1,pass,msg:'",
        "SecAction \"id:277303,phase:1,pass,msg:'plum'junk",
    ] {
        assert!(Engine.load(source).is_err(), "{source:?}");
    }
}

#[test]
fn original_bare_message_and_line_ending_variants() {
    for prefix in ["id:276501,", "id:276501,phase:1,pass,log,"] {
        for ending in ["", "\n", "\r\n"] {
            for quote in ["", "\""] {
                let source =
                    format!("SecRuleEngine On\nSecAction \"{prefix}msg:plum{quote}{ending}");
                let rules = Engine.load(&source).unwrap();
                let mut tx = rules.transaction(Request::new("HEAD"));
                tx.process_request_headers().unwrap();
                assert_eq!(tx.messages().len(), 1);
                let expected = if quote.is_empty() {
                    format!("plum{ending}")
                } else {
                    "plum".to_owned()
                };
                assert_eq!(
                    tx.messages()[0].message.as_deref(),
                    Some(expected.as_str()),
                    "{source:?}"
                );
            }
        }
    }
}
