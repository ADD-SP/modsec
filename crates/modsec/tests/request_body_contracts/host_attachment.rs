use modsec::{Engine, Outcome, Request, RequestBodyAttachError, TransactionError};

#[test]
fn inactive_and_intervened_hosts_attach_exact_bytes_without_restarting_headers() {
    for source in [
        "SecRuleEngine Off\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8712,phase:1,deny,status:409\"\n",
    ] {
        let rules = Engine.load(source).unwrap();
        let bytes = [0, 0xff, b'p'];
        let mut tx = rules.transaction(Request::new("POST"));
        let outcome = tx.process_request_headers().unwrap();
        assert!(matches!(
            outcome,
            Outcome::Continue | Outcome::Deny { status: 409, .. }
        ));
        assert!(tx.set_request_body(&bytes).is_err());
        tx.attach_request_body(&bytes).unwrap();
        assert_eq!(tx.request_body(), Some(bytes.as_slice()));
        assert_eq!(tx.request_body().unwrap().as_ptr(), bytes.as_ptr());
        assert!(matches!(
            tx.attach_request_body(b"other"),
            Err(TransactionError::RequestBodyUnavailable(
                RequestBodyAttachError::AlreadyPresent
            ))
        ));
        tx.process_request_body().unwrap();
        tx.attach_response_status(200).unwrap();
        tx.process_response_headers().unwrap();
        tx.attach_response_body(b"").unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(tx.request_body(), Some(bytes.as_slice()));
    }
}

#[test]
fn ordinary_body_remains_absent_until_attachment_and_is_used_by_phase_two() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_BODY \"@streq pear\" \"id:8713,phase:2,deny,status:411\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.attach_request_body(b"pear"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert_eq!(tx.request_body(), None);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    tx.attach_request_body(b"pear").unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 411,
            rule_id: 8713
        }
    );
}

#[test]
fn empty_is_present_and_late_attachment_is_rejected_without_mutation() {
    let rules = Engine.load("SecRuleEngine Off\n").unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    tx.attach_request_body(b"").unwrap();
    assert_eq!(tx.request_body(), Some(b"".as_slice()));
    for later in ["body", "response", "logging", "logging_evaluation"] {
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        match later {
            "body" => {
                tx.process_request_body().unwrap();
            }
            "response" => {
                tx.process_response_headers().unwrap();
            }
            "logging_evaluation" => {
                tx.evaluate_logging().unwrap();
            }
            _ => {
                tx.process_logging().unwrap();
            }
        }
        assert!(
            matches!(
                tx.attach_request_body(b"pear"),
                Err(TransactionError::RequestBodyUnavailable(
                    RequestBodyAttachError::TooLate
                ))
            ),
            "{later}"
        );
        assert_eq!(tx.request_body(), None);
    }
}
