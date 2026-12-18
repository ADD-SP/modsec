//! Native runtime-string boundaries; raw compiled labels remain source templates.
use modsec::{Engine, Outcome, Request, RuleLabelLookup};

#[test]
fn original_minimized_method_message_consumes_closing_percent() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:71,phase:1,pass,log,msg:'fruit %{REQUEST_METHOD}%'\"\n").unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == "GET" {
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit GET"));
        } else {
            assert!(tx.messages().is_empty());
        }
    }
}

#[test]
fn label_tokens_preserve_literals_escaping_empty_values_and_raw_metadata() {
    for (template, expected) in [
        ("fruit %{REQUEST_METHOD}%", "fruit POST"),
        ("%{REQUEST_METHOD}%tail", "POSTtail"),
        ("%{REQUEST_METHOD}% tail", "POST tail"),
        ("%{REQUEST_METHOD}%{REQUEST_METHOD}", "POSTPOST"),
        ("%{TX.absent}%", ""),
        ("literal pear", "literal pear"),
        (r"fruit \%{REQUEST_METHOD}", r"fruit \%{REQUEST_METHOD}"),
        (r"fruit \\%{REQUEST_METHOD}", r"fruit \\POST"),
        (r"\%{REQUEST_METHOD}", r"\POST"),
        (r"fruit \%{NOT_A_VARIABLE}", r"fruit \%{NOT_A_VARIABLE}"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6501,phase:1,pass,log,msg:'{template}',logdata:'{template}',tag:'{template}',tag:pear,ver:orchard,rev:4,accuracy:'7',maturity:'3',severity:5\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let RuleLabelLookup::Rule(label) = rules.rule_label(6501) else {
            panic!("missing label")
        };
        assert_eq!(label.message, Some(template));
        assert_eq!(label.logdata, Some(template));
        assert_eq!(label.tags, [template, "pear"]);
        for method in ["POST", "GET", "POST"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            if method == "GET" {
                assert!(tx.messages().is_empty());
                continue;
            }
            let message = &tx.messages()[0];
            assert_eq!(message.message.as_deref(), Some(expected), "{template}");
            assert_eq!(message.logdata.as_deref(), Some(expected), "{template}");
            assert_eq!(message.tags, [expected, "pear"], "{template}");
            assert_eq!((message.accuracy, message.maturity), (Some(7), Some(3)));
        }
    }
}

#[test]
fn invalid_literal_percents_in_labels_reject_at_load_time() {
    for field in ["msg", "logdata", "tag"] {
        for value in [
            "",
            "literal 10%",
            "%{REQUEST_METHOD}%%",
            "%{REQUEST_METHOD",
            "%{REQUEST_METHOD}%tail%",
        ] {
            let source = format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:6501,phase:1,pass,{field}:'{value}'\"\n"
            );
            assert!(Engine.load(&source).is_err(), "{source}");
        }
    }
}

#[test]
fn action_and_default_labels_share_boundaries_without_changing_setvar_data() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,log,msg:'default %{REQUEST_METHOD}%',tag:'default %{REQUEST_METHOD}%'\"\n",
        "SecAction \"id:6502,phase:1,pass,log,msg:'action %{REQUEST_METHOD}%',logdata:'%{TX.fruit}%',tag:'action %{REQUEST_METHOD}%'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:6503,phase:1,pass\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.tx_set("fruit", b"pear%{REQUEST_METHOD}%").unwrap();
    tx.process_request_headers().unwrap();
    let action = tx.messages().iter().find(|m| m.rule_id == 6502).unwrap();
    assert_eq!(action.message.as_deref(), Some("action POST"));
    assert_eq!(action.logdata.as_deref(), Some("pear%{REQUEST_METHOD}%"));
    assert!(action.tags.iter().any(|t| t == "action POST"));
    let inherited = tx.messages().iter().find(|m| m.rule_id == 6503).unwrap();
    assert_eq!(inherited.message.as_deref(), Some("default POST"));
    assert!(inherited.tags.iter().any(|t| t == "default POST"));
}
