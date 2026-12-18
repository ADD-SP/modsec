use modsec::{Engine, Outcome, Request};

#[test]
fn literal_get_regex_keeps_physical_name_in_context_tx_and_log() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@rx ^p\" \"id:263401,phase:1,pass,log,msg:'fruit',setvar:tx.name=%{MATCHED_VAR_NAME},logdata:'%{MATCHED_VAR}|%{MATCHED_VAR_NAME}|%{TX.name}'\"\n",
        ))
        .expect("ordinary literal query rule loads");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden?FrUiT=pear"));
    assert_eq!(
        tx.process_request_headers().expect("phase 1"),
        Outcome::Continue
    );
    let messages = tx.messages();
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0].logdata.as_deref(),
        Some("pear|ARGS_GET:FrUiT|ARGS_GET:FrUiT")
    );
    assert_eq!(
        tx.readback(b"TX:name").unwrap().unwrap()[0].bytes.as_ref(),
        b"ARGS_GET:FrUiT"
    );

    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/garden?FrUiT=apple"));
    assert_eq!(
        miss.process_request_headers().expect("phase 1"),
        Outcome::Continue
    );
    assert!(miss.messages().is_empty());
    assert_eq!(miss.readback(b"TX:name").unwrap(), None);
}

#[test]
fn literal_get_regex_reports_invalid_operator_at_load_time() {
    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@rx [\" \"id:263402,phase:1,pass,nolog\"\n",
        ))
        .expect_err("invalid ordinary regex is rejected while loading");
    assert!(!error.to_string().is_empty());
}
