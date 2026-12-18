use modsec::{AuditSerialContext, AuditTextContext, AuditTimeProvenance, Engine, Request};

fn context() -> AuditSerialContext<'static> {
    AuditSerialContext {
        boundary: "fruit",
        timestamp: "18/Dec/2026:12:00:00",
        utc_offset_minutes: 0,
        time_provenance: AuditTimeProvenance::Synthetic,
    }
}

#[test]
fn selected_native_placeholders_have_exact_framing_and_canonical_order() {
    for (parts, suffix) in [
        ("AHZ", "\n---fruit---H--\n\n"),
        ("ADZ", "---fruit---D--\n\n\n"),
        ("AGZ", "\n---fruit---G--\n\n"),
        ("AIZ", "\n---fruit---I--\n\n"),
        ("AJZ", "\n---fruit---J--\n\n"),
        ("AKZ", "\n---fruit---K--\n\n"),
        (
            "KJIGDZ",
            "---fruit---D--\n\n\n---fruit---G--\n\n---fruit---I--\n\n---fruit---J--\n\n---fruit---K--\n\n",
        ),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts {parts}\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/garden")
                .with_unique_id(b"pear")
                .with_protocol(b"HTTP/1.1")
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80"),
        );
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let expected = format!(
            "---fruit---A--\n[18/Dec/2026:12:00:00 +0000] pear 192.0.2.1 1234 192.0.2.2 80\n{suffix}---fruit---Z--\n\n"
        );
        assert_eq!(
            tx.serialize_audit_serial(context()).unwrap().unwrap(),
            expected.as_bytes(),
            "{parts}"
        );
        if parts != "AHZ" {
            assert!(matches!(
                tx.serialize_audit_text(AuditTextContext {
                    boundary: "fruit",
                    transaction_id: "pear",
                    timestamp: "20261218-120000"
                }),
                Err(modsec::AuditTextError::UnsupportedSection(_))
            ));
        }
    }
}

#[test]
fn recommended_parts_serialize_without_inventing_placeholder_content() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts ABIJDEFHZ\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/garden")
            .with_unique_id(b"pear")
            .with_protocol(b"HTTP/1.1")
            .with_response_protocol(b"HTTP/1.1")
            .with_response_status(200)
            .with_response_headers(&[])
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.serialize_audit_serial(context()).unwrap().unwrap(), b"---fruit---A--\n[18/Dec/2026:12:00:00 +0000] pear 192.0.2.1 1234 192.0.2.2 80\n---fruit---B--\nGET /garden HTTP/1.1\n\n---fruit---D--\n\n---fruit---F--\nHTTP/1.1 200\n\n---fruit---H--\n\n---fruit---I--\n\n---fruit---J--\n\n---fruit---Z--\n\n");
}
