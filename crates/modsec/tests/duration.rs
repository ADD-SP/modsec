use modsec::{Engine, Outcome, Request};

#[test]
fn duration_is_available_to_rules_and_keeps_native_decimal_shape() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule DURATION \"@rx ^[0-9]+\\.[0-9]{6}$\" \"id:9410,phase:1,deny,status:403\"\n")
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("pear"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { rule_id: 9410, .. }
        ));
        // A subsequent phase observes the same transaction's clock baseline.
        tx.process_request_body().unwrap();
    }
}

#[test]
fn duration_is_not_keyed_and_builtin_registration_is_reserved() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule DURATION:x \"@rx .*\" \"id:9411\"\n")
            .is_err()
    );
    #[derive(Debug)]
    struct Fake;
    impl modsec::Variable for Fake {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
    }
    let mut registry = modsec::VariableRegistry::new();
    assert!(registry.register("DURATION", Fake).is_err());
}

#[test]
fn duration_clock_failure_is_only_relevant_when_selected() {
    // A normal transaction is not made dependent on the DURATION clock read.
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9412,phase:1,pass\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}
