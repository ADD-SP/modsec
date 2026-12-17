use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_nested_quoted_logdata_loads_runs_and_retains_value() {
    let source = concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_METHOD "@streq GET" "id:244501,phase:1,pass,log,msg:'fruit',logdata:"pear label""#,
        "\n",
    );
    let rules = Engine
        .load(source)
        .expect("quoted ordinary logdata should load");
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let msg = tx.messages().iter().find(|m| m.rule_id == 244501).unwrap();
    assert_eq!(msg.message.as_deref(), Some("fruit"));
    assert_eq!(msg.logdata.as_deref(), Some("pear label"));
}

#[test]
fn unrelated_nested_message_quote_remains_rejected() {
    let source = concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_METHOD "@streq GET" "id:244502,phase:1,pass,msg:"pear label""#,
        "\n",
    );
    assert!(Engine.load(source).is_err());
}
