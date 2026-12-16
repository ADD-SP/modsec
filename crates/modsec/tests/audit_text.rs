use modsec::{AuditTextContext, Engine, Request};

#[test]
fn serializes_finalized_a_z_bytes_per_transaction() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZ\nSecRuleEngine On\n")
        .unwrap();
    let render = |id| {
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/fruit")
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80")
                .with_unique_id(b"fruit-unique"),
        );
        assert!(
            tx.serialize_audit_text(AuditTextContext {
                transaction_id: id,
                boundary: "fruit",
                timestamp: "20261216-120000"
            })
            .unwrap()
            .is_none()
        );
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx.serialize_audit_text(AuditTextContext {
            transaction_id: id,
            boundary: "fruit",
            timestamp: "20261216-120000",
        })
        .unwrap()
        .unwrap()
    };
    let a = render("tx-one");
    let b = render("tx-two");
    assert!(a.starts_with(
        b"--fruit-A--\n20261216-120000 tx-one fruit-unique 192.0.2.1 1234 192.0.2.2 80\n"
    ));
    assert!(a.ends_with(b"--fruit-Z--\n"));
    assert_ne!(a, b);
}

#[test]
fn selected_unsupported_parts_and_bad_context_are_explicit() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts B\nSecRuleEngine On\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let ctx = AuditTextContext {
        transaction_id: "x",
        boundary: "fruit",
        timestamp: "20261216-120000",
    };
    assert!(matches!(
        tx.serialize_audit_text(ctx),
        Err(modsec::AuditTextError::UnsupportedSection(
            modsec::AuditLogPart::B
        ))
    ));
    let bad = AuditTextContext {
        boundary: "bad--boundary",
        ..ctx
    };
    assert_eq!(
        tx.serialize_audit_text(bad),
        Err(modsec::AuditTextError::InvalidContext)
    );
    let long_id = "x".repeat(129);
    let oversized = AuditTextContext {
        transaction_id: &long_id,
        ..ctx
    };
    assert_eq!(
        tx.serialize_audit_text(oversized),
        Err(modsec::AuditTextError::InvalidContext)
    );
}

#[test]
fn does_not_serialize_request_header_intervention() {
    let rules = Engine
        .load(concat!(
            "SecAuditEngine On\n",
            "SecAuditLogParts AZ\n",
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny { status: 403, .. }
    ));
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(true));
    assert_eq!(
        tx.serialize_audit_text(AuditTextContext {
            transaction_id: "tx-denied",
            boundary: "fruit",
            timestamp: "20261216-120000",
        })
        .unwrap(),
        None
    );
}

#[test]
fn omitted_audit_configuration_has_no_serializable_record() {
    // Audit is disabled by default; serialization must honor that decision.
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(false));
    assert_eq!(
        tx.serialize_audit_text(AuditTextContext {
            transaction_id: "tx-no-audit",
            boundary: "fruit",
            timestamp: "20261216-120000",
        })
        .unwrap(),
        None
    );
}

#[test]
fn missing_connection_fact_pair_is_typed_error() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZ\nSecRuleEngine On\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.serialize_audit_text(AuditTextContext {
            transaction_id: "tx",
            boundary: "fruit",
            timestamp: "20261216-120000",
        }),
        Err(modsec::AuditTextError::IncompleteConnectionFacts)
    );
}
