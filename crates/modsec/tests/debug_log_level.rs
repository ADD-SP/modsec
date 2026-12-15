use modsec::{Engine, Request};

#[test]
fn disabled_debug_level_loads_without_changing_rule_messages_or_host_delivery() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDebugLogLevel 0\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:51801,phase:1,pass,log,msg:'fruit retained'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().any(|m| {
        m.message
            .as_deref()
            .is_some_and(|s| s.contains("fruit retained"))
    }));
}

#[test]
fn debug_levels_other_than_measured_disabled_zero_are_rejected() {
    for setting in ["", "-1", "1", "9", "abc"] {
        let config = format!("SecDebugLogLevel {setting}\n");
        assert!(Engine.load(&config).is_err(), "accepted {setting:?}");
    }
}
