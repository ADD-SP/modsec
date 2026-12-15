use modsec::{Engine, Outcome, Request};

fn rule(variable: &str, value: &str) -> String {
    format!(
        "SecRuleEngine On\nSecRule {variable} \"@streq {value}\" \"id:74321,phase:1,deny,status:403\"\n"
    )
}

#[test]
fn server_name_is_host_metadata_and_borrowed() {
    let host = b"example.invalid:8080";
    let host_header = [modsec::Header {
        name: b"Host",
        value: host,
    }];
    let request = Request::with_uri(b"GET", b"/")
        .with_headers(&host_header)
        .with_server_addr(b"different.invalid");
    let rules = Engine
        .load(&rule("SERVER_NAME", "example.invalid"))
        .unwrap();
    let tx = rules.transaction(request);
    assert_eq!(tx.server_name(), Some(b"example.invalid".as_slice()));
    assert_eq!(tx.server_addr(), Some(b"different.invalid".as_slice()));
    assert_eq!(tx.request_headers()[0].value, host);
    let mut tx = tx;
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 74321
        }
    );
}

#[test]
fn server_addr_remains_host_supplied_when_server_name_comes_from_host() {
    let host = b"example.invalid:8080";
    let host_header = [modsec::Header {
        name: b"Host",
        value: host,
    }];
    let request = Request::with_uri(b"GET", b"/")
        .with_headers(&host_header)
        .with_server_addr(b"192.0.2.20");
    assert_eq!(request.server_addr(), Some(b"192.0.2.20".as_slice()));
    assert_eq!(request.server_name(), Some(b"example.invalid".as_slice()));

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule SERVER_ADDR \"@streq 192.0.2.20\" \"id:74324,phase:1,pass,setvar:TX.addr=matched\"\n",
        "SecRule SERVER_NAME \"@streq example.invalid\" \"id:74325,phase:1,pass,setvar:TX.name=matched\"\n",
    )).unwrap();
    let mut tx = rules.transaction(request);
    assert_eq!(tx.server_addr(), Some(b"192.0.2.20".as_slice()));
    assert_eq!(tx.server_name(), Some(b"example.invalid".as_slice()));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("addr").unwrap(), Some(b"matched".as_slice()));
    assert_eq!(tx.tx_get("name").unwrap(), Some(b"matched".as_slice()));
}

#[test]
fn absent_server_name_does_not_match_or_affect_next_transaction() {
    let rules = Engine
        .load(&rule("SERVER_NAME", "example.invalid"))
        .unwrap();
    let mut absent = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(absent.server_name(), None);
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    let headers = [modsec::Header {
        name: b"Host",
        value: b"example.invalid",
    }];
    let mut present = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(
        present.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 74321
        }
    );
}

#[test]
fn server_name_macro_expands_and_invalid_selector_is_rejected() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:74322,phase:1,pass,setvar:TX.name=%{SERVER_NAME}\"\n").unwrap();
    let headers = [modsec::Header {
        name: b"Host",
        value: b"example.invalid",
    }];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.tx_get("name").unwrap(),
        Some(b"example.invalid".as_slice())
    );
    assert!(Engine.load(&rule("SERVER_NAME:label", "x")).is_err());
    assert!(Engine.load("SecRuleEngine On\nSecRule SERVER_NAME \"@streq x\" \"id:74323,phase:1,deny,status:not-a-number\"\n").is_err());
}
