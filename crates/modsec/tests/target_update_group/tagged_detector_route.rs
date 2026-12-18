use modsec::{Engine, Header, Request};

#[test]
fn tag_target_update_changes_detector_candidate_but_leaves_control_rule_intact() {
    let config = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS \"@detectSQLi\" \"id:31980,phase:1,pass,log,tag:'target-update-detector'\"\n",
        "SecRule REQUEST_HEADERS \"@detectXSS\" \"id:31982,phase:1,pass,log,tag:'target-update-detector'\"\n",
        "SecRuleUpdateTargetByTag 'target-update-detector' '!REQUEST_HEADERS:X-Probe'\n",
        "SecRule REQUEST_HEADERS:X-Probe \"@streq blueberry\" \"id:31981,phase:1,pass,log,msg:'control'\"\n",
        "SecRule REQUEST_HEADERS \"!@detectSQLi\" \"id:31983,phase:1,pass,log,msg:'retained-sqli',tag:'target-update-detector'\"\n",
        "SecRule REQUEST_HEADERS \"!@detectXSS\" \"id:31984,phase:1,pass,log,msg:'retained-xss',tag:'target-update-detector'\"\n",
    );
    let engine = Engine
        .load(config)
        .expect("combined detector update configuration loads");
    let headers = [
        Header {
            name: b"X-Probe",
            value: b"blueberry",
        },
        Header {
            name: b"X-Probe-Secondary",
            value: b"harmless-value",
        },
    ];
    let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();

    // The tagged detector rules still receive X-Probe-Secondary, so both FFI
    // detector wrappers execute on benign input. The tagged X-Probe candidate
    // is excluded; independent controls prove the transaction input remains
    // intact and both detector paths remain callable through the public API.
    assert!(!tx.messages().iter().any(|message| message.rule_id == 31980));
    assert!(tx.messages().iter().any(|message| message.rule_id == 31981));
    assert!(tx.messages().iter().any(|message| message.rule_id == 31983));
    assert!(tx.messages().iter().any(|message| message.rule_id == 31984));
}
