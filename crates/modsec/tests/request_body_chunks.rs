use modsec::{Engine, Request, RequestBodyAttachError, RequestBodyBuffer, TransactionError};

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
