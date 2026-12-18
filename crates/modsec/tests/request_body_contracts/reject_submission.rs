use modsec::{Engine, Header, Outcome, Request, TransactionError};

const RULES: &str = include_str!("../../../../verification/request-reject-phase/base.conf");

#[test]
fn explicit_submission_separates_host_rejection_from_optional_phase_execution() {
    for (engine, action, access, len, retained, append, status) in [
        ("On", "Reject", "On", 7, 7, true, None),
        ("On", "Reject", "On", 8, 8, true, None),
        ("On", "Reject", "On", 9, 0, true, Some(403)),
        ("DetectionOnly", "Reject", "On", 9, 0, true, None),
        ("Off", "Reject", "On", 9, 0, true, None),
        ("On", "ProcessPartial", "On", 9, 8, false, None),
        ("On", "Reject", "Off", 9, 0, true, Some(403)),
    ] {
        let source = RULES
            .replace("SecRuleEngine On", &format!("SecRuleEngine {engine}"))
            .replace("LimitAction Reject", &format!("LimitAction {action}"))
            .replace(
                "SecRequestBodyAccess On",
                &format!("SecRequestBodyAccess {access}"),
            );
        let rules = Engine.load(&source).unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
        tx.process_request_headers().unwrap();
        let submitted = tx.submit_request_body(&b"bananaaaa"[..len]).unwrap();
        assert_eq!(
            submitted.retained_len, retained,
            "{engine}/{action}/{access}/{len}"
        );
        assert_eq!(submitted.append_succeeded, append);
        assert_eq!(submitted.intervention_status, status);
        assert_eq!(tx.request_body().unwrap().len(), retained);
        assert!(tx.messages().is_empty());
        assert_eq!(tx.tx_get("bodyphase").unwrap(), None);
        // Explicit host continuation after consuming the append decision.
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let runs = engine != "Off" && access == "On";
        assert_eq!(
            tx.tx_get("bodyphase").unwrap(),
            runs.then_some(b"fruit".as_slice())
        );
        assert_eq!(tx.tx_get("empty").unwrap().is_some(), runs && retained == 0);
        tx.process_response_headers().unwrap();
        tx.process_logging().unwrap();
        println!(
            "messages {:?} contexts {:?}",
            tx.messages(),
            tx.message_contexts()
        );
        if runs {
            assert_eq!(tx.messages().last().unwrap().rule_id, 82794);
            let message = tx.messages().iter().find(|m| m.rule_id == 82793).unwrap();
            assert!(message.message.as_ref().unwrap().contains(if len > 8 {
                "inbound=1 error=0"
            } else {
                "inbound=0 error=0"
            }));
            for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
                assert_eq!(
                    context.phase,
                    match message.rule_id {
                        82791 | 82792 => 2,
                        82793 => 3,
                        82794 => 5,
                        _ => unreachable!(),
                    }
                );
            }
        }
        let mut fresh = rules.transaction(Request::new("POST"));
        fresh.process_request_headers().unwrap();
        assert_eq!(fresh.tx_get("bodyphase").unwrap(), None);
    }
}

#[test]
fn attachment_errors_and_legacy_combined_rejection_remain_distinct() {
    let rules = Engine.load(RULES).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.submit_request_body(b"banana"),
        Err(TransactionError::RequestBodyUnavailable(_))
    ));
    tx.process_request_headers().unwrap();
    tx.submit_request_body(b"bananaaaa").unwrap();
    assert!(matches!(
        tx.submit_request_body(b"banana"),
        Err(TransactionError::RequestBodyUnavailable(_))
    ));
    tx.process_request_body().unwrap();
    assert_eq!(tx.request_body(), Some(b"".as_slice()));
    let mut legacy = rules.transaction(Request::new("POST").with_request_body(b"bananaaaa"));
    legacy.process_request_headers().unwrap();
    assert_eq!(
        legacy.process_request_body().unwrap(),
        Outcome::RequestBodyRejected { status: 403 }
    );
    assert_eq!(legacy.tx_get("bodyphase").unwrap(), None);
}

#[test]
fn explicit_continuation_keeps_phase_rule_interventions() {
    let source = format!(
        "{RULES}\nSecRule INBOUND_DATA_ERROR \"@eq 1\" \"id:82795,phase:2,deny,status:418\"\n"
    );
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.submit_request_body(b"bananaaaa")
            .unwrap()
            .intervention_status,
        Some(403)
    );
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 82795
        }
    );
}

#[test]
fn submission_rejects_late_inactive_phase_calls_without_mutation() {
    for mode in ["Off", "DetectionOnly", "On"] {
        let rules = Engine.load(&format!("SecRuleEngine {mode}\n")).unwrap();
        for later in [
            "body",
            "response",
            "response_body",
            "logging",
            "logging_evaluation",
        ] {
            let mut tx = rules.transaction(Request::new("POST"));
            tx.process_request_headers().unwrap();
            match later {
                "body" => {
                    tx.process_request_body().unwrap();
                }
                "response" => {
                    tx.process_response_headers().unwrap();
                }
                "response_body" => {
                    tx.process_response_body().unwrap();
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
                    tx.submit_request_body(b"pear"),
                    Err(TransactionError::RequestBodyUnavailable(
                        modsec::RequestBodyAttachError::TooLate
                    ))
                ),
                "{mode}/{later}"
            );
            assert_eq!(tx.request_body(), None);
        }
    }
}
