use modsec::{Engine, Outcome, Request};

#[test]
fn rx_global_matches_and_captures_from_repeated_subject_without_leaking() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@rxGlobal (apple|pear)\" \"id:92101,phase:1,pass,capture,setvar:TX.hit=+1\"\n",
        "SecRule TX:0 \"@streq apple\" \"id:92102,phase:1,deny,status:409\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"apple pear"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 92102
        }
    );
    assert_eq!(tx.tx_get("TX.hit").unwrap(), Some(&b"1"[..]));

    let mut tx = rules.transaction(Request::with_uri(b"GET", b"plum"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.hit").unwrap(), None);
}

#[test]
fn rx_global_empty_operand_is_valid_and_malformed_pattern_fails_load() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rxGlobal\" \"id:92103,phase:1,deny,status:410\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 410,
            rule_id: 92103
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rxGlobal (\" \"id:92104,phase:1,pass\"\n").is_err());
}

#[test]
fn rx_global_resolves_ordinary_transaction_pattern_and_keeps_literal_control() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:92105,phase:1,pass,nolog,setvar:TX.pattern=^apple$\"\n",
            "SecRule TX:label \"@rxGlobal %{TX.pattern}\" \"id:92106,phase:1,deny,status:411\"\n",
        ))
        .unwrap();
    for (label, expected) in [
        (
            b"apple".as_slice(),
            Outcome::Deny {
                status: 411,
                rule_id: 92106,
            },
        ),
        (b"pear".as_slice(), Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        tx.tx_set("label", label).unwrap();
        assert_eq!(tx.process_request_headers().unwrap(), expected);
        assert_eq!(tx.tx_get("pattern").unwrap(), Some(b"^apple$".as_slice()));
        assert_eq!(tx.tx_get("label").unwrap(), Some(label));
    }
}
