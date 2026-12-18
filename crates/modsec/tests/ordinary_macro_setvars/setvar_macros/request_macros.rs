use modsec::{Engine, Header, Outcome, Request};

#[test]
fn request_line_and_decoded_uri_macros_feed_later_tx_predicates_and_are_isolated() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91220,phase:1,pass,nolog,setvar:TX.line=%{REQUEST_LINE},setvar:TX.uri=%{REQUEST_URI}\"\n",
        "SecRule TX:line \"@streq GET /fruit?ripe=1 HTTP/1.1\" \"id:91221,phase:1,deny,status:419\"\n",
    )).unwrap();
    let mut first =
        rules.transaction(Request::with_uri(b"GET", b"/fruit?ripe=1").with_protocol(b"1.1"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 91221
        }
    );
    assert_eq!(
        first.tx_get("uri").unwrap(),
        Some(b"/fruit?ripe=1".as_slice())
    );

    let mut explicit = rules.transaction(
        Request::with_uri(b"GET", b"/other")
            .with_protocol(b"1.1")
            .with_request_line(b"RAW SUPPLIED LINE"),
    );
    assert_eq!(
        explicit.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        explicit.tx_get("line").unwrap(),
        Some(b"RAW SUPPLIED LINE".as_slice())
    );
    let mut no_protocol = rules.transaction(Request::with_uri(b"GET", b"/other"));
    assert!(no_protocol.process_request_headers().is_err());
    assert_eq!(
        first.tx_get("line").unwrap(),
        Some(b"GET /fruit?ripe=1 HTTP/1.1".as_slice())
    );
}

#[test]
fn setvar_request_header_and_remote_address_macros_use_each_borrowed_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:91201,phase:1,pass,nolog,setvar:TX.color=%{REQUEST_HEADERS.X-Fruit},setvar:TX.peer=%{REMOTE_ADDR}\"\n",
        "SecRule TX:color \"@streq plum\" \"id:91202,phase:1,deny,status:419\"\n",
    )).unwrap();
    let h1 = [Header {
        name: b"X-Fruit",
        value: b"plum",
    }];
    let mut first = rules.transaction(
        Request::with_uri(b"GET", b"/")
            .with_headers(&h1)
            .with_remote_addr(b"192.0.2.17"),
    );
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 91202
        }
    );
    assert_eq!(
        first.tx_get("peer").unwrap(),
        Some(b"192.0.2.17".as_slice())
    );

    let h2 = [Header {
        name: b"x-fruit",
        value: b"",
    }];
    let mut second = rules.transaction(
        Request::with_uri(b"GET", b"/")
            .with_headers(&h2)
            .with_remote_addr(b"2001:db8::17"),
    );
    assert_eq!(second.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(second.tx_get("color").unwrap(), Some(b"".as_slice()));
    assert_eq!(
        second.tx_get("peer").unwrap(),
        Some(b"2001:db8::17".as_slice())
    );
}

#[test]
fn absent_header_expands_empty_between_literals_but_malformed_macros_error() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:91203,phase:1,pass,setvar:TX.value=left%{REQUEST_HEADERS.X-Fruit}right\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"leftright".as_slice()));

    // The alternate documented header selector delimiter has the same
    // absent-field behavior; this does not generalize to unknown references.
    let colon = Engine.load("SecRuleEngine On\nSecAction \"id:91209,phase:1,pass,setvar:TX.value=left%{REQUEST_HEADERS:X-Fruit}right\"\n").unwrap();
    let mut tx = colon.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"leftright".as_slice()));

    let empty = [Header {
        name: b"X-Fruit",
        value: b"",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&empty));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"leftright".as_slice()));

    let malformed = Engine.load("SecRuleEngine On\nSecAction \"id:91204,phase:1,pass,setvar:TX.value=%{REQUEST_HEADERS.}\"\n").unwrap_err();
    assert_eq!(malformed.line(), 2);
    let unknown = Engine.load("SecRuleEngine On\nSecAction \"id:91208,phase:1,pass,setvar:TX.value=left%{UNKNOWN}right\"\n").unwrap_err();
    assert_eq!(unknown.line(), 2);

    let missing_tx = Engine.load("SecRuleEngine On\nSecAction \"id:91210,phase:1,pass,setvar:TX.value=left%{TX.unset}right\"\n").unwrap();
    let mut missing_tx = missing_tx.transaction(Request::new("GET"));
    assert_eq!(
        missing_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        missing_tx.tx_get("value").unwrap(),
        Some(b"leftright".as_slice())
    );
}

#[test]
fn malformed_known_header_macro_is_rejected_at_load_for_tx_and_resource_assignments() {
    let tx = Engine.load(
        "SecRuleEngine On\nSecAction \"id:295800,phase:1,pass,nolog,setvar:TX.value=%{REQUEST_HEADERS.}\"\n",
    ).unwrap_err();
    assert_eq!(tx.line(), 2);

    let resource = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:295820,phase:1,pass,nolog,initcol:resource=orchard\"\n",
        "SecAction \"id:295821,phase:1,pass,nolog,setvar:RESOURCE.payload=%{REQUEST_HEADERS.}\"\n",
    )).unwrap_err();
    assert_eq!(resource.line(), 3);

    // Well-formed keyed macros and bare TX values remain accepted.
    Engine.load("SecRuleEngine On\nSecAction \"id:295822,phase:1,pass,nolog,setvar:TX.value=%{REQUEST_HEADERS.X-Fruit}\"\n").unwrap();
}

#[test]
fn duplicate_header_macro_uses_last_case_insensitive_value_without_changing_collection_rules() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:91205,phase:1,pass,setvar:TX.value=%{REQUEST_HEADERS.X-Fruit}\"\n").unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"x-fruit",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"plum".as_slice()));

    // Same spelling follows the same last-field rule. Reversing insertion order
    // changes only the selected macro value, not the multivalue variable API.
    let same_case = [
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
    ];
    let mut same = rules.transaction(Request::new("GET").with_headers(&same_case));
    same.process_request_headers().unwrap();
    assert_eq!(same.tx_get("value").unwrap(), Some(b"plum".as_slice()));

    let reversed = [
        Header {
            name: b"x-fruit",
            value: b"plum",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let mut fresh = rules.transaction(Request::new("GET").with_headers(&reversed));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("value").unwrap(), Some(b"pear".as_slice()));
}

#[test]
fn sec_rule_setvar_header_macro_uses_same_last_duplicate_lookup() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:91206,phase:1,pass,nolog,setvar:TX.fruit=%{REQUEST_HEADERS.X-Fruit}\"\n",
        "SecRule TX:fruit \"@streq plum\" \"id:91207,phase:1,deny,status:427\"\n",
    )).unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"x-fruit",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 427,
            rule_id: 91207
        }
    );
}
