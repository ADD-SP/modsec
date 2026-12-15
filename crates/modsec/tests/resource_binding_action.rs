use modsec::{Engine, Outcome, Request};

#[test]
fn resource_binding_is_transaction_local_and_only_activates_on_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99001,phase:1,initcol:resource=fruit-apple,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:99002,phase:1,initcol:resource=fruit-pear,pass,nolog\"\n",
    )).unwrap();
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.resource_collection_key(), None);
    let mut first = rules.transaction(Request::new("POST"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.resource_collection_key(), Some("fruit-apple"));
    assert_eq!(
        first
            .bind_resource(first.resource_collection_key().unwrap())
            .unwrap()
            .key(),
        "fruit-apple"
    );
    let mut other = rules.transaction(Request::new("PUT"));
    assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(other.resource_collection_key(), Some("fruit-pear"));
}

#[test]
fn resource_binding_rejects_nonliteral_or_empty_key_at_load() {
    for action in ["initcol:resource=", "initcol:resource=%{TX.key}"] {
        let source =
            format!("SecRuleEngine On\nSecAction \"id:99010,phase:1,{action},pass,nolog\"\n");
        assert!(Engine.load(&source).is_err(), "accepted {action}");
    }
}
