use modsec::{Engine, Request};

#[test]
fn transaction_resource_binding_uses_ruleset_store_and_isolates_scopes() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let clone = rules.clone();
    let other = Engine.load("SecRuleEngine On\n").unwrap();

    let first = rules.transaction(Request::new("GET"));
    let binding = first.bind_resource("fruit").unwrap();
    binding.set("color", b"red".as_slice()).unwrap();
    assert_eq!(binding.key(), "fruit");

    let second = clone.transaction(Request::new("GET"));
    assert_eq!(
        second.bind_resource("fruit").unwrap().get("color").unwrap(),
        Some(b"red".to_vec())
    );
    second
        .bind_resource("fruit")
        .unwrap()
        .set("color", b"green".as_slice())
        .unwrap();
    assert_eq!(binding.get("color").unwrap(), Some(b"green".to_vec()));

    assert_eq!(
        second
            .bind_resource("vegetable")
            .unwrap()
            .get("color")
            .unwrap(),
        None
    );
    assert_eq!(
        other
            .transaction(Request::new("GET"))
            .bind_resource("fruit")
            .unwrap()
            .get("color")
            .unwrap(),
        None
    );
    assert_eq!(
        first.bind_resource("").unwrap_err(),
        modsec::collections::ResourceBindingError::EmptyKey
    );
}
