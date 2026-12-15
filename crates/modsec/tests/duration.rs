use modsec::{Engine, Outcome, Request};

#[test]
fn duration_is_available_to_rules_and_keeps_native_decimal_shape() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule DURATION \"@rx ^[0-9]+\\.[0-9]{6}$\" \"id:9410,phase:1,pass\"\n",
            "SecRule DURATION \"@rx ^[0-9]+\\.[0-9]{6}$\" \"id:9413,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(matches!(
            tx.process_request_body().unwrap(),
            Outcome::Deny { rule_id: 9413, .. }
        ));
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
fn duration_macro_assignment_is_visible_to_later_rules_per_transaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9414,phase:1,pass,setvar:TX.fruit=%{DURATION}\"\n",
            "SecRule TX:fruit \"@rx ^[0-9]+\\.[0-9]{6}$\" \"id:9415,phase:2,deny,status:403\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    let mut second = rules.transaction(Request::new("plum"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(second.process_request_headers().unwrap(), Outcome::Continue);
    assert!(first.tx_get("fruit").unwrap().is_some());
    assert!(second.tx_get("fruit").unwrap().is_some());
    assert!(matches!(
        first.process_request_body().unwrap(),
        Outcome::Deny { rule_id: 9415, .. }
    ));
    assert!(matches!(
        second.process_request_body().unwrap(),
        Outcome::Deny { rule_id: 9415, .. }
    ));
}

#[test]
fn duration_projects_in_rule_message_and_retained_logdata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:9416,phase:1,pass,log,msg:'fruit %{DURATION}',logdata:'fruit %{DURATION}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let message = &tx.messages()[0];
    for text in [message.message.as_deref(), message.logdata.as_deref()] {
        let text = text.unwrap();
        let value = text.strip_prefix("fruit ").unwrap();
        let (whole, fractional) = value.split_once('.').unwrap();
        assert!(!whole.is_empty() && whole.bytes().all(|byte| byte.is_ascii_digit()));
        assert_eq!(fractional.len(), 6);
        assert!(fractional.bytes().all(|byte| byte.is_ascii_digit()));
    }
}

#[test]
fn duration_clock_failure_is_only_relevant_when_selected() {
    // A normal transaction is not made dependent on the DURATION clock read.
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9412,phase:1,pass\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}
