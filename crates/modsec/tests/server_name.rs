use modsec::{Engine, Outcome, Request};

fn rule(variable: &str, value: &str) -> String {
    format!(
        "SecRuleEngine On\nSecRule {variable} \"@streq {value}\" \"id:74321,phase:1,deny,status:403\"\n"
    )
}

#[test]
fn server_name_is_host_metadata_and_borrowed() {
    let name = b"example.invalid";
    let host_header = [modsec::Header {
        name: b"Host",
        value: b"different.invalid",
    }];
    let request = Request::with_uri(b"GET", b"/")
        .with_headers(&host_header)
        .with_server_name(name);
    let rules = Engine
        .load(&rule("SERVER_NAME", "example.invalid"))
        .unwrap();
    let tx = rules.transaction(request);
    assert_eq!(tx.server_name(), Some(name.as_slice()));
    assert_eq!(tx.request_headers()[0].value, b"different.invalid");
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
fn absent_server_name_does_not_match_or_affect_next_transaction() {
    let rules = Engine
        .load(&rule("SERVER_NAME", "example.invalid"))
        .unwrap();
    let mut absent = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(absent.server_name(), None);
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    let mut present =
        rules.transaction(Request::with_uri(b"GET", b"/").with_server_name(b"example.invalid"));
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
    let mut tx =
        rules.transaction(Request::with_uri(b"GET", b"/").with_server_name(b"example.invalid"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.tx_get("name").unwrap(),
        Some(b"example.invalid".as_slice())
    );
    assert!(Engine.load(&rule("SERVER_NAME:label", "x")).is_err());
    assert!(Engine.load("SecRuleEngine On\nSecRule SERVER_NAME \"@streq x\" \"id:74323,phase:1,deny,status:not-a-number\"\n").is_err());
}
