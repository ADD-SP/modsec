use modsec::{
    Engine, Header, Request, RequestBodyAttachError, RequestBodyBuffer, RequestBodySegments,
    TransactionError,
};

#[test]
fn borrowed_segments_complete_as_one_form_body_and_match_contiguous_input() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS:fruit \"@streq pear\" \"id:998802,phase:2,pass\"\nSecRule REQUEST_BODY_LENGTH \"@eq 10\" \"id:998803,phase:2,pass\"\nSecRule REQUEST_BODY \"@contains pear\" \"id:998804,phase:2,pass\"\n").unwrap();
    let left = b"fruit=pe";
    let right = b"ar";
    let mut segments = RequestBodySegments::new();
    segments.append(left).unwrap();
    segments.append(b"").unwrap();
    segments.append(right).unwrap();
    assert_eq!(segments.len(), 10);
    let mut storage = RequestBodyBuffer::new();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut split = rules.transaction(Request::new("POST").with_headers(&headers));
    split.process_request_headers().unwrap();
    split
        .set_request_body_segments(&segments, &mut storage)
        .unwrap();
    assert_eq!(split.request_body(), Some(b"fruit=pear".as_slice()));
    assert_eq!(
        split.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        split.request_body_arguments().unwrap()[0].value.as_bytes(),
        b"pear"
    );
    assert_eq!(
        split
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [998802, 998803, 998804]
    );

    let mut whole = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"fruit=pear"),
    );
    whole.process_request_headers().unwrap();
    assert_eq!(
        whole.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        whole.request_body_arguments().unwrap()[0].value.as_bytes(),
        b"pear"
    );
    assert_eq!(whole.request_body(), Some(b"fruit=pear".as_slice()));
    assert_eq!(
        whole
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [998802, 998803, 998804]
    );
}

#[test]
fn segment_attach_errors_are_typed_recoverable_and_empty_is_present() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut body = RequestBodySegments::new();
    body.append(b"").unwrap();
    let mut storage = RequestBodyBuffer::new();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.set_request_body_segments(&body, &mut storage),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert_eq!(tx.request_body(), None);
    drop(tx);
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    tx.set_request_body_segments(&body, &mut storage).unwrap();
    assert_eq!(tx.request_body(), Some(&[][..]));
    drop(tx);
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"present"));
    tx.process_request_headers().unwrap();
    assert!(matches!(
        tx.set_request_body_segments(&body, &mut storage),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));
}

#[test]
fn split_chunks_attach_once_and_match_whole_body_phase_result() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_BODY \"@contains pear\" \"id:998801,phase:2,deny,status:451\"\n").unwrap();
    let mut staged = RequestBodyBuffer::new();
    staged.append(b"fruit=pe").unwrap();
    staged.append(b"").unwrap();
    staged.append(b"ar").unwrap();
    assert_eq!(staged.as_slice(), b"fruit=pear");
    let mut split = rules.transaction(Request::new("POST"));
    assert_eq!(
        split.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    split.set_request_body(staged.as_slice()).unwrap();
    assert_eq!(split.request_body(), Some(b"fruit=pear".as_slice()));
    assert_eq!(
        split.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 451,
            rule_id: 998801
        }
    );
    let mut whole = rules.transaction(Request::new("POST").with_request_body(b"fruit=pear"));
    assert_eq!(
        whole.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        whole.process_request_body().unwrap(),
        modsec::Outcome::Deny {
            status: 451,
            rule_id: 998801
        }
    );
}

#[test]
fn empty_present_absent_failed_attach_and_fresh_reuse_are_distinct() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut buf = RequestBodyBuffer::new();
    buf.append(b"old").unwrap();
    buf.clear();
    buf.append(b"").unwrap();
    let mut absent = rules.transaction(Request::new("POST"));
    assert!(matches!(
        absent.set_request_body(buf.as_slice()),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert_eq!(absent.request_body(), None);
    absent.process_request_headers().unwrap();
    absent.set_request_body(buf.as_slice()).unwrap();
    assert_eq!(absent.request_body(), Some(&[][..]));
    drop(absent);
    let mut next = rules.transaction(Request::new("POST"));
    buf.clear();
    buf.append(b"fresh").unwrap();
    next.process_request_headers().unwrap();
    next.set_request_body(buf.as_slice()).unwrap();
    assert_eq!(next.request_body(), Some(b"fresh".as_slice()));
}
