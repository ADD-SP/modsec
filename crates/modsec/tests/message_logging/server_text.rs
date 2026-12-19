use modsec::{Engine, Request, ServerLogTextError};

#[test]
fn ordinary_text_has_actual_identity_match_origin_and_bytes() {
    let rules = Engine.load_with_source(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8731,phase:1,pass,log,msg:'pear',logdata:'apple',tag:'fruit'\"\n",
    ), "garden.conf").unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/basket?fruit=pear").with_server_addr(b"192.0.2.4"),
    );
    tx.process_request_headers().unwrap();
    let text = String::from_utf8(tx.ordinary_server_log_text().unwrap()).unwrap();
    assert!(text.starts_with("ModSecurity: Warning. Matched \"Operator `StrEq' with parameter `GET' against variable `REQUEST_METHOD' (Value: `GET' )"), "{text}");
    for field in [
        "[file \"garden.conf\"]",
        "[line \"2\"]",
        "[id \"8731\"]",
        "[msg \"pear\"]",
        "[data \"apple\"]",
        "[tag \"fruit\"]",
        "[hostname \"192.0.2.4\"]",
        "[uri \"/basket\"]",
        "[ref \"v0,3\"]",
    ] {
        assert!(text.contains(field), "missing {field}: {text}");
    }
    assert!(text.contains(&format!("[unique_id \"{}\"]", tx.observer_transaction_id())));
    assert_eq!(text.lines().count(), 1);
    let records = tx.ordinary_log_records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].transaction_id, tx.observer_transaction_id());
    assert_eq!((records[0].phase, records[0].rule_id), (1, 8731));
    assert_eq!(records[0].message, Some(b"pear".as_slice()));
    assert_eq!(records[0].data, Some(b"apple".as_slice()));
    assert_eq!(records[0].origin.unwrap().line, 2);
    let mut other = rules.transaction(Request::new("POST"));
    other.process_request_headers().unwrap();
    assert!(other.ordinary_server_log_text().unwrap().is_empty());
}

#[test]
fn log_gate_and_whole_stream_errors_are_not_partial_success() {
    for (actions, expected) in [
        ("pass,nolog", None),
        (
            "deny,status:403,log",
            Some(ServerLogTextError::Disruptive { occurrence: 0 }),
        ),
    ] {
        let rules = Engine
            .load_with_source(
                &format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:8732,phase:1,{actions}\""),
                "garden.conf",
            )
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        match expected {
            None => assert!(tx.ordinary_server_log_text().unwrap().is_empty()),
            Some(error) => assert_eq!(tx.ordinary_server_log_text(), Err(error)),
        }
    }
    let rules = Engine
        .load_with_source(
            "SecRule REQUEST_METHOD \"@rx GET\" \"id:8733,phase:1,pass,log\"",
            "garden.conf",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.ordinary_server_log_text(),
        Err(ServerLogTextError::UnsupportedMatch { occurrence: 0 })
    );
}

#[test]
fn unconditional_records_keep_real_empty_explanation_and_limit_data() {
    let long = "x".repeat(201);
    let source = format!(
        "SecRuleEngine On\nSecAction \"id:8734,phase:1,pass,log,msg:'pear',logdata:'{long}'\"\n"
    );
    let rules = Engine.load_with_source(&source, "garden.conf").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let text = String::from_utf8(tx.ordinary_server_log_text().unwrap()).unwrap();
    assert!(text.starts_with("ModSecurity: Warning.  [file"), "{text}");
    assert!(text.contains(&format!(
        "[data \"{} (1 characters omitted)\"]",
        "x".repeat(200)
    )));
    assert!(text.contains("[ref \"\"]"));
    let no_source = Engine.load(&source).unwrap();
    let mut tx = no_source.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.ordinary_server_log_text(),
        Err(ServerLogTextError::MissingFacts { occurrence: 0 })
    );
}

#[test]
fn redirect_composition_preserves_unconditional_facts_without_partial_text() {
    let rules = Engine.load_with_source(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:8740,phase:1,pass,log,msg:'before'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8741,phase:1,redirect:'/basket',log,msg:'redirect'\"\n",
    ), "garden.conf").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Redirect { rule_id: 8741, .. }
    ));
    assert_eq!(tx.retained_messages().len(), 2);
    assert_eq!(
        tx.ordinary_server_log_text(),
        Err(ServerLogTextError::Disruptive { occurrence: 1 })
    );
    let mut other = rules.transaction(Request::new("POST"));
    other.process_request_headers().unwrap();
    let text = String::from_utf8(other.ordinary_server_log_text().unwrap()).unwrap();
    assert!(text.starts_with("ModSecurity: Warning.  [file"));
    assert!(text.contains("[msg \"before\"]"));
    assert_eq!(text.lines().count(), 1);
}
