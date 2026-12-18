use modsec::{Engine, Header, Request};

#[test]
fn tag_target_update_changes_detector_candidate_but_leaves_control_rule_intact() {
    let config = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Probe \"@detectSQLi\" \"id:31980,phase:1,pass,log,tag:'target-update-detector'\"\n",
        "SecRuleUpdateTargetByTag 'target-update-detector' '!REQUEST_HEADERS:X-Probe'\n",
        "SecRule REQUEST_HEADERS:X-Probe \"@streq blueberry\" \"id:31981,phase:1,pass,log,msg:'control'\"\n",
    );
    let engine = Engine
        .load(config)
        .expect("combined detector update configuration loads");
    let headers = [Header {
        name: b"X-Probe",
        value: b"blueberry",
    }];
    let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();

    // The ordinary tagged detector rule no longer receives X-Probe as a
    // candidate, while an unrelated exact-match control still sees it.
    assert!(!tx.messages().iter().any(|message| message.rule_id == 31980));
    assert!(tx.messages().iter().any(|message| message.rule_id == 31981));
}
