use modsec::{Engine, Header, Outcome, Request, ResponseAttachmentError};

fn rules(action: &str) -> modsec::RuleSet {
    Engine
        .load(&format!(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeTypesClear\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 5\nSecResponseBodyLimitAction {action}\nSecAction \"id:990301,phase:3,pass,log,msg:'P3'\"\nSecAction \"id:990401,phase:4,pass,log,msg:'P4'\"\nSecRule RESPONSE_BODY \"@streq pear\" \"id:990402,phase:4,pass,log,msg:'PEAR'\"\nSecAction \"id:990501,phase:5,pass,log,msg:'P5'\"\n"
        ))
        .unwrap()
}

#[test]
fn submission_reports_reject_and_retained_view_before_phase_four() {
    let rules = rules("Reject");
    let selected = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let original = *b"banana";
    let mut transaction = rules.transaction(Request::new("GET").with_response_headers(&selected));
    assert_eq!(
        transaction.process_response_headers().unwrap(),
        Outcome::Continue
    );
    let submitted = transaction.submit_response_body(&original).unwrap();
    assert_eq!(submitted.intervention_status, Some(403));
    assert_eq!(submitted.retained_len, 0);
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
    assert_eq!(fresh.retained_response_body(), None);
}
