use modsec::{Engine, Outcome, Request};

#[test]
fn capture_action_exports_byte_groups_for_following_rules_and_is_transaction_local() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@rx (P)(O)?ST" "id:1,phase:1,pass,capture"
SecRule TX:0 "@streq POST" "id:2,phase:1,pass,setvar:TX.seen=%{TX.1}"
"#,
        )
        .unwrap();
    let mut matched = rules.transaction(Request::new("POST"));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.tx_get("TX.0").unwrap(), Some(&b"POST"[..]));
    assert_eq!(matched.tx_get("TX.1").unwrap(), Some(&b"P"[..]));
    assert_eq!(matched.tx_get("TX.2").unwrap(), Some(&b"O"[..]));
    assert_eq!(matched.tx_get("TX.seen").unwrap(), Some(&b"P"[..]));

    let mut isolated = rules.transaction(Request::new("GET"));
    isolated.process_request_headers().unwrap();
    assert_eq!(isolated.tx_get("TX.0").unwrap(), None);
}

#[test]
fn capture_preserves_non_utf8_and_rejects_malformed_pattern() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx (.)\" \"id:1,phase:1,pass,capture\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(&[0xff][..], b""));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(&[0xff][..]));
    assert!(
        Engine
            .load(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx (\" \"id:1,phase:1,pass,capture\"\n"
            )
            .is_err()
    );
}

#[test]
fn tx_capture_uses_matched_bytes_even_if_an_earlier_action_mutates_tx() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:3,phase:1,pass,nolog,setvar:TX.source=abcdef"
SecRule TX:source "@rx (abcdef)" "id:4,phase:1,pass,setvar:TX.source=x,capture"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("TX.source").unwrap(), Some(&b"x"[..]));
    assert_eq!(tx.tx_get("TX.0").unwrap(), Some(&b"abcdef"[..]));
    assert_eq!(tx.tx_get("TX.1").unwrap(), Some(&b"abcdef"[..]));
}
