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
