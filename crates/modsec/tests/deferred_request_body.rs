use modsec::{Engine, Request, RequestBodyAttachError, TransactionError};

#[test]
fn whole_borrowed_body_is_available_to_phase_two_and_only_once() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecRule REQUEST_BODY \"@contains pear\" \"id:998101,phase:2,deny,status:451\"\n",
    ).unwrap();
    let body = [
        b'f', b'r', b'u', b'i', b't', b'=', b'p', b'e', b'a', b'r', 0, 0xff,
    ];
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    tx.set_request_body(&body).unwrap();
    assert_eq!(tx.request_body().unwrap().as_ptr(), body.as_ptr());
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 451,
            rule_id: 998101
        }
    );
    assert_eq!(tx.request_body(), Some(body.as_slice()));
    assert!(matches!(
        tx.set_request_body(b"later"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));
}

#[test]
fn lifecycle_errors_do_not_mutate_absent_body() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.set_request_body(b"x"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert_eq!(tx.request_body(), None);
    tx.process_request_headers().unwrap();
    tx.set_request_body(&[]).unwrap();
    assert_eq!(tx.request_body(), Some(&[][..]));
    assert!(matches!(
        tx.set_request_body(b"x"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));
}

#[test]
fn builder_body_is_already_present_and_phase_two_is_too_late() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut supplied = rules.transaction(Request::new("POST").with_request_body(b""));
    supplied.process_request_headers().unwrap();
    assert!(matches!(
        supplied.set_request_body(b"x"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));
    let mut late = rules.transaction(Request::new("POST"));
    late.process_request_headers().unwrap();
    late.process_request_body().unwrap();
    assert!(matches!(
        late.set_request_body(b"x"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::TooLate
        ))
    ));
}

#[test]
fn borrowed_body_transaction_moves_through_scoped_thread() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecRule REQUEST_BODY \"@contains pear\" \"id:998102,phase:2,deny,status:452\"\n",
    ).unwrap();
    let body = [b'p', b'e', b'a', b'r', 0, 0xfe];
    std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            let mut tx = rules.transaction(Request::new("POST"));
            tx.process_request_headers().unwrap();
            tx.set_request_body(&body).unwrap();
            assert_eq!(tx.request_body().unwrap().as_ptr(), body.as_ptr());
            assert_eq!(
                tx.process_request_body().unwrap(),
                modsec::Outcome::Deny {
                    status: 452,
                    rule_id: 998102
                }
            );
        });
        handle.join().unwrap();
    });
}
