use modsec::{Engine, Header, Outcome, Request};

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
fn missing_header_and_malformed_macro_are_errors_not_silent_expansions() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:91203,phase:1,pass,setvar:TX.value=%{REQUEST_HEADERS.X-Fruit}\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
    let malformed = Engine.load("SecRuleEngine On\nSecAction \"id:91204,phase:1,pass,setvar:TX.value=%{REQUEST_HEADERS.}\"\n").unwrap();
    let mut malformed_tx = malformed.transaction(Request::new("GET"));
    assert!(malformed_tx.process_request_headers().is_err());
}

#[test]
fn duplicate_header_macro_uses_first_value_in_borrowed_header_order() {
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
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"pear".as_slice()));
}
