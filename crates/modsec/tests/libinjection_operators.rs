use modsec::{Engine, Outcome, Request};

#[test]
fn detection_operators_accept_byte_subjects_and_apply_rule_negation() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@detectSQLi\" \"id:29101,phase:1,deny,status:451\"\n",
            "SecRule REQUEST_METHOD \"@detectXSS\" \"id:29102,phase:1,deny,status:452\"\n",
        ))
        .unwrap();
    for method in [b"apple".as_slice(), b"pear", b"", b"\xff"] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }

    let negated = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"!@detectSQLi\" \"id:29103,phase:1,deny,status:453\"\n",
        ))
        .unwrap();
    let mut tx = negated.transaction(Request::with_uri(b"pear", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 29103
        }
    );
}

#[test]
fn detection_operator_names_are_reserved_and_case_insensitive() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@DETECTxss\" \"id:29104,phase:1,pass\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}
