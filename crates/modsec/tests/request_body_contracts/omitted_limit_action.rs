use modsec::{BodyLimitAction, Engine, Header, Outcome, Request};

#[test]
fn omission_is_not_an_implicit_reject_or_partial_action() {
    for mode in ["On", "DetectionOnly"] {
        for action in ["", "Reject", "ProcessPartial"] {
            let directive = if action.is_empty() {
                String::new()
            } else {
                format!("SecRequestBodyLimitAction {action}\n")
            };
            let rules = Engine.load(&format!(
                "SecRuleEngine {mode}\nSecRequestBodyLimit 4\nSecRequestBodyNoFilesLimit 64\n{directive}SecAction \"id:281502,phase:2,pass,log,msg:'body phase'\"\n"
            )).unwrap();
            let mut tx = rules.transaction(Request::new("POST").with_request_body(b"a=pear"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert!(tx.request_body_decision().is_none());
            let outcome = tx.process_request_body().unwrap();
            println!(
                "{mode}/{action:?} outcome={outcome:?} decision={:?} messages={}",
                tx.request_body_decision(),
                tx.messages().len()
            );
            let rejected = action == "Reject" && mode == "On";
            assert_eq!(
                outcome,
                if rejected {
                    Outcome::RequestBodyRejected { status: 403 }
                } else {
                    Outcome::Continue
                }
            );
            let decision = tx.request_body_decision().unwrap();
            assert!(decision.inbound_data_error());
            assert_eq!(
                decision.inspected_body(),
                if action == "ProcessPartial" {
                    &b"a=pe"[..]
                } else {
                    b""
                }
            );
            assert_eq!(decision.rejected(), rejected);
            assert_eq!(tx.messages().len(), usize::from(!rejected));
            assert_eq!(tx.request_body(), Some(b"a=pear".as_slice()));
            if action.is_empty() {
                assert_eq!(
                    rules.request_body_policy().action,
                    BodyLimitAction::Unspecified
                );
            }
        }
    }
}

#[test]
fn omitted_action_preserves_limits_boundaries_and_no_files_error() {
    for (limit, no_files, body, error) in [
        (4, 64, &b"a=pe"[..], false),
        (4, 64, &b""[..], false),
        (0, 0, &b"a=pear"[..], false),
        (64, 4, &b"a=pear"[..], true),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRequestBodyLimit {limit}\nSecRequestBodyNoFilesLimit {no_files}\nSecAction \"id:281503,phase:2,pass,log,msg:'body phase'\"\n"
        )).unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let decision = tx.request_body_decision().unwrap();
        assert_eq!(decision.inbound_data_error(), error);
        assert!(!decision.rejected());
        assert_eq!(decision.inspected_body(), if error { b"" } else { body });
        assert_eq!(tx.messages().len(), 1);
    }
}

#[test]
fn explicit_action_order_and_invalid_action_are_unchanged() {
    let rules = Engine
        .load("SecRequestBodyLimitAction Reject\nSecRequestBodyLimitAction ProcessPartial\n")
        .unwrap();
    assert_eq!(
        rules.request_body_policy().action,
        BodyLimitAction::ProcessPartial
    );
    assert!(
        Engine
            .load("SecRequestBodyLimitAction Unspecified\n")
            .is_err()
    );
}
