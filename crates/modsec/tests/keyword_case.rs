use modsec::{Engine, Request};

#[test]
fn mixed_case_identifier_and_phase_are_recognized_without_rewriting_payloads() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"iD:93101,pHaSe:2,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecAction \"ID:93102,PHASE:2,pass,nolog,setvar:TX.action=pear\"\n",
        ))
        .unwrap();
    for (method, expected) in [("POST", Some(b"apple".as_slice())), ("GET", None)] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
        assert_eq!(tx.tx_get("TX.action").unwrap(), None);
        tx.process_request_body().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), expected);
        assert_eq!(tx.tx_get("TX.action").unwrap(), Some(b"pear".as_slice()));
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
fn mixed_case_keywords_work_in_ordered_labeled_sources() {
    use modsec::ConfigSource;
    let rules = Engine.load_sources(&[
        ConfigSource::new("first.conf", "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"iD:93111,pHaSe:1,pass,nolog,setvar:TX.fruit=apple\"\n"),
        ConfigSource::new("second.conf", "SecAction \"Id:93112,PhAsE:1,pass,nolog,setvar:TX.action=pear\"\n"),
    ]).unwrap();
    for (method, expected) in [("POST", Some(b"apple".as_slice())), ("GET", None)] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), expected);
        assert_eq!(tx.tx_get("TX.action").unwrap(), Some(b"pear".as_slice()));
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
    fs::write(&path, "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"iD:93121,pHaSe:1,pass,nolog,setvar:TX.fruit=apple\"\nSecAction \"ID:93122,PHASE:1,pass,nolog,setvar:TX.action=pear\"\n").unwrap();
    let result = Engine.load_file(&path);
    let _ = fs::remove_file(&path);
    let rules = result.unwrap();
    for (method, expected) in [("POST", Some(b"apple".as_slice())), ("GET", None)] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), expected);
        assert_eq!(tx.tx_get("TX.action").unwrap(), Some(b"pear".as_slice()));
    }
}
