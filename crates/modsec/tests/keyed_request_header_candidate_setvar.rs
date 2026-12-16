use modsec::{Engine, Header, Outcome, Request};

#[test]
fn keyed_header_candidate_setvar_retains_native_last_candidate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@rx ^(apple|pear)$\" \"id:92331,phase:1,pass,log,msg:'direct',logdata:'%{MATCHED_VAR}',setvar:TX.copy=%{MATCHED_VAR}\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    // Singular retained match metadata remains independently observable.
    assert_eq!(tx.message_logdata_bytes(0), Some(b"apple".as_slice()));
    // The native v3.0.17 selector applies per-candidate setvar effects in
    // reverse request order, so the first supplied duplicate is the final TX
    // value. This is independent of the retained forward MATCHED_VAR value.
    assert_eq!(tx.tx_get("copy").unwrap(), Some(b"apple".as_slice()));
}

#[test]
fn keyed_header_tx_replay_tracks_input_orientation_and_transformations() {
    for (headers, expected) in [
        (
            [
                Header {
                    name: b"X-Fruit",
                    value: b"APPLE",
                },
                Header {
                    name: b"x-fruit",
                    value: b"PEAR",
                },
            ],
            b"apple".as_slice(),
        ),
        (
            [
                Header {
                    name: b"x-fruit",
                    value: b"PEAR",
                },
                Header {
                    name: b"X-Fruit",
                    value: b"APPLE",
                },
            ],
            b"pear".as_slice(),
        ),
    ] {
        let rules = Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_HEADERS:x-fruit \"@rx ^(apple|pear)$\" \"id:92333,phase:1,pass,log,t:lowercase,setvar:TX.copy=%{MATCHED_VAR}\"\n",
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("copy").unwrap(), Some(expected));
    }
}

#[test]
fn keyed_header_replay_keeps_each_effect_name_paired_with_its_value() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:92335,phase:1,pass,nolog,setvar:TX.trace=start\"\n",
            "SecRule REQUEST_HEADERS:x-fruit \"@rx ^(apple|pear)$\" \"id:92336,phase:1,pass,log,t:none,setvar:'TX.trace=%{TX.trace}>%{MATCHED_VAR_NAME}~%{MATCHED_VAR}',setvar:TX.last_name=%{MATCHED_VAR_NAME},setvar:TX.last_value=%{MATCHED_VAR}\"\n",
        ))
        .unwrap();
    for (headers, expected_trace, expected_name, expected_value) in [
        (
            [
                Header {
                    name: b"X-Fruit",
                    value: b"apple",
                },
                Header {
                    name: b"x-fruit",
                    value: b"pear",
                },
            ],
            b"start>REQUEST_HEADERS:x-fruit~pear>REQUEST_HEADERS:X-Fruit~apple".as_slice(),
            b"REQUEST_HEADERS:X-Fruit".as_slice(),
            b"apple".as_slice(),
        ),
        (
            [
                Header {
                    name: b"x-fruit",
                    value: b"pear",
                },
                Header {
                    name: b"X-Fruit",
                    value: b"apple",
                },
            ],
            b"start>REQUEST_HEADERS:X-Fruit~apple>REQUEST_HEADERS:x-fruit~pear".as_slice(),
            b"REQUEST_HEADERS:x-fruit".as_slice(),
            b"pear".as_slice(),
        ),
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("trace").unwrap(), Some(expected_trace));
        assert_eq!(tx.tx_get("last_name").unwrap(), Some(expected_name));
        assert_eq!(tx.tx_get("last_value").unwrap(), Some(expected_value));
    }
}

#[test]
fn keyed_header_replay_composes_with_expanded_global_setvar_and_binding() {
    use modsec::collections::GlobalCollection;

    let globals = GlobalCollection::new();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:92351,phase:1,pass,nolog,initcol:global=fruit\"\n",
            "SecAction \"id:92352,phase:1,pass,nolog,setvar:TX.trace=start\"\n",
            "SecRule REQUEST_HEADERS:x-fruit \"@rx ^(apple|pear)$\" \"id:92353,phase:1,pass,log,t:none,setvar:'TX.trace=%{TX.trace}>%{MATCHED_VAR_NAME}~%{MATCHED_VAR}',setvar:GLOBAL.label=%{MATCHED_VAR}\"\n",
            "SecRule GLOBAL.label \"@streq apple\" \"id:92354,phase:1,deny,status:454,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&globals);
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 454,
            rule_id: 92354
        }
    );
    assert_eq!(
        tx.tx_get("trace").unwrap(),
        Some(b"start>REQUEST_HEADERS:x-fruit~pear>REQUEST_HEADERS:X-Fruit~apple".as_slice())
    );
    assert_eq!(
        globals.bind().get_for("fruit", "label").unwrap().as_deref(),
        Some(b"apple".as_slice())
    );
}

#[test]
fn keyed_header_replay_preserves_candidate_count_and_transaction_isolation() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:x-pear-basket \"@rx ^\" \"id:92334,phase:1,pass,log,t:none,setvar:TX.hits=+1,setvar:TX.copy=%{MATCHED_VAR}\"\n",
        ))
        .unwrap();
    let duplicates = [
        Header {
            name: b"X-Pear-Basket",
            value: b"Quince",
        },
        Header {
            name: b"x-PEAR-basket",
            value: b"Plum",
        },
        Header {
            name: b"X-pear-BASKET",
            value: b"Guava",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&duplicates));
    tx.process_request_headers().unwrap();
    // Candidate multiplicity remains three even though TX's final value is
    // selected by replay order rather than the singular retained match.
    assert_eq!(tx.tx_get("hits").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.tx_get("copy").unwrap(), Some(b"Quince".as_slice()));

    let single = [Header {
        name: b"x-PEAR-basket",
        value: b"Lychee",
    }];
    let mut fresh = rules.transaction(Request::new("GET").with_headers(&single));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("hits").unwrap(), Some(b"1".as_slice()));
    assert_eq!(fresh.tx_get("copy").unwrap(), Some(b"Lychee".as_slice()));

    let miss = [Header {
        name: b"X-Melon",
        value: b"Papaya",
    }];
    let mut fresh_miss = rules.transaction(Request::new("GET").with_headers(&miss));
    fresh_miss.process_request_headers().unwrap();
    assert_eq!(fresh_miss.tx_get("hits").unwrap(), None);
    assert_eq!(fresh_miss.tx_get("copy").unwrap(), None);
}
