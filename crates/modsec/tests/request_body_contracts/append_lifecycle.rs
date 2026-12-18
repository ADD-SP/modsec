use modsec::{
    Engine, Header, Outcome, Request, RequestBodyAttachError, RequestBodyBuffer, TransactionError,
};

fn config(action: &str) -> String {
    format!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 8\n{action}\n\
    SecAction \"id:288501,phase:2,pass,log,msg:'body=%{{REQUEST_BODY}} inbound=%{{INBOUND_DATA_ERROR}} error=%{{REQBODY_ERROR}}',setvar:tx.bodyphase=1\"\n\
    SecRule REQUEST_BODY \"@streq banana\" \"id:288502,phase:2,pass,setvar:tx.fruit=1\"\n\
    SecAction \"id:288503,phase:3,pass,log,msg:'later=%{{REQUEST_BODY}} inbound=%{{INBOUND_DATA_ERROR}} error=%{{REQBODY_ERROR}}'\"\n"
    )
}

#[test]
fn ordinary_whole_split_crossing_and_prior_prefix() {
    let cases: &[(&str, &[&[u8]])] = &[
        ("whole", &[b"banana"]),
        ("split", &[b"ba", b"na", b"na"]),
        ("split-empty", &[b"ba", b"", b"nana"]),
        ("empty", &[b""]),
        ("absent", &[]),
        ("exact", &[b"bananaaa"]),
        ("exact-split", &[b"bana", b"naaa"]),
        ("beyond-whole", &[b"bananaaaa"]),
        ("beyond-split", &[b"bana", b"naaaa"]),
        ("beyond-exact", &[b"bananaaa", b"a"]),
        ("after-reject-fits", &[b"bana", b"naaaa", b"na"]),
    ];
    for action in [
        "SecRequestBodyLimitAction Reject",
        "SecRequestBodyLimitAction ProcessPartial",
        "",
    ] {
        let rules = Engine.load(&config(action)).unwrap();
        let partial = action.ends_with("ProcessPartial");
        for &(name, pieces) in cases {
            let headers = [Header {
                name: b"Content-Type",
                value: b"text/plain",
            }];
            let mut storage = RequestBodyBuffer::new();
            let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
            tx.process_request_headers().unwrap();
            let mut input = tx.begin_request_body_append(&mut storage).unwrap();
            let mut expected = Vec::new();
            let mut overflow = false;
            for piece in pieces {
                let exceeds = expected.len() + piece.len() > 8;
                overflow |= exceeds;
                if !exceeds {
                    expected.extend_from_slice(piece);
                } else if partial {
                    expected.extend_from_slice(&piece[..8 - expected.len()]);
                }
                let result = input.append(piece).unwrap();
                assert_eq!(result.retained_len, expected.len(), "{name}/{action}");
                assert_eq!(result.append_succeeded, !exceeds || !partial);
                assert_eq!(
                    result.intervention_status,
                    (exceeds && action.ends_with("Reject")).then_some(403)
                );
                assert_eq!(input.body(), Some(expected.as_slice()));
            }
            if pieces.is_empty() {
                assert_eq!(input.body(), None);
            }
            input.finish();
            assert_eq!(
                tx.request_body(),
                (!pieces.is_empty()).then_some(expected.as_slice())
            );
            assert_eq!(tx.tx_get("bodyphase").unwrap(), None);
            assert!(tx.messages().is_empty());
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("bodyphase").unwrap(), Some(b"1".as_slice()));
            assert_eq!(tx.tx_get("fruit").unwrap().is_some(), expected == b"banana");
            let body = String::from_utf8(expected.clone()).unwrap();
            let inbound = u8::from(overflow);
            assert_eq!(
                tx.messages()[0].message.as_deref(),
                Some(format!("body={body} inbound={inbound} error=0").as_str())
            );
            tx.process_response_headers().unwrap();
            assert_eq!(
                tx.messages().last().unwrap().message.as_deref(),
                Some(format!("later={body} inbound={inbound} error=0").as_str())
            );
            assert_eq!(
                tx.request_body(),
                (!pieces.is_empty()).then_some(expected.as_slice())
            );
            // Fresh transaction must not inherit a latched overflow.
            let mut fresh = rules.transaction(Request::new("POST"));
            fresh.process_request_headers().unwrap();
            fresh.submit_request_body(b"banana").unwrap();
            fresh.process_request_body().unwrap();
            assert!(
                fresh.messages()[0]
                    .message
                    .as_ref()
                    .unwrap()
                    .contains("inbound=0")
            );
        }
    }
}

#[test]
fn borrowed_prefix_drop_binary_empty_and_storage_reuse() {
    let rules = Engine
        .load(&config("SecRequestBodyLimitAction Reject"))
        .unwrap();
    let first = vec![b'a', 0, 0xff];
    let mut storage = RequestBodyBuffer::new();
    storage.append(b"stale").unwrap();
    {
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        {
            let mut input = tx.begin_request_body_append(&mut storage).unwrap();
            input.append(b"").unwrap();
            input.append(&first).unwrap();
            input.append(b"").unwrap();
            input.append(b"too-long").unwrap();
            assert_eq!(input.body().unwrap().as_ptr(), first.as_ptr());
        } // Drop finalizes the same borrowed prefix without a copy.
        assert_eq!(tx.request_body().unwrap().as_ptr(), first.as_ptr());
        tx.process_request_body().unwrap();
        assert_eq!(tx.request_body(), Some(first.as_slice()));
    }
    assert!(storage.is_empty());
    {
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        let mut input = tx.begin_request_body_append(&mut storage).unwrap();
        input.append(&first).unwrap();
        input.append(b"pear").unwrap();
        input.finish();
        assert_eq!(tx.request_body(), Some(b"a\0\xffpear".as_slice()));
    }
    assert_eq!(storage.as_slice(), b"a\0\xffpear");
}

#[test]
fn lifecycle_errors_leave_input_and_storage_unchanged() {
    for mode in ["On", "Off", "DetectionOnly"] {
        let rules = Engine.load(&format!("SecRuleEngine {mode}\n")).unwrap();
        let mut storage = RequestBodyBuffer::new();
        storage.append(b"pear").unwrap();
        {
            let mut tx = rules.transaction(Request::new("POST"));
            assert!(matches!(
                tx.begin_request_body_append(&mut storage),
                Err(TransactionError::RequestBodyUnavailable(
                    RequestBodyAttachError::HeadersNotProcessed
                ))
            ));
        }
        assert_eq!(storage.as_slice(), b"pear");
        for later in [0, 1, 2, 3, 4] {
            let mut storage = RequestBodyBuffer::new();
            let mut tx = rules.transaction(Request::new("POST"));
            tx.process_request_headers().unwrap();
            match later {
                0 => {
                    tx.process_request_body().unwrap();
                }
                1 => {
                    tx.process_response_headers().unwrap();
                }
                2 => {
                    tx.process_response_body().unwrap();
                }
                3 => {
                    tx.process_logging().unwrap();
                }
                _ => {
                    tx.evaluate_logging().unwrap();
                }
            }
            assert!(matches!(
                tx.begin_request_body_append(&mut storage),
                Err(TransactionError::RequestBodyUnavailable(
                    RequestBodyAttachError::TooLate
                ))
            ));
            assert_eq!(tx.request_body(), None);
        }
        let mut storage = RequestBodyBuffer::new();
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        tx.begin_request_body_append(&mut storage).unwrap().finish();
        assert_eq!(tx.request_body(), None);
        let mut other = RequestBodyBuffer::new();
        let mut input = tx.begin_request_body_append(&mut other).unwrap();
        input.append(b"").unwrap();
        input.finish();
        let mut third = RequestBodyBuffer::new();
        assert!(matches!(
            tx.begin_request_body_append(&mut third),
            Err(TransactionError::RequestBodyUnavailable(
                RequestBodyAttachError::AlreadyPresent
            ))
        ));
    }
}

#[test]
fn processors_remain_deferred_and_phase_limits_stay_independent() {
    let rules = Engine
        .load(&format!(
            "{}\nSecRequestBodyNoFilesLimit 3\n",
            config("SecRequestBodyLimitAction Reject")
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut storage = RequestBodyBuffer::new();
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
    tx.process_request_headers().unwrap();
    let mut input = tx.begin_request_body_append(&mut storage).unwrap();
    assert_eq!(input.append(b"x=").unwrap().intervention_status, None);
    assert_eq!(input.append(b"pear").unwrap().intervention_status, None);
    input.finish();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert!(tx.request_body_decision().unwrap().inbound_data_error());
    assert!(
        tx.messages()[0]
            .message
            .as_ref()
            .unwrap()
            .contains("inbound=1 error=1")
    );
    assert_eq!(tx.request_body(), Some(b"x=pear".as_slice()));
}

#[test]
fn off_detection_access_and_unlimited_limits() {
    for (mode, access, limit) in [
        ("Off", "On", 8),
        ("DetectionOnly", "On", 8),
        ("On", "Off", 8),
        ("On", "On", 0),
    ] {
        let source = config("SecRequestBodyLimitAction Reject")
            .replace("SecRuleEngine On", &format!("SecRuleEngine {mode}"))
            .replace(
                "SecRequestBodyAccess On",
                &format!("SecRequestBodyAccess {access}"),
            )
            .replace(
                "SecRequestBodyLimit 8",
                &format!("SecRequestBodyLimit {limit}"),
            );
        let rules = Engine.load(&source).unwrap();
        let mut storage = RequestBodyBuffer::new();
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        let mut input = tx.begin_request_body_append(&mut storage).unwrap();
        input.append(b"bana").unwrap();
        let crossing = input.append(b"naaaa").unwrap();
        assert_eq!(
            crossing.intervention_status,
            (mode == "On" && limit != 0).then_some(403)
        );
        input.finish();
        assert_eq!(
            tx.request_body(),
            Some(if limit == 0 {
                b"bananaaaa".as_slice()
            } else {
                b"bana".as_slice()
            })
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("bodyphase").unwrap().is_some(),
            mode != "Off" && access == "On"
        );
    }
}

#[test]
fn early_intervention_and_existing_attachment_do_not_open_sessions() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:288504,phase:1,deny,status:409\"\n").unwrap();
    let mut storage = RequestBodyBuffer::new();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny { status: 409, .. }
    ));
    assert!(matches!(
        tx.begin_request_body_append(&mut storage),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::TooLate
        ))
    ));
    let mut storage = RequestBodyBuffer::new();
    let mut tx = rules.transaction(Request::new("GET").with_request_body(b""));
    tx.process_request_headers().unwrap();
    assert!(matches!(
        tx.begin_request_body_append(&mut storage),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));
}

#[test]
fn non_static_chunks_and_transaction_move_between_scoped_threads() {
    let rules = Engine
        .load(&config("SecRequestBodyLimitAction Reject"))
        .unwrap();
    let first = String::from("ba");
    let last = String::from("nana");
    let mut storage = RequestBodyBuffer::new();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    let mut input = tx.begin_request_body_append(&mut storage).unwrap();
    let first = first.as_bytes();
    let last = last.as_bytes();
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                input.append(first).unwrap();
                input.append(last).unwrap();
                input.finish();
            })
            .join()
            .unwrap();
    });
    std::thread::scope(|scope| {
        scope
            .spawn(move || {
                tx.process_request_body().unwrap();
                assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"1".as_slice()));
                assert_eq!(tx.request_body(), Some(b"banana".as_slice()));
            })
            .join()
            .unwrap();
    });
}

/// Only ordinary local bytes reach native detectors/Geo; no attack signatures.
/// Share a Geo-bearing ruleset, move both the session and completed transaction,
/// and keep non-static caller data/storage alive through later-phase readback.
#[test]
fn benign_append_native_paths_across_scoped_threads() {
    let fixture =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geo-city.mmdb");
    for action in ["Reject", "ProcessPartial"] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 13\n\
             SecRequestBodyLimitAction {action}\nSecGeoLookupDb {}\n\
             SecRule REQUEST_BODY \"!@detectSQLi\" \"id:288511,phase:2,pass,setvar:tx.sqli=1\"\n\
             SecRule REQUEST_BODY \"!@detectXSS\" \"id:288512,phase:2,pass,setvar:tx.xss=1\"\n\
             SecRule REQUEST_BODY \"@geoLookup\" \"id:288513,phase:2,pass,setvar:tx.geo=1\"\n\
             SecRule REQUEST_BODY \"!@detectSQLi\" \"id:288514,phase:3,pass,setvar:tx.later_sqli=1\"\n\
             SecRule REQUEST_BODY \"!@detectXSS\" \"id:288515,phase:3,pass,setvar:tx.later_xss=1\"\n\
             SecRule GEO:CITY \"@streq Recife\" \"id:288516,phase:3,pass,setvar:tx.city=1\"\n",
            fixture.display()
        )).unwrap();
        std::thread::scope(|workers| {
            for _ in 0..4 {
                let rules = &rules;
                workers.spawn(move || {
                    // Empty, binary, ordinary text and a fixture-only numeric IP.
                    // Each backing Vec is local, never 'static.
                    for body in [b"".as_slice(), b"a\0\xffpear", b"banana", b"200.249.12.31"] {
                        for coalesce in [false, true] {
                            for crossing in [false, true] {
                                let bytes = body.to_vec();
                                let tail = b"ordinary fruit".to_vec();
                                let mut storage = RequestBodyBuffer::new();
                                let headers = [Header {
                                    name: b"Content-Type",
                                    value: b"text/plain",
                                }];
                                let mut tx =
                                    rules.transaction(Request::new("POST").with_headers(&headers));
                                tx.process_request_headers().unwrap();
                                let mut input = tx.begin_request_body_append(&mut storage).unwrap();
                                let split = if coalesce {
                                    bytes.len() / 2
                                } else {
                                    bytes.len()
                                };
                                input.append(&bytes[..split]).unwrap();
                                let mut expected = bytes.clone();
                                if crossing && action == "ProcessPartial" {
                                    expected.extend_from_slice(&tail[..13 - bytes.len()]);
                                }
                                std::thread::scope(|scope| {
                                    let bytes = &bytes;
                                    let tail = &tail;
                                    scope
                                        .spawn(move || {
                                            input.append(&bytes[split..]).unwrap();
                                            if crossing {
                                                let result = input.append(tail).unwrap();
                                                assert_eq!(
                                                    result.intervention_status,
                                                    (action == "Reject").then_some(403)
                                                );
                                                assert_eq!(
                                                    result.append_succeeded,
                                                    action == "Reject"
                                                );
                                            }
                                            input.finish();
                                        })
                                        .join()
                                        .unwrap();
                                });
                                assert_eq!(tx.request_body(), Some(expected.as_slice()));
                                if !coalesce && !crossing && !bytes.is_empty() {
                                    assert_eq!(tx.request_body().unwrap().as_ptr(), bytes.as_ptr());
                                }
                                assert_eq!(tx.tx_get("sqli").unwrap(), None);
                                let expected_geo = expected == b"200.249.12.31";
                                std::thread::scope(|scope| {
                                    scope
                                        .spawn(move || {
                                            assert_eq!(
                                                tx.process_request_body().unwrap(),
                                                Outcome::Continue
                                            );
                                            for key in ["sqli", "xss"] {
                                                assert_eq!(
                                                    tx.tx_get(key).unwrap(),
                                                    Some(b"1".as_slice())
                                                );
                                            }
                                            assert_eq!(
                                                tx.tx_get("geo").unwrap().is_some(),
                                                expected_geo
                                            );
                                            assert_eq!(
                                                tx.process_response_headers().unwrap(),
                                                Outcome::Continue
                                            );
                                            for key in ["later_sqli", "later_xss"] {
                                                assert_eq!(
                                                    tx.tx_get(key).unwrap(),
                                                    Some(b"1".as_slice())
                                                );
                                            }
                                            assert_eq!(
                                                tx.tx_get("city").unwrap().is_some(),
                                                expected_geo
                                            );
                                            assert_eq!(
                                                tx.request_body(),
                                                Some(expected.as_slice())
                                            );
                                            tx.process_logging().unwrap();
                                            // Transaction drops on this destination thread.
                                        })
                                        .join()
                                        .unwrap();
                                });
                                // No transaction borrows storage now: mutation/reuse is legal.
                                storage.clear();
                                storage.append(b"reused").unwrap();
                                assert_eq!(storage.as_slice(), b"reused");
                            }
                        }
                    }
                });
            }
        });
    }
}
