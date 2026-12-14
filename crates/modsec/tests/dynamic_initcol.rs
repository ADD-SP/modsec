use modsec::{Engine, Outcome, Request};

#[test]
fn matched_dynamic_initcol_binds_expanded_remote_address_and_persists_by_key() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:912001,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog"
"#,
        )
        .unwrap();

    let mut miss = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.71"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.ip_collection_key(), None);

    let mut first = rules.transaction(Request::new("POST").with_remote_addr(b"192.0.2.71"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.ip_collection_key(), Some("192.0.2.71"));

    let mut separate = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.72"));
    assert_eq!(
        separate.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(separate.ip_collection_key(), None);

    let mut later = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.71"));
    assert_eq!(later.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(later.ip_collection_key(), None);
}

#[test]
fn dynamic_initcol_rejects_empty_macro_input_at_load_but_accepts_macro() {
    assert!(Engine.load(
        "SecRuleEngine On\nSecAction \"id:912010,phase:1,initcol:ip=%{REMOTE_ADDR},pass,nolog\"\n"
    ).is_ok());
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:912011,phase:1,initcol:ip=,pass,nolog\"\n")
            .is_err()
    );
}
