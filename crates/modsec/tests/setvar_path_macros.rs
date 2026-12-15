use modsec::{Engine, Outcome, Request};

#[test]
fn filename_and_basename_assignment_macros_feed_later_label_rules() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:91301,phase:1,pass,nolog,setvar:TX.filename=%{REQUEST_FILENAME},setvar:TX.basename=%{REQUEST_BASENAME}\"\n",
            "SecRule TX:filename \"@streq /fruit/apple\" \"id:91302,phase:1,pass,nolog,setvar:TX.filename_ok=1\"\n",
            "SecRule TX:basename \"@streq apple\" \"id:91303,phase:1,deny,status:431\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit/apple?color=red"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 91303
        }
    );
    assert_eq!(
        tx.tx_get("filename").unwrap(),
        Some(b"/fruit/apple".as_slice())
    );
    assert_eq!(tx.tx_get("filename_ok").unwrap(), Some(b"1".as_slice()));
}

#[test]
fn empty_and_absent_basename_expand_empty_and_transactions_do_not_leak() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91304,phase:1,pass,nolog,setvar:TX.filename=%{REQUEST_FILENAME},setvar:TX.basename=%{REQUEST_BASENAME}\"\n",
    )).unwrap();
    for uri in [b"/".as_slice(), b"/fruit/".as_slice()] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("filename").unwrap(), Some(uri));
        assert_eq!(tx.tx_get("basename").unwrap(), Some(b"".as_slice()));
    }
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("filename").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("basename").unwrap(), Some(b"".as_slice()));
}

#[test]
fn error_and_repeated_transactions_preserve_isolation() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91305,phase:1,pass,nolog,setvar:TX.filename=%{REQUEST_FILENAME},setvar:TX.basename=%{REQUEST_BASENAME}\"\n",
    )).unwrap();
    let mut first = rules.transaction(Request::with_uri(b"GET", b"/fruit/apple"));
    first.process_request_headers().unwrap();
    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(missing.tx_get("filename").unwrap(), Some(b"".as_slice()));
    let mut last = rules.transaction(Request::with_uri(b"GET", b"/fruit/pear"));
    last.process_request_headers().unwrap();
    assert_eq!(last.tx_get("basename").unwrap(), Some(b"pear".as_slice()));
}
