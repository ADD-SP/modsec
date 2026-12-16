use modsec::{Engine, Header, Outcome, Request, ResponseAttachmentError};

fn rules(action: &str) -> modsec::RuleSet {
    Engine
        .load(&format!(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 5\nSecResponseBodyLimitAction {action}\nSecAction \"id:990301,phase:3,pass,log,msg:'P3'\"\nSecAction \"id:990401,phase:4,pass,log,msg:'P4'\"\nSecRule RESPONSE_BODY \"@streq pear\" \"id:990402,phase:4,pass,log,msg:'PEAR'\"\nSecAction \"id:990501,phase:5,pass,log,msg:'P5'\"\n"
        ))
        .unwrap()
}

#[test]
fn response_mime_uses_untrimmed_token_and_last_content_type_field() {
    let rules = Engine.load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecAction \"id:990601,phase:4,pass,log,msg:'P4'\"\nSecAction \"id:990701,phase:5,pass,log,msg:'P5'\"\n").unwrap();
    for (headers, selected) in [
        (
            vec![Header {
                name: b"Content-Type",
                value: b"text/plain",
            }],
            true,
        ),
        (
            vec![Header {
                name: b"Content-Type",
                value: b" text/plain",
            }],
            false,
        ),
        (
            vec![Header {
                name: b"Content-Type",
                value: b"text/plain ",
            }],
            false,
        ),
        (
            vec![Header {
                name: b"Content-Type",
                value: b"text/plain; charset=utf-8",
            }],
            true,
        ),
        (
            vec![
                Header {
                    name: b"content-type",
                    value: b"text/html",
                },
                Header {
                    name: b"CONTENT-TYPE",
                    value: b"text/plain",
                },
            ],
            true,
        ),
        (
            vec![
                Header {
                    name: b"Content-Type",
                    value: b"text/plain",
                },
                Header {
                    name: b"content-type",
                    value: b"",
                },
            ],
            false,
        ),
        (
            vec![
                Header {
                    name: b"Content-Type",
                    value: b"",
                },
                Header {
                    name: b"content-type",
                    value: b"text/plain",
                },
            ],
            true,
        ),
        (vec![], false),
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        tx.attach_response_body(b"pear").unwrap();
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        if selected {
            assert_eq!(tx.retained_response_body(), Some(&b"pear"[..]));
        } else {
            assert_eq!(tx.retained_response_body(), None);
        }
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("P4")),
            selected
        );
        assert!(
            tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("P5"))
        );
    }
}

#[test]
fn submission_reports_reject_and_retained_view_before_phase_four() {
    let rules = rules("Reject");
    let selected = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let original = *b"banana";
    let mut transaction = rules.transaction(
        Request::new("GET")
            .with_response_status(200)
            .with_response_headers(&selected),
    );
    assert_eq!(
        transaction.process_response_headers().unwrap(),
        Outcome::Continue
    );
    let submitted = transaction.submit_response_body(&original).unwrap();
    assert_eq!(submitted.intervention_status, Some(403));
    assert_eq!(submitted.retained_len, 0);
    assert_eq!(transaction.response_status(), Some(200));
    assert_eq!(transaction.response_body(), Some(&original[..]));
    assert_eq!(transaction.retained_response_body(), Some(&b""[..]));
    assert_eq!(original, *b"banana");

    // Submission reports the intervention; it is distinct from explicitly running P4.
    assert_eq!(
        transaction.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert!(
        transaction
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("P4"))
    );
    assert!(
        !transaction
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("PEAR"))
    );
    assert_eq!(transaction.retained_response_body(), Some(&b""[..]));
    assert_eq!(transaction.process_logging().unwrap(), Outcome::Continue);
}

#[test]
fn selected_boundaries_unselected_and_partial_processing_are_distinct() {
    let rejecting = rules("Reject");
    let selected = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for body in [&b"pear"[..], &b"peach"[..]] {
        let mut transaction =
            rejecting.transaction(Request::new("GET").with_response_headers(&selected));
        transaction.process_response_headers().unwrap();
        let result = transaction.submit_response_body(body).unwrap();
        assert_eq!(result.intervention_status, None);
        assert_eq!(result.retained_len, body.len());
        assert_eq!(transaction.response_body(), Some(body));
        assert_eq!(transaction.retained_response_body(), Some(body));
        assert_eq!(
            transaction.process_response_body().unwrap(),
            Outcome::Continue
        );
    }

    let unselected = [Header {
        name: b"Content-Type",
        value: b"application/octet-stream",
    }];
    let mut transaction =
        rejecting.transaction(Request::new("GET").with_response_headers(&unselected));
    transaction.process_response_headers().unwrap();
    let result = transaction.submit_response_body(b"banana").unwrap();
    assert_eq!(result.intervention_status, None);
    assert_eq!(result.retained_len, 0);
    assert_eq!(transaction.response_body(), Some(&b"banana"[..]));
    assert_eq!(transaction.retained_response_body(), Some(&b""[..]));
    assert_eq!(
        transaction.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert!(
        !transaction
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("PEAR"))
    );

    let partial = rules("ProcessPartial");
    let mut transaction = partial.transaction(Request::new("GET").with_response_headers(&selected));
    transaction.process_response_headers().unwrap();
    let result = transaction.submit_response_body(b"banana").unwrap();
    assert_eq!(result.intervention_status, None);
    assert_eq!(result.retained_len, 5);
    assert_eq!(transaction.response_body(), Some(&b"banana"[..]));
    assert_eq!(transaction.retained_response_body(), Some(&b"banan"[..]));
    assert_eq!(
        transaction.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(transaction.retained_response_body(), Some(&b"banan"[..]));
}

#[test]
fn submission_errors_and_transactions_are_isolated_and_old_attachment_is_unchanged() {
    let rules = rules("Reject");
    let selected = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut too_early = rules.transaction(Request::new("GET"));
    assert_eq!(
        too_early.submit_response_body(b"pear"),
        Err(ResponseAttachmentError::PhaseAlreadyProcessed)
    );

    let mut first = rules.transaction(Request::new("GET").with_response_headers(&selected));
    first.process_response_headers().unwrap();
    assert_eq!(
        first
            .submit_response_body(b"banana")
            .unwrap()
            .intervention_status,
        Some(403)
    );
    assert_eq!(
        first.submit_response_body(b"pear"),
        Err(ResponseAttachmentError::AlreadyAttached)
    );
    assert_eq!(first.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(
        first.submit_response_body(b"pear"),
        Err(ResponseAttachmentError::PhaseAlreadyProcessed)
    );

    let mut fresh = rules.transaction(Request::new("GET").with_response_headers(&selected));
    fresh.process_response_headers().unwrap();
    let body = *b"pear";
    fresh.attach_response_body(&body).unwrap();
    assert_eq!(fresh.response_body(), Some(&body[..]));
    assert_eq!(fresh.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.response_body(), Some(&body[..]));
    assert_eq!(fresh.retained_response_body(), Some(&body[..]));
}

#[test]
fn unavailable_response_body_macro_expands_empty_in_message_and_logdata() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_BODY \"@rx ^$\" \"id:990603,phase:5,pass,log,msg:'EMPTY_BODY_TARGET'\"\nSecAction \"id:990601,phase:5,pass,log,msg:'P5<%{RESPONSE_BODY}>',logdata:'D<%{RESPONSE_BODY}>'\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/octet-stream",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_response_headers(&headers));
    transaction.process_response_headers().unwrap();
    let result = transaction.submit_response_body(b"pear").unwrap();
    assert_eq!(result.intervention_status, None);
    assert_eq!(result.retained_len, 0);
    assert_eq!(
        transaction.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(transaction.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(transaction.messages().len(), 2);
    let macro_message = transaction
        .messages()
        .iter()
        .find(|message| message.message.as_deref() == Some("P5<>"))
        .unwrap();
    assert_eq!(macro_message.logdata.as_deref(), Some("D<>"));
    assert!(
        transaction
            .messages()
            .iter()
            .any(|message| message.message.as_deref() == Some("EMPTY_BODY_TARGET"))
    );
    assert_eq!(transaction.response_body(), Some(&b"pear"[..]));
    assert_eq!(transaction.retained_response_body(), Some(&b""[..]));

    let selected_headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut explicitly_empty =
        rules.transaction(Request::new("GET").with_response_headers(&selected_headers));
    explicitly_empty.process_response_headers().unwrap();
    explicitly_empty.submit_response_body(b"").unwrap();
    assert_eq!(
        explicitly_empty.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        explicitly_empty.process_logging().unwrap(),
        Outcome::Continue
    );
    let empty_message = explicitly_empty
        .messages()
        .iter()
        .find(|message| message.message.as_deref() == Some("P5<>"))
        .unwrap();
    assert_eq!(empty_message.logdata.as_deref(), Some("D<>"));
    assert!(
        explicitly_empty
            .messages()
            .iter()
            .any(|message| { message.message.as_deref() == Some("EMPTY_BODY_TARGET") })
    );
}

#[test]
fn mime_list_clear_keeps_its_measured_limit_and_phase_behavior() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeTypesClear\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 5\nSecResponseBodyLimitAction Reject\nSecAction \"id:990701,phase:4,pass,log,msg:'P4'\"\nSecAction \"id:990702,phase:5,pass,log,msg:'P5'\"\n",
        )
        .unwrap();
    for (media, body, status, retained_len) in [
        (&b"text/plain"[..], &b"pear"[..], None, 4),
        (&b"application/octet-stream"[..], &b"pear"[..], None, 4),
        (
            &b"application/octet-stream"[..],
            &b"banana"[..],
            Some(403),
            0,
        ),
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value: media,
        }];
        let mut transaction =
            rules.transaction(Request::new("GET").with_response_headers(&headers));
        transaction.process_response_headers().unwrap();
        let result = transaction.submit_response_body(body).unwrap();
        assert_eq!(result.intervention_status, status);
        assert_eq!(result.retained_len, retained_len);
        assert_eq!(transaction.response_body(), Some(body));
        assert_eq!(
            transaction.process_response_body().unwrap(),
            Outcome::Continue
        );
        assert!(
            !transaction
                .messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("P4"))
        );
        assert_eq!(transaction.process_logging().unwrap(), Outcome::Continue);
        assert!(
            transaction
                .messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("P5"))
        );
    }
}

#[test]
fn logging_macro_uses_retained_body_for_submission_and_legacy_attachment() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction ProcessPartial\nSecAction \"id:990602,phase:5,pass,log,msg:'body=%{RESPONSE_BODY}',logdata:'data=%{RESPONSE_BODY}'\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let body = b"pear";

    let mut submitted = rules.transaction(Request::new("GET").with_response_headers(&headers));
    submitted.process_response_headers().unwrap();
    submitted.submit_response_body(body).unwrap();
    assert_eq!(
        submitted.process_response_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(submitted.response_body(), Some(&body[..]));
    assert_eq!(submitted.retained_response_body(), Some(&b"pea"[..]));
    assert_eq!(submitted.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(submitted.messages()[0].message.as_deref(), Some("body=pea"));
    assert_eq!(submitted.messages()[0].logdata.as_deref(), Some("data=pea"));

    let mut attached = rules.transaction(Request::new("GET").with_response_headers(&headers));
    attached.attach_response_body(body).unwrap();
    assert_eq!(attached.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(attached.response_body(), Some(&body[..]));
    assert_eq!(attached.retained_response_body(), Some(&b"pea"[..]));
    assert_eq!(attached.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(attached.messages()[0].message.as_deref(), Some("body=pea"));
    assert_eq!(attached.messages()[0].logdata.as_deref(), Some("data=pea"));
}

#[test]
fn phase_five_direct_body_selectors_are_empty_when_phase_four_is_skipped() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 5\nSecRule RESPONSE_BODY \"@streq pear\" \"id:990601,phase:5,pass,log,msg:'PEAR'\"\nSecRule RESPONSE_BODY \"@rx ^$\" \"id:990604,phase:5,pass,log,msg:'EMPTY'\"\nSecRule RESPONSE_BODY \"!@streq pear\" \"id:990605,phase:5,pass,log,msg:'NOT_PEAR'\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for body in [&b"pear"[..], &b""[..]] {
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&headers),
        );
        tx.process_response_headers().unwrap();
        tx.submit_response_body(body).unwrap();
        // Deliberately omit phase four: host retention does not make the body
        // available to phase-five direct selectors.
        tx.process_logging().unwrap();
        let got: Vec<_> = tx
            .messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect();
        assert_eq!(got, ["EMPTY", "NOT_PEAR"]);
    }
    let mut absent = rules.transaction(
        Request::new("GET")
            .with_response_status(200)
            .with_response_headers(&headers),
    );
    absent.process_response_headers().unwrap();
    absent.process_logging().unwrap();
    let got: Vec<_> = absent
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect();
    assert_eq!(got, ["EMPTY", "NOT_PEAR"]);

    let unselected = [Header {
        name: b"Content-Type",
        value: b"application/octet-stream",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&unselected));
    tx.process_response_headers().unwrap();
    tx.submit_response_body(b"pear").unwrap();
    tx.process_logging().unwrap();
    let got: Vec<_> = tx
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect();
    assert_eq!(got, ["EMPTY", "NOT_PEAR"]);
    assert_eq!(tx.response_body(), Some(&b"pear"[..]));
    assert_eq!(tx.retained_response_body(), Some(&b""[..]));
}

#[test]
fn segmented_response_body_coalesces_for_phase_four_and_readback() {
    use modsec::{RequestBodyBuffer, RequestBodySegments, ResponseSegmentError};
    let rules = rules("ProcessPartial");
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_status(200),
    );
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let a = b"pe";
    let b = b"ar";
    let mut pieces = RequestBodySegments::new();
    pieces.append(a).unwrap();
    pieces.append(b).unwrap();
    let mut storage = RequestBodyBuffer::new();
    tx.submit_response_body_segments(&pieces, &mut storage)
        .unwrap();
    assert_eq!(tx.response_body(), Some(&b"pear"[..]));
    assert_eq!(tx.response_status(), Some(200));
    assert_eq!(tx.retained_response_body(), Some(&b"pear"[..]));
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert!(
        tx.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("PEAR"))
    );
    let mut retry_storage = RequestBodyBuffer::new();
    retry_storage.append(b"preserve").unwrap();
    assert!(matches!(
        tx.submit_response_body_segments(&pieces, &mut retry_storage),
        Err(ResponseSegmentError::Attachment(
            ResponseAttachmentError::PhaseAlreadyProcessed
        ))
    ));
    assert_eq!(retry_storage.as_slice(), b"preserve");
}

#[test]
fn one_segment_response_body_borrows_without_copying() {
    use modsec::{RequestBodyBuffer, RequestBodySegments};
    let rules = rules("ProcessPartial");
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_headers(&headers)
            .with_response_status(200),
    );
    tx.process_response_headers().unwrap();
    let segment = String::from("pear");
    let mut segments = RequestBodySegments::new();
    segments.append(segment.as_bytes()).unwrap();
    let mut storage = RequestBodyBuffer::new();
    tx.submit_response_body_segments(&segments, &mut storage)
        .unwrap();
    assert_eq!(tx.response_body().unwrap().as_ptr(), segment.as_ptr());
    tx.process_response_body().unwrap();
    assert!(
        tx.messages()
            .iter()
            .any(|message| message.message.as_deref() == Some("PEAR"))
    );
}

#[test]
fn segmented_response_empty_and_absent_remain_distinct_and_duplicate_is_typed() {
    use modsec::{RequestBodyBuffer, RequestBodySegments, ResponseSegmentError};
    let rules = rules("ProcessPartial");
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut absent = rules.transaction(Request::new("GET").with_response_headers(&headers));
    absent.process_response_headers().unwrap();
    assert_eq!(absent.response_body(), None);
    let mut pieces = RequestBodySegments::new();
    pieces.append(b"").unwrap();
    let mut storage = RequestBodyBuffer::new();
    absent
        .submit_response_body_segments(&pieces, &mut storage)
        .unwrap();
    assert_eq!(absent.response_body(), Some(&b""[..]));
    let mut retry_storage = RequestBodyBuffer::new();
    retry_storage.append(b"preserve").unwrap();
    assert!(matches!(
        absent.submit_response_body_segments(&pieces, &mut retry_storage),
        Err(ResponseSegmentError::Attachment(
            ResponseAttachmentError::AlreadyAttached
        ))
    ));
    assert_eq!(retry_storage.as_slice(), b"preserve");
}

#[test]
fn selected_absent_response_body_matches_phase_four_empty_but_stays_absent() {
    use modsec::{HostStateObservation, Observer, PhaseCallObservation, PhaseEvent};
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Debug, Default)]
    struct Calls(Arc<Mutex<Vec<String>>>);
    impl Observer for Calls {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_host_state(&self, event: HostStateObservation) {
            self.0
                .lock()
                .unwrap()
                .push(format!("HOST {:?}", event.state));
        }
        fn on_phase_call(&self, event: PhaseCallObservation) {
            self.0
                .lock()
                .unwrap()
                .push(format!("CALL {:?}", event.phase));
        }
    }

    let rules = Engine
        .load(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_BODY \"@rx ^$\" \"id:991206,phase:4,pass,log,msg:'empty4'\"\nSecAction \"id:991207,phase:5,pass,log,msg:'body=%{RESPONSE_BODY}'\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let observer = Calls::default();
    let observed_rules = rules.clone().with_phase_observer(observer.clone());
    for status in [200, 204] {
        observer.0.lock().unwrap().clear();
        let mut absent = observed_rules.transaction(
            Request::new("GET")
                .with_response_status(status)
                .with_response_headers(&headers),
        );
        absent.process_response_headers().unwrap();
        assert_eq!(absent.response_body(), None);
        assert_eq!(absent.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(absent.response_body(), None);
        assert_eq!(absent.retained_response_body(), None);
        assert_eq!(absent.process_logging().unwrap(), Outcome::Continue);
        let messages: Vec<_> = absent
            .messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect();
        assert_eq!(messages, ["empty4", "body="]);
        let observations = observer.0.lock().unwrap();
        assert!(
            !observations
                .iter()
                .any(|line| line.contains("ResponseBodySubmitted"))
        );
        assert_eq!(
            observations
                .iter()
                .filter(|line| line.starts_with("CALL"))
                .count(),
            3
        );
    }

    let mut empty = observed_rules.transaction(
        Request::new("GET")
            .with_response_status(200)
            .with_response_headers(&headers),
    );
    empty.process_response_headers().unwrap();
    empty.submit_response_body(&[]).unwrap();
    empty.process_response_body().unwrap();
    assert_eq!(empty.response_body(), Some(&b""[..]));
    empty.process_logging().unwrap();
    let messages: Vec<_> = empty
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect();
    assert_eq!(messages, ["empty4", "body="]);

    // A missing or non-selected MIME type and disabled response access do not
    // synthesize an empty phase-four body. Host absence remains unchanged.
    let csv_headers = [Header {
        name: b"Content-Type",
        value: b"text/csv",
    }];
    for (headers, access) in [
        (Some(&csv_headers[..]), true),
        (None, true),
        (Some(&headers[..]), false),
    ] {
        let config = format!(
            "SecRuleEngine On\nSecResponseBodyAccess {}\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_BODY \"@rx ^$\" \"id:991208,phase:4,pass,log,msg:'empty4'\"\n",
            if access { "On" } else { "Off" }
        );
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules
            .transaction(Request::new("GET").with_response_headers(headers.unwrap_or_default()));
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        assert_eq!(tx.response_body(), None);
        assert!(
            !tx.messages()
                .iter()
                .any(|m| m.message.as_deref() == Some("empty4"))
        );
    }
}
