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
fn resource_binding_rejects_empty_literal_but_accepts_computed_key() {
    let source = "SecRuleEngine On\nSecAction \"id:99010,phase:1,initcol:resource=,pass,nolog\"\n";
    assert!(Engine.load(source).is_err(), "accepted empty literal key");
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:99011,phase:1,setvar:tx.key=lime,initcol:resource=fruit-%{TX.key}-basket,pass,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("fruit-lime-basket"));
}

#[test]
fn computed_resource_key_rejects_non_tx_macros() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:99012,phase:1,initcol:resource=%{REQUEST_METHOD},pass,nolog\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
    assert_eq!(tx.resource_collection_key(), None);
}

#[test]
fn computed_resource_key_accepts_hyphenated_tx_rule_names() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:99013,phase:1,setvar:tx.fruit-label=red,initcol:resource=fruit-%{TX.fruit-label},pass,nolog\"\n",
        "SecAction \"id:99014,phase:1,setvar:tx.fruit-label=ripe,initcol:resource=%{TX.fruit-label}--basket,pass,nolog\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.resource_collection_key(), Some("ripe--basket"));
}
