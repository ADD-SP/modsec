use modsec::{Engine, Header, Outcome, Request};

#[test]
fn unkeyed_header_candidate_setvar_effects_run_in_order_and_chain_once() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS \"@streq ripe\" \"id:92301,phase:1,pass,nolog,setvar:TX.hits=+1,chain\"\n",
            "SecRule TX:hits \"@streq 2\" \"nolog,setvar:TX.child=ran\"\n",
            "SecRule TX:hits \"@streq 2\" \"id:92302,phase:1,deny,status:429\"\n",
        ))
        .unwrap();
    let both = [
        Header {
            name: b"X-Fruit",
            value: b"ripe",
        },
        Header {
            name: b"x-fruit",
            value: b"ripe",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&both));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 92302
        }
    );
    assert_eq!(tx.tx_get("hits").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("child").unwrap(), Some(b"ran".as_slice()));

    let neither = [Header {
        name: b"X-Fruit",
        value: b"green",
    }];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&neither));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("hits").unwrap(), None);
    assert_eq!(tx.tx_get("child").unwrap(), None);
}

#[test]
fn unkeyed_request_header_direct_selection_retains_last_matching_candidate() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS \"@rx ^(pear|apple)$\" \"id:92311,phase:1,pass,nolog,setvar:TX.saved=%{MATCHED_VAR},setvar:TX.name=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:saved \"@streq pear\" \"id:92312,phase:1,deny,status:453\"\n",
    )).unwrap();
    let ab = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&ab));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 92312
        }
    );
    assert_eq!(tx.tx_get("saved").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(
        tx.tx_get("name").unwrap(),
        Some(b"REQUEST_HEADERS:x-fruit".as_slice())
    );

    let ba = [
        Header {
            name: b"x-fruit",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&ba));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("saved").unwrap(), Some(b"apple".as_slice()));
    assert_eq!(
        tx.tx_get("name").unwrap(),
        Some(b"REQUEST_HEADERS:X-Fruit".as_slice())
    );
}
