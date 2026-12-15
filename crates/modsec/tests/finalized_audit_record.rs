use modsec::{AuditLogPart, Engine, Header, Request};

#[test]
fn finalized_view_is_gated_selected_ordered_and_transaction_local() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts HBF\nSecRuleEngine On\n")
        .unwrap();
    let headers = [Header {
        name: b"x-fruit",
        value: b"one",
    }];
    let request = Request::with_uri(b"PATCH", b"/fruit")
        .with_protocol(b"HTTP/1.1")
        .with_headers(&headers)
        .with_response_status(200)
        .with_response_protocol(b"HTTP/2")
        .with_response_headers(&[Header {
            name: b"x-reply",
            value: b"two",
        }]);
    let mut tx = rules.transaction(request);
    assert!(tx.finalized_audit_record().is_none());
    tx.process_request_headers().unwrap();
    assert!(tx.finalized_audit_record().is_none());
    tx.process_logging().unwrap();
    let record = tx.finalized_audit_record().unwrap();
    assert!(record.logging_processed);
    assert!(record.request_headers_processed);
    let parts: Vec<_> = record.sections.iter().map(|s| s.part).collect();
    assert_eq!(
        parts,
        [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::F,
            AuditLogPart::H,
            AuditLogPart::Z
        ]
    );
    let b = record
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::B)
        .unwrap();
    assert_eq!(b.request_headers.unwrap()[0].value, b"one");
    assert_eq!(b.request_method, Some(&b"PATCH"[..]));
    assert_eq!(b.request_uri, Some(&b"/fruit"[..]));
    assert_eq!(b.request_protocol, Some(&b"HTTP/1.1"[..]));
    assert_eq!(b.response_protocol, None);
    assert_eq!(b.response_status, None);
    let f = record
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::F)
        .unwrap();
    assert_eq!(f.response_protocol, Some(&b"HTTP/2"[..]));
    assert_eq!(f.response_status, Some(200));
    assert_eq!(f.request_method, None);
    assert!(
        record
            .sections
            .iter()
            .find(|s| s.part == AuditLogPart::C)
            .is_none()
    );
    assert_eq!(
        tx.finalized_audit_record().unwrap().sections.len(),
        record.sections.len()
    );

    let off = Engine.load("SecAuditEngine Off\n").unwrap();
    let mut ineligible = off.transaction(Request::new("GET"));
    ineligible.process_request_headers().unwrap();
    ineligible.process_logging().unwrap();
    assert!(ineligible.finalized_audit_record().is_none());

    let mut separate = rules.transaction(Request::new("POST"));
    assert!(separate.finalized_audit_record().is_none());
    separate.process_request_headers().unwrap();
    separate.process_logging().unwrap();
    assert!(
        separate
            .finalized_audit_record()
            .unwrap()
            .sections
            .iter()
            .all(|s| s.request_headers != Some(&headers))
    );
    let separate_b = separate
        .finalized_audit_record()
        .unwrap()
        .sections
        .into_iter()
        .find(|s| s.part == AuditLogPart::B)
        .unwrap();
    assert_eq!(separate_b.request_method, Some(&b"POST"[..]));
    assert_eq!(separate_b.request_uri, Some(&b""[..]));
    assert_eq!(separate_b.request_protocol, None);
    let separate_f = separate
        .finalized_audit_record()
        .unwrap()
        .sections
        .into_iter()
        .find(|s| s.part == AuditLogPart::F)
        .unwrap();
    assert_eq!(separate_f.response_protocol, None);
    assert_eq!(separate_f.response_status, None);
}
