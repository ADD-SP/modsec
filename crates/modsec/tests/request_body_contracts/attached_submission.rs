use modsec::{
    Engine, Header, Outcome, Request, RequestBodyAttachError, RequestBodyBuffer, TransactionError,
};

const RULES: &str = include_str!("../../../../verification/request-reject-phase/base.conf");

#[test]
fn attached_submission_preserves_host_ordering_and_borrowing() {
    for (mode, action, access) in [
        ("On", "Reject", "On"),
        ("DetectionOnly", "Reject", "On"),
        ("Off", "Reject", "On"),
        ("On", "ProcessPartial", "On"),
        ("On", "Reject", "Off"),
    ] {
        let source = RULES
            .replace("SecRuleEngine On", &format!("SecRuleEngine {mode}"))
            .replace("LimitAction Reject", &format!("LimitAction {action}"))
            .replace(
                "SecRequestBodyAccess On",
                &format!("SecRequestBodyAccess {access}"),
            );
        let rules = Engine.load(&source).unwrap();
        for len in [0, 7, 8, 9] {
            let bytes = b"bananaaaa"[..len].to_vec();
            let headers = [Header {
                name: b"Content-Type",
                value: b"text/plain",
            }];
            for attachment in ["construction", "set", "attach", "segments"] {
                if mode == "Off" && matches!(attachment, "set" | "segments") {
                    continue;
                }
                let mut storage = RequestBodyBuffer::new();
                let mut segments = modsec::RequestBodySegments::new();
                segments.append(&bytes).unwrap();
                let request = Request::new("POST").with_headers(&headers);
                let request = if attachment == "construction" {
                    request.with_request_body(&bytes)
                } else {
                    request
                };
                let mut tx = rules.transaction(request);
                tx.process_request_headers().unwrap();
                match attachment {
                    "set" => tx.set_request_body(&bytes).unwrap(),
                    "attach" => tx.attach_request_body(&bytes).unwrap(),
                    "segments" => tx
                        .set_request_body_segments(&segments, &mut storage)
                        .unwrap(),
                    _ => (),
                }
                assert_eq!(tx.request_body(), Some(bytes.as_slice()));
                let result = tx.submit_attached_request_body().unwrap();
                let retained = if len > 8 {
                    if action == "ProcessPartial" { 8 } else { 0 }
                } else {
                    len
                };
                assert_eq!(result.retained_len, retained);
                assert_eq!(
                    result.append_succeeded,
                    len <= 8 || action != "ProcessPartial"
                );
                assert_eq!(
                    result.intervention_status,
                    (len > 8 && action == "Reject" && mode == "On").then_some(403)
                );
                assert_eq!(tx.tx_get("bodyphase").unwrap(), None);
                assert!(tx.messages().is_empty());
                if attachment != "segments" {
                    assert_eq!(tx.request_body().unwrap().as_ptr(), bytes.as_ptr());
                }
                assert!(matches!(
                    tx.submit_attached_request_body(),
                    Err(TransactionError::RequestBodyUnavailable(
                        RequestBodyAttachError::AlreadySubmitted
                    ))
                ));
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                let runs = mode != "Off" && access == "On";
                assert_eq!(tx.tx_get("bodyphase").unwrap().is_some(), runs);
                assert_eq!(tx.tx_get("empty").unwrap().is_some(), runs && retained == 0);
                tx.process_response_headers().unwrap();
                tx.process_logging().unwrap();
                if runs {
                    let message = tx.messages().iter().find(|m| m.rule_id == 82793).unwrap();
                    assert!(message.message.as_ref().unwrap().contains(if len > 8 {
                        "inbound=1 error=0"
                    } else {
                        "inbound=0 error=0"
                    }));
                }
            }
        }
    }
}

#[test]
fn submission_errors_do_not_mutate_attached_input() {
    let rules = Engine.load(RULES).unwrap();
    let mut absent = rules.transaction(Request::new("POST"));
    assert!(matches!(
        absent.submit_attached_request_body(),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::NotPresent
        ))
    ));
    let mut early = rules.transaction(Request::new("POST").with_request_body(b"bananaaaa"));
    assert!(matches!(
        early.submit_attached_request_body(),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert_eq!(early.request_body(), Some(b"bananaaaa".as_slice()));
    for phase in ["body", "response", "logging", "evaluate_logging"] {
        let mut tx = rules.transaction(Request::new("POST").with_request_body(b"bananaaaa"));
        tx.process_request_headers().unwrap();
        match phase {
            "body" => {
                tx.process_request_body().unwrap();
            }
            "response" => {
                tx.process_response_headers().unwrap();
            }
            "evaluate_logging" => {
                tx.evaluate_logging().unwrap();
            }
            _ => {
                tx.process_logging().unwrap();
            }
        }
        assert!(matches!(
            tx.submit_attached_request_body(),
            Err(TransactionError::RequestBodyUnavailable(
                RequestBodyAttachError::TooLate
            ))
        ));
        assert_eq!(tx.request_body(), Some(b"bananaaaa".as_slice()));
    }
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    tx.submit_request_body(b"bananaaaa").unwrap();
    assert!(matches!(
        tx.submit_attached_request_body(),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadySubmitted
        ))
    ));
    let mut storage = RequestBodyBuffer::new();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    let mut append = tx.begin_request_body_append(&mut storage).unwrap();
    append.append(b"bananaaaa").unwrap();
    append.finish();
    assert!(matches!(
        tx.submit_attached_request_body(),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadySubmitted
        ))
    ));
}

#[test]
fn legacy_combined_reject_and_phase_rule_intervention_stay_distinct() {
    let source = format!(
        "{RULES}\nSecRule INBOUND_DATA_ERROR \"@eq 1\" \"id:82795,phase:2,deny,status:418\"\n"
    );
    let rules = Engine.load(&source).unwrap();
    let mut legacy = rules.transaction(Request::new("POST").with_request_body(b"bananaaaa"));
    legacy.process_request_headers().unwrap();
    assert_eq!(
        legacy.process_request_body().unwrap(),
        Outcome::RequestBodyRejected { status: 403 }
    );
    assert_eq!(legacy.tx_get("bodyphase").unwrap(), None);
    let mut explicit = rules.transaction(Request::new("POST").with_request_body(b"bananaaaa"));
    explicit.process_request_headers().unwrap();
    assert_eq!(
        explicit
            .submit_attached_request_body()
            .unwrap()
            .intervention_status,
        Some(403)
    );
    assert_eq!(
        explicit.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 82795
        }
    );
    let mut fresh = rules.transaction(Request::new("POST").with_request_body(b"pear"));
    fresh.process_request_headers().unwrap();
    assert_eq!(
        fresh
            .submit_attached_request_body()
            .unwrap()
            .intervention_status,
        None
    );
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
}
