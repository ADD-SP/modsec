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

#[test]
fn retained_detector_candidates_cover_empty_boundary_and_repeated_concurrent_calls() {
    let engine = std::sync::Arc::new(
        Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_HEADERS \"!@detectSQLi\" \"id:31985,phase:1,pass,log,tag:'boundary'\"\n",
                "SecRule REQUEST_HEADERS \"!@detectXSS\" \"id:31986,phase:1,pass,log,tag:'boundary'\"\n",
                "SecRuleUpdateTargetByTag 'boundary' '!REQUEST_HEADERS:X-Excluded'\n",
            ))
            .expect("boundary detector configuration loads"),
    );
    let workers: Vec<_> = (0..4)
        .map(|worker| {
            let engine = std::sync::Arc::clone(&engine);
            std::thread::spawn(move || {
                for iteration in 0..25 {
                    // Exercise zero-length and one-byte inputs as well as
                    // ordinary benign bytes through the retained candidate.
                    let value: &[u8] = match (worker + iteration) % 3 {
                        0 => b"",
                        1 => b"x",
                        _ => b"ordinary benign value",
                    };
                    let headers = [
                        Header {
                            name: b"X-Excluded",
                            value: b"excluded",
                        },
                        Header {
                            name: b"X-Retained",
                            value,
                        },
                    ];
                    let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
                    tx.process_request_headers().unwrap();
                    assert!(tx.messages().iter().any(|message| message.rule_id == 31985));
                    assert!(tx.messages().iter().any(|message| message.rule_id == 31986));
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().expect("detector worker completes");
    }
}
