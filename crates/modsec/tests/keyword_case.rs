use modsec::{Engine, Request};

#[test]
fn mixed_case_identifier_and_phase_are_recognized_without_rewriting_payloads() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"iD:93101,pHaSe:2,pass,log,msg:'Apple-ID-PHASE',logdata:'Pear-iD-pHaSe'\"\n",
            "SecAction \"ID:93102,PHASE:2,pass,log,msg:'Plum-ID-PHASE',logdata:'Peach-iD-pHaSe'\"\n",
        ))
        .unwrap();
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        let messages = tx.messages();
        assert_eq!(
            messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            if method == "POST" {
                vec![93101, 93102]
            } else {
                vec![93102]
            }
        );
        assert_eq!(
            messages.last().and_then(|m| m.message.as_deref()),
            Some("Plum-ID-PHASE")
        );
        if method == "POST" {
            assert_eq!(messages[0].message.as_deref(), Some("Apple-ID-PHASE"));
        }
    }
}

#[test]
fn unknown_action_names_remain_rejected() {
    for source in [
        "SecRuleEngine On\nSecAction \"IDENTIFIER:93103,phase:1,pass\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:93104,PHASEX:1,pass\"\n",
    ] {
        assert!(Engine.load(source).is_err(), "accepted {source:?}");
    }
}

#[test]
fn lowercase_controls_have_the_same_retained_effect() {
    let mixed = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"iD:93105,pHaSe:1,pass,log,msg:'Apple-ID-PHASE'\"\nSecAction \"ID:93106,PHASE:1,pass,log,msg:'Plum-ID-PHASE'\"\n")
        .unwrap();
    let lower = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:93105,phase:1,pass,log,msg:'Apple-ID-PHASE'\"\nSecAction \"id:93106,phase:1,pass,log,msg:'Plum-ID-PHASE'\"\n")
        .unwrap();
    for method in ["POST", "GET"] {
        let mut mixed_tx = mixed.transaction(Request::new(method));
        mixed_tx.process_request_headers().unwrap();
        let mixed_messages = mixed_tx
            .messages()
            .iter()
            .map(|message| (message.rule_id, message.message.clone()))
            .collect::<Vec<_>>();
        let mut lower_tx = lower.transaction(Request::new(method));
        lower_tx.process_request_headers().unwrap();
        let lower_messages = lower_tx
            .messages()
            .iter()
            .map(|message| (message.rule_id, message.message.clone()))
            .collect::<Vec<_>>();
        assert_eq!(mixed_messages, lower_messages);
    }
}

#[test]
fn mixed_case_keywords_work_in_ordered_labeled_sources() {
    use modsec::ConfigSource;
    let rules = Engine.load_sources(&[
        ConfigSource::new("first.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"iD:93111,pHaSe:1,pass,log,msg:'Apple-ID-PHASE'\"\n"),
        ConfigSource::new("second.conf", "SecAction \"Id:93112,PhAsE:1,pass,log,msg:'Plum-ID-PHASE'\"\n"),
    ]).unwrap();
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            if method == "POST" {
                vec![93111, 93112]
            } else {
                vec![93112]
            }
        );
    }
}

#[test]
fn mixed_case_keywords_work_through_file_loader() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "modsec-keyword-case-{}-{unique}.conf",
        std::process::id()
    ));
    fs::write(&path, "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"iD:93121,pHaSe:1,pass,log,msg:'Apple-ID-PHASE'\"\nSecAction \"ID:93122,PHASE:1,pass,log,msg:'Plum-ID-PHASE'\"\n").unwrap();
    let result = Engine.load_file(&path);
    let _ = fs::remove_file(&path);
    let rules = result.unwrap();
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            if method == "POST" {
                vec![93121, 93122]
            } else {
                vec![93122]
            }
        );
    }
}
