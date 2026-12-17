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

#[test]
fn supplied_original_quoted_logdata_records_load_and_match_locally() {
    let originals = [
        concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@unconditionalMatch" "phase:1,id:10004,log,pass,msg:'test',logdata:"\"Method\" : \"%{REQUEST_METHOD}\", \"Protocol\" : \"%{REQUEST_PROTOCOL}\"""#,
            "\n",
        ),
        concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@unconditionalMatch" "phase:1,id:10006,log,pass,logdata:"value=%{REQUEST_METHOD}\\\"end""#,
            "\n",
        ),
    ];
    for (source, id) in originals.into_iter().zip([10004, 10006]) {
        let rules = Engine
            .load(source)
            .expect("supplied ordinary label record loads");
        let mut tx = rules.transaction(Request::new("GET").with_protocol(b"HTTP/1.1"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let message = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == id)
            .expect("supplied ordinary label record matches");
        let expected = match id {
            10004 => r#"\"Method\" : \"GET\", \"Protocol\" : \"HTTP/1.1\""#,
            10006 => r#"value=GET\\\"end"#,
            _ => unreachable!("only the two supplied IDs are used"),
        };
        assert_eq!(message.logdata.as_deref(), Some(expected));
    }
}
