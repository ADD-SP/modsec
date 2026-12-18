use modsec::{Engine, Header, Outcome, Request, Transaction, TransactionReadError};

fn scalar(tx: &Transaction<'_, '_>, name: &[u8]) -> Vec<u8> {
    let values = tx.readback(name).unwrap().unwrap();
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].key, None);
    assert!(matches!(values[0].bytes, std::borrow::Cow::Borrowed(_)));
    values[0].bytes.to_vec()
}

#[test]
fn body_scalars_project_through_standalone_grouped_rules_and_phase_readback() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/body-projection/normal.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    assert_eq!(scalar(&tx, b"RESPONSE_BODY"), b"");
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 4);
    tx.set_request_body(b"apple").unwrap();
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    tx.process_request_body().unwrap();
    assert_eq!(scalar(&tx, b"request_body"), b"apple");
    assert_eq!(tx.tx_get("hit").unwrap(), Some(b"1".as_slice()));
    tx.attach_response_headers(&headers).unwrap();
    tx.process_response_headers().unwrap();
    tx.submit_response_body(b"apple").unwrap();
    assert_eq!(scalar(&tx, b"RESPONSE_BODY"), b"");
    tx.process_response_body().unwrap();
    assert_eq!(scalar(&tx, b"response_body"), b"apple");
    tx.process_logging().unwrap();
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"apple");
    assert_eq!(scalar(&tx, b"RESPONSE_BODY"), b"apple");
    assert_eq!(tx.messages().len(), 20);
    for phase in 1..=5 {
        let labels: Vec<_> = tx
            .messages()
            .iter()
            .skip((phase - 1) * 4)
            .take(4)
            .map(|m| m.message.as_deref().unwrap())
            .collect();
        assert!(
            labels
                .iter()
                .all(|label| label.starts_with(&format!("p{phase}-")))
        );
    }
}

#[test]
fn empty_disabled_unselected_and_partial_bodies_keep_distinct_host_attachments() {
    for (configuration, response_type, expected_request, expected_response) in [
        (
            "SecRequestBodyAccess On\nSecResponseBodyAccess On\n",
            b"text/plain".as_slice(),
            b"apple".as_slice(),
            b"apple".as_slice(),
        ),
        (
            "SecRequestBodyAccess Off\nSecResponseBodyAccess Off\n",
            b"text/plain",
            b"",
            b"",
        ),
        (
            "SecRequestBodyAccess On\nSecResponseBodyAccess On\n",
            b"application/octet-stream",
            b"apple",
            b"",
        ),
        (
            "SecRequestBodyAccess On\nSecResponseBodyAccess On\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction ProcessPartial\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction ProcessPartial\n",
            b"text/plain",
            b"app",
            b"app",
        ),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecResponseBodyMimeType text/plain\n{configuration}SecRule REQUEST_BODY \"@streq apple\" \"id:1,phase:5,pass,setvar:tx.apple=1\"\nSecRule RESPONSE_BODY \"@rx ^$\" \"id:2,phase:5,pass,setvar:tx.empty=1\"\n")).unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: response_type,
        }];
        let mut tx = rules.transaction(Request::new("POST").with_request_body(b"apple"));
        tx.process_request_headers().unwrap();
        assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
        tx.process_request_body().unwrap();
        tx.attach_response_headers(&headers).unwrap();
        tx.process_response_headers().unwrap();
        tx.submit_response_body(b"apple").unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(scalar(&tx, b"REQUEST_BODY"), expected_request);
        assert_eq!(scalar(&tx, b"RESPONSE_BODY"), expected_response);
        assert_eq!(
            tx.tx_get("apple").unwrap().is_some(),
            expected_request == b"apple"
        );
        assert_eq!(
            tx.tx_get("empty").unwrap().is_some(),
            expected_response.is_empty()
        );
        assert_eq!(tx.request_body(), Some(b"apple".as_slice()));
    }
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    assert_eq!(scalar(&tx, b"RESPONSE_BODY"), b"");
    assert_eq!(tx.request_body(), None);
    assert_eq!(tx.response_body(), None);
}

#[test]
fn body_projection_does_not_change_access_off_limit_rejection_or_selector_errors() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess Off\nSecRequestBodyLimit 3\nSecRequestBodyLimitAction Reject\n").unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::RequestBodyRejected { status: 403 }
    );
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    assert_eq!(tx.request_body(), Some(b"apple".as_slice()));
    for selector in [
        "REQUEST_BODY:key",
        "RESPONSE_BODY:key",
        "REQUEST_METHOD|REQUEST_BODY:key",
        "REQUEST_METHOD|RESPONSE_BODY:key",
    ] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {selector} \"@streq apple\" \"id:1,phase:2,pass\"\n"
                ))
                .is_err()
        );
        assert!(matches!(
            tx.readback(selector.as_bytes()),
            Err(TransactionReadError::UnsupportedSelector(_))
        ));
    }
}

#[test]
fn body_readback_preserves_ordinary_non_utf8_and_nul_bytes() {
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On\n")
        .unwrap();
    let bytes = [0xff, 0, b'a'];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_request_body(&bytes)
            .with_response_body(&bytes),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), bytes);
    assert_eq!(scalar(&tx, b"RESPONSE_BODY"), bytes);
}

#[test]
fn attached_request_body_is_not_published_when_request_body_phase_is_skipped() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_BODY \"@rx ^$\" \"id:1,phase:3,pass,setvar:tx.empty=1\"\nSecRule REQUEST_BODY \"@streq apple\" \"id:2,phase:5,pass,setvar:tx.leaked=1\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    assert_eq!(tx.tx_get("empty").unwrap(), Some(b"1".as_slice()));
    assert_eq!(tx.tx_get("leaked").unwrap(), None);
    assert_eq!(tx.request_body(), Some(b"apple".as_slice()));
}

#[test]
fn omitted_limit_action_keeps_discarded_body_empty_through_later_projection() {
    let rules = Engine.load("SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 3\nSecRule REQUEST_BODY \"@rx ^$\" \"id:1,phase:2,pass,setvar:tx.p2=1\"\nSecRule REQUEST_BODY \"@rx ^$\" \"id:2,phase:3,pass,setvar:tx.p3=1\"\nSecRule REQUEST_BODY \"@streq apple\" \"id:3,phase:5,pass,setvar:tx.leaked=1\"\n").unwrap();
    assert_eq!(
        rules.request_body_policy().action,
        modsec::BodyLimitAction::Unspecified
    );
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    assert_eq!(tx.tx_get("p2").unwrap(), Some(b"1".as_slice()));
    tx.process_response_headers().unwrap();
    assert_eq!(tx.tx_get("p3").unwrap(), Some(b"1".as_slice()));
    tx.process_logging().unwrap();
    assert_eq!(scalar(&tx, b"REQUEST_BODY"), b"");
    assert_eq!(tx.tx_get("leaked").unwrap(), None);
    assert_eq!(tx.request_body(), Some(b"apple".as_slice()));
}
