//! Metadata-only ordinary rules share implicit phase and logging semantics.
use modsec::{Engine, Header, Outcome, Request, RuleLabelLookup};

#[test]
fn implicit_metadata_admits_each_label_and_id_only_without_processing_actions() {
    for metadata in [
        "",
        ",msg:'apple'",
        ",tag:'pear'",
        ",rev:'plum'",
        ",severity:NOTICE",
        ",ver:'mango'",
        ",logdata:'peach'",
        ",maturity:'1',accuracy:'2'",
    ] {
        for directive in ["SecRule", "secrule", "sEcRuLe"] {
            let source = format!(
                "SecRuleEngine On\n{directive} REQUEST_METHOD \"@streq GET\" \"id:248701{metadata}\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            let RuleLabelLookup::Rule(label) = rules.rule_label(248701) else {
                panic!("ordinary label missing for {source}");
            };
            assert_eq!(label.phase, 1);
            for method in ["GET", "POST", "GET"] {
                let mut tx = rules.transaction(Request::new(method));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(
                    tx.messages().len(),
                    usize::from(method == "GET"),
                    "{source}"
                );
                if let Some(message) = tx.messages().first() {
                    assert_eq!(message.rule_id, 248701);
                    assert_eq!(message.message.as_deref(), label.message);
                    assert_eq!(message.logdata.as_deref(), label.logdata);
                    assert_eq!(message.tags, label.tags);
                    assert_eq!(message.version.as_deref(), label.version);
                    assert_eq!(message.revision.as_deref(), label.revision);
                }
            }
        }
    }
}

#[test]
fn implicit_metadata_readback_preserves_all_labels_and_default_log_overrides() {
    let declaration = "SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:248702,msg:'apple',tag:'pear',rev:'plum',ver:'mango',logdata:'peach',severity:NOTICE,maturity:'1',accuracy:'2'\"\n";
    // Default declarations can precede or follow an ordinary rule. A phase-2
    // default must not reschedule its implicit phase-1 execution.
    for (default, logs) in [
        ("", true),
        ("SecDefaultAction \"phase:1,pass,log\"\n", true),
        ("SecDefaultAction \"phase:1,pass,nolog\"\n", false),
        ("SecDefaultAction \"phase:2,pass,log\"\n", true),
    ] {
        for later in [false, true] {
            let source = if later {
                format!("SecRuleEngine On\n{declaration}{default}")
            } else {
                format!("SecRuleEngine On\n{default}{declaration}")
            };
            let rules = Engine.load(&source).unwrap();
            let RuleLabelLookup::Rule(label) = rules.rule_label(248702) else {
                panic!("missing label")
            };
            assert_eq!(label.phase, 1);
            assert_eq!(label.message, Some("apple"));
            assert_eq!(label.logdata, Some("peach"));
            assert_eq!(label.tags, &["pear"]);
            assert_eq!(label.version, Some("mango"));
            assert_eq!(label.revision, Some("plum"));
            assert!(label.severity.is_some());
            assert_eq!(label.accuracy, Some(2));
            assert_eq!(label.maturity, Some(1));
            for fruit in [b"apple".as_slice(), b"pear", b"apple"] {
                let headers = [Header {
                    name: b"X-Fruit",
                    value: fruit,
                }];
                let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(
                    tx.messages().len(),
                    usize::from(logs && fruit == b"apple"),
                    "{source}"
                );
            }
        }
    }
}

#[test]
fn implicit_metadata_preserves_invalid_and_unsupported_declarations() {
    for actions in [
        "msg:'apple'",
        "id:0,msg:'apple'",
        "id:248703,fruit:apple",
        "id:248703,phase:9,msg:'apple'",
        "id:248703,severity:fruit",
        "id:248703,t:fruit",
    ] {
        let source =
            format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"{actions}\"\n");
        assert!(Engine.load(&source).is_err(), "accepted {source}");
    }
    let unknown =
        "SecRuleEngine On\nSecRule UNKNOWN_FRUIT \"@streq apple\" \"id:248703,msg:'apple'\"\n";
    assert!(Engine.load(unknown).is_err(), "accepted {unknown}");
    let duplicate = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:248703\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:248703\"\n";
    assert!(Engine.load(duplicate).is_err());
}

#[test]
fn implicit_metadata_accepts_the_integrated_whole_tx_selector() {
    // #1192 added whole-TX support after this increment's original fork.
    // Keep the metadata-only admission coverage without restoring its old limit.
    let rules = Engine
        .load("SecRuleEngine On\nSecRule TX \"@streq apple\" \"id:248704,msg:'apple'\"\n")
        .unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(
            tx.messages().is_empty(),
            "a fresh TX collection has no fruit"
        );
    }
}
