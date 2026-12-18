//! Interventions do not suppress a finalized Native Serial audit record.
use modsec::{
    AuditSerialContext, AuditTextError, AuditTimeProvenance, Engine, Header, Outcome, Request,
};

fn context() -> AuditSerialContext<'static> {
    AuditSerialContext {
        boundary: "garden",
        timestamp: "18/Dec/2026:12:00:00",
        utc_offset_minutes: 0,
        time_provenance: AuditTimeProvenance::Synthetic,
    }
}

#[test]
fn serial_records_header_denial_without_resuming_rules_or_inventing_host_facts() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts ABFHZ\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:8761,phase:1,deny,status:418,msg:'garden'\"\n",
        "SecAction \"id:8762,phase:2,pass,setvar:tx.later=1\"\n",
    )).unwrap();
    let request = || {
        Request::with_uri(b"POST", b"/garden")
            .with_unique_id(b"garden-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_protocol(b"HTTP/1.1")
    };
    let mut tx = rules.transaction(request());
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny { status: 418, .. }
    ));
    assert_eq!(tx.tx_get("later").unwrap(), None);
    tx.process_logging().unwrap();
    // An intervention is not UnavailableRecord; missing selected host facts
    // still fail explicitly rather than producing an invented response.
    assert_eq!(
        tx.serialize_audit_serial(context()),
        Err(AuditTextError::MissingSectionFacts(modsec::AuditLogPart::F))
    );

    let headers = [Header {
        name: b"Content-Length",
        value: b"0",
    }];
    let mut tx = rules.transaction(request());
    tx.process_request_headers().unwrap();
    tx.attach_response_status(418).unwrap();
    tx.attach_response_protocol(b"HTTP/1.1").unwrap();
    tx.attach_response_headers(&headers).unwrap();
    tx.process_response_headers().unwrap();
    tx.process_logging().unwrap();
    let record = tx.serialize_audit_serial(context()).unwrap().unwrap();
    let text = std::str::from_utf8(&record).unwrap();
    assert!(text.contains("POST /garden HTTP/1.1\n"));
    assert!(text.contains("HTTP/1.1 418\nContent-Length: 0\n"));
    assert!(text.contains("Access denied with code 418 (phase 1)."));
    assert!(text.contains("[id \"8761\"]"));
    assert!(!text.contains("8762"));
    assert!(text.ends_with("---garden---Z--\n\n"));
    assert_eq!(
        tx.serialize_audit_serial(context()).unwrap().unwrap(),
        record
    );
}

#[test]
fn serial_az_denial_requires_no_unselected_response_facts_and_keeps_isolation() {
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine RelevantOnly\nSecAuditLogParts AZ\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8763,phase:1,deny,status:403\"\n").unwrap();
    for (method, selected) in [(b"POST".as_slice(), true), (b"GET".as_slice(), false)] {
        let mut tx = rules.transaction(
            Request::with_uri(method, b"/garden")
                .with_unique_id(b"garden-id")
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80"),
        );
        tx.process_request_headers().unwrap();
        tx.attach_response_status(if selected { 403 } else { 200 })
            .unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            tx.serialize_audit_serial(context()).unwrap().is_some(),
            selected
        );
    }
}
