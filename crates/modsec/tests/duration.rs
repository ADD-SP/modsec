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
fn ordinary_retained_text_matches_native_fruit_controls() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /apple\" \"id:112301,phase:1,pass,log,msg:'apple %{DURATION}',logdata:'apple %{DURATION}'\"\n",
        "SecRule REQUEST_URI \"@streq /apple\" \"id:112302,phase:1,pass,log,msg:'banana %{duration}'\"\n",
        "SecRule REQUEST_URI \"@streq /apple\" \"id:112303,phase:1,pass,log,logdata:'cherry %{DURATION}'\"\n",
        "SecRule REQUEST_URI \"@streq /apple\" \"id:112304,phase:1,pass,log,msg:'date DURATION',logdata:'date DURATION'\"\n",
        "SecRule REQUEST_URI \"@streq /apple\" \"id:112305,phase:1,pass\"\n",
    )).unwrap();
    for uri in [b"/apple".as_slice(), b"/apple".as_slice()] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert_eq!(
            messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [112301, 112302, 112303, 112304, 112305]
        );
        for (text, prefix) in [
            (messages[0].message.as_deref(), "apple "),
            (messages[0].logdata.as_deref(), "apple "),
            (messages[1].message.as_deref(), "banana "),
            (messages[2].logdata.as_deref(), "cherry "),
        ] {
            let value = text.unwrap().strip_prefix(prefix).unwrap();
            let (whole, frac) = value.split_once('.').unwrap();
            assert!(!whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit()));
            assert_eq!(frac.len(), 6);
            assert!(frac.bytes().all(|b| b.is_ascii_digit()));
        }
        assert_eq!(messages[1].logdata, None);
        assert_eq!(messages[2].message, None);
        assert_eq!(messages[3].message.as_deref(), Some("date DURATION"));
        assert_eq!(messages[3].logdata.as_deref(), Some("date DURATION"));
        assert_eq!(messages[4].message, None);
        assert_eq!(messages[4].logdata, None);
    }
    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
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
