use modsec::{Engine, Header, Outcome, Request};

#[test]
fn keyed_header_candidate_setvar_retains_last_replayed_value() {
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
    assert_eq!(tx.tx_get("copy").unwrap(), Some(b"pear".as_slice()));
}
