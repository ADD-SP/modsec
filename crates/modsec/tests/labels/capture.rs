use modsec::{Engine, Header, Outcome, Request};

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

#[test]
fn capture_is_visible_to_same_rule_setvar_before_or_after_capture_action() {
    for (id, actions) in [
        (20, "setvar:TX.saved=%{TX.1},capture"),
        (21, "capture,setvar:TX.saved=%{TX.1}"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:19,phase:1,pass,nolog,setvar:TX.1=earlier\"\nSecRule REQUEST_METHOD \"@rx (GET)\" \"id:{id},phase:1,pass,{actions}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("saved").unwrap(), Some(&b"GET"[..]));
        assert_eq!(tx.tx_get("1").unwrap(), Some(&b"GET"[..]));
    }
}

#[test]
fn capture_assignment_keeps_seed_on_no_match_and_isolated_across_transactions() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:22,phase:1,pass,nolog,setvar:TX.1=apple,setvar:TX.seen=plum"
SecRule REQUEST_METHOD "@rx ^(pear)$" "id:23,phase:1,pass,setvar:TX.seen=%{TX.1},capture"
"#,
        )
        .unwrap();

    for (method, expected_seen, expected_capture) in [
        ("pear", &b"pear"[..], Some(&b"pear"[..])),
        ("mango", &b"plum"[..], Some(&b"apple"[..])),
        ("pear", &b"pear"[..], Some(&b"pear"[..])),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.seen").unwrap(), Some(expected_seen));
        assert_eq!(tx.tx_get("TX.1").unwrap(), expected_capture);
    }

    let fresh_rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx ^(pear)$\" \"id:24,phase:1,pass,capture\"\n",
        )
        .unwrap();
    let mut fresh = fresh_rules.transaction(Request::new("mango"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("TX.1").unwrap(), None);
}

#[test]
fn mixed_collection_targets_preserve_capture_source_order() {
    let headers = [Header {
        name: b"X-Header",
        value: b"header",
    }];
    let scalar_first = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_METHOD|REQUEST_HEADERS|!REQUEST_HEADERS:X-Skip "@rx ^(GET|header)$" "id:11,phase:1,pass,capture""#, "\n",
        r#"SecRule TX:0 "@streq GET" "id:12,phase:1,deny,status:411""#, "\n",
    )).unwrap();
    assert_eq!(
        scalar_first
            .transaction(Request::new("GET").with_headers(&headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 411,
            rule_id: 12
        }
    );

    let collection_first = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_HEADERS|REQUEST_METHOD|!REQUEST_HEADERS:X-Skip "@rx ^(GET|header)$" "id:13,phase:1,pass,capture""#, "\n",
        r#"SecRule TX:0 "@streq header" "id:14,phase:1,deny,status:412""#, "\n",
    )).unwrap();
    assert_eq!(
        collection_first
            .transaction(Request::new("GET").with_headers(&headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 412,
            rule_id: 14
        }
    );
}

#[test]
fn args_before_headers_preserves_capture_source_order() {
    use modsec::Argument;
    let arguments = [Argument {
        name: b"x",
        value: b"arg",
    }];
    let headers = [Header {
        name: b"X-Header",
        value: b"header",
    }];
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule ARGS|REQUEST_HEADERS "@rx ^(arg|header)$" "id:15,phase:1,pass,capture""#,
            "\n",
            r#"SecRule TX:0 "@streq arg" "id:16,phase:1,deny,status:413""#,
            "\n",
        ))
        .unwrap();
    let request = Request::with_uri(b"GET", b"/?x=arg")
        .with_arguments(&arguments)
        .with_headers(&headers);
    assert_eq!(
        rules
            .transaction(request)
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 413,
            rule_id: 16
        }
    );
}
