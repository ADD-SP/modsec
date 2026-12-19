use modsec::{AuditSerialContext, AuditTextContext, AuditTimeProvenance, Engine, Header, Request};

#[test]
fn configured_serial_audit_prefix_precedes_generated_record() {
    let rules = Engine
        .load(concat!(
            "SecAuditEngine On\nSecAuditLogType Serial\nSecAuditLog audit.log\n",
            "SecAuditLogPrefix older\nSecAuditLogPrefix prefix probe\nSecAuditLogParts AZ\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"prefix-id"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let record = tx
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(record.starts_with(b"prefix probe---fruitbnd---A--\n"));
    assert!(
        record
            .windows(b"prefix probe---fruitbnd---Z--\n".len())
            .any(|w| w == b"prefix probe---fruitbnd---Z--\n")
    );
    assert!(record.ends_with(b"---fruitbnd---Z--\nprefix probe\n"));
    assert!(Engine.load("SecAuditLogPrefix \"unterminated\n").is_err());
    assert!(Engine.load("SecAuditLogPrefix \"bad\nvalue\"\n").is_err());
    assert!(Engine.load("SecAuditLogPrefix\n").is_err());
    assert!(Engine.load("SecAuditLogPrefix \"\"\n").is_err());
}

fn serial_context() -> AuditSerialContext<'static> {
    AuditSerialContext {
        boundary: "fruitbnd",
        timestamp: "17/Dec/2026:12:00:00",
        utc_offset_minutes: 345,
        time_provenance: AuditTimeProvenance::Synthetic,
    }
}

#[test]
fn native_shaped_serial_binds_effective_identity_and_reuses_it() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZ\nsecauditlogformat native\n")
        .unwrap();
    assert_eq!(rules.audit_log_format(), modsec::AuditLogFormat::Native);
    let request = |id| {
        Request::with_uri(b"GET", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(id)
    };
    let mut first = rules.transaction(request(b"apple"));
    first.process_request_headers().unwrap();
    first.process_logging().unwrap();
    let a = first
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(a.starts_with(b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] apple "));
    assert!(a.windows(2).any(|bytes| bytes == b"\n\n"));
    assert!(a.ends_with(b"---fruitbnd---Z--\n\n"));
    assert_eq!(
        first
            .serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
        a
    );
    let mut second = rules.transaction(request(b"pear"));
    second.process_request_headers().unwrap();
    second.process_logging().unwrap();
    let b = second
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(b.windows(5).any(|part| part == b"pear "));
    assert_ne!(a, b);
}

#[test]
fn absent_identity_requires_opt_in_generated_correlation_and_validation_is_typed() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZ\n")
        .unwrap();
    let request = || {
        Request::with_uri(b"GET", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
    };
    let mut plain = rules.transaction(request());
    plain.process_request_headers().unwrap();
    plain.process_logging().unwrap();
    assert_eq!(
        plain.serialize_audit_serial(serial_context()),
        Err(modsec::AuditTextError::MissingTransactionIdentity)
    );
    let mut correlated = rules.transaction_with_correlation(request()).unwrap();
    correlated.process_request_headers().unwrap();
    correlated.process_logging().unwrap();
    let record = correlated
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(record.starts_with(b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] "));
    let invalid = AuditSerialContext {
        utc_offset_minutes: 901,
        ..serial_context()
    };
    assert_eq!(
        correlated.serialize_audit_serial(invalid),
        Err(modsec::AuditTextError::InvalidContext)
    );
}

#[test]
fn disabled_audit_does_not_require_identity() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.serialize_audit_serial(serial_context()).unwrap(), None);
}

#[test]
fn native_serial_emits_selected_request_and_response_bodies() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZEC\n")
        .unwrap();
    let body = b"apple pear";
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_request_body(body)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit-id"),
    );
    tx.process_request_headers().unwrap();
    tx.attach_response_body(b"mango plum").unwrap();
    tx.process_logging().unwrap();
    let record = tx
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert_eq!(
        record,
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---C--\napple pear\n\n---fruitbnd---E--\nmango plum\n\n\n---fruitbnd---Z--\n\n"
    );
    let c = b"---fruitbnd---C--\napple pear\n\n";
    let e = b"---fruitbnd---E--\nmango plum\n\n";
    assert!(record.windows(c.len()).any(|window| window == c));
    assert!(record.windows(e.len()).any(|window| window == e));
    let c_at = record
        .windows(c.len())
        .position(|window| window == c)
        .unwrap();
    let e_at = record
        .windows(e.len())
        .position(|window| window == e)
        .unwrap();
    assert!(c_at < e_at);
    assert!(record.ends_with(b"---fruitbnd---Z--\n\n"));
}

#[test]
fn native_serial_escapes_cr_and_lf_only_in_selected_response_body_text() {
    let rules = Engine
        .load(concat!(
            "SecAuditEngine On\nSecAuditLogParts AZE\n",
            "SecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"Host",
            value: b"basket.invalid",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_response_headers(&headers)
            .with_unique_id(b"fruit-id"),
    );
    tx.process_request_headers().unwrap();
    tx.attach_response_body(b"guava\r\nquince\rplum").unwrap();
    tx.process_logging().unwrap();
    let record = tx
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();

    assert!(
        record
            .windows(27)
            .any(|part| part == b"guava\\x0d\\x0aquince\\x0dplum")
    );
    assert!(
        !record
            .windows(b"guava\r\nquince\rplum".len())
            .any(|part| part == b"guava\r\nquince\rplum")
    );
}

#[test]
fn native_serial_uses_processed_partial_body_prefixes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts AZCE\n",
            "SecRequestBodyLimit 5\nSecRequestBodyLimitAction ProcessPartial\n",
            "SecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n",
            "SecResponseBodyLimit 5\nSecResponseBodyLimitAction ProcessPartial\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"Host",
            value: b"basket.invalid",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"apple pear")
            .with_response_headers(&headers)
            .with_response_body(b"mango plum")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit-id"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    let record = tx
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(record.windows(5).any(|bytes| bytes == b"apple"));
    assert!(record.windows(5).any(|bytes| bytes == b"mango"));
    assert!(!record.windows(10).any(|bytes| bytes == b"apple pear"));
    assert!(!record.windows(10).any(|bytes| bytes == b"mango plum"));
    assert!(record.ends_with(b"mango\n\n\n---fruitbnd---Z--\n\n"));
}

#[test]
fn native_serial_omits_empty_absent_and_unselected_body_sections() {
    let render = |parts: &str, request_body: Option<&[u8]>, response_body: Option<&[u8]>| {
        let rules = Engine
            .load(&format!("SecAuditEngine On\nSecAuditLogParts AZ{parts}\n"))
            .unwrap();
        let mut request = Request::with_uri(b"POST", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit-id");
        if let Some(body) = request_body {
            request = request.with_request_body(body);
        }
        let mut tx = rules.transaction(request);
        tx.process_request_headers().unwrap();
        if let Some(body) = response_body {
            tx.attach_response_body(body).unwrap();
        }
        tx.process_logging().unwrap();
        tx.serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap()
    };

    let empty = render("CE", Some(b""), Some(b""));
    assert!(!empty.windows(3).any(|part| part == b"-C-"));
    assert!(!empty.windows(3).any(|part| part == b"-E-"));
    let absent = render("CE", None, None);
    assert!(!absent.windows(3).any(|part| part == b"-C-"));
    assert!(!absent.windows(3).any(|part| part == b"-E-"));
    let unselected = render("", Some(b"apple"), Some(b"mango"));
    assert!(!unselected.windows(5).any(|part| part == b"apple"));
    assert!(!unselected.windows(5).any(|part| part == b"mango"));
    let request_only = render("C", Some(b"apple"), Some(b"mango"));
    assert!(request_only.windows(5).any(|part| part == b"apple"));
    assert!(!request_only.windows(5).any(|part| part == b"mango"));
    let request_with_empty_response = render("CE", Some(b"apple"), Some(b""));
    assert!(request_with_empty_response.ends_with(b"apple\n\n\n---fruitbnd---Z--\n\n"));
}

#[test]
fn native_serial_body_bytes_ignore_access_off() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts AZCE\nSecRequestBodyAccess Off\nSecResponseBodyAccess Off\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_request_body(b"apple pear")
            .with_response_body(b"mango plum")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit-id"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let bytes = tx
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(bytes.windows(10).any(|part| part == b"apple pear"));
    assert!(bytes.windows(10).any(|part| part == b"mango plum"));
}

#[test]
fn serial_timestamp_rejects_impossible_calendar_and_clock_fields() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZ\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    for timestamp in [
        "99/Jan/2026:12:00:00",
        "29/Feb/2025:12:00:00",
        "01/Jan/2026:24:00:00",
        "01/Jan/2026:12:60:00",
        "01/Jan/2026:12:00:61",
    ] {
        assert_eq!(
            tx.serialize_audit_serial(AuditSerialContext {
                timestamp,
                ..serial_context()
            }),
            Err(modsec::AuditTextError::InvalidContext),
            "accepted impossible timestamp {timestamp}"
        );
    }
}

#[test]
fn serial_timestamp_calendar_projection_is_validated_through_public_serialization() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_unique_id(b"fruit"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();

    let cases = [
        ("31/Jan/2024:23:59:60", "31/Jan/2024:23:59:60"),
        ("29/Feb/2024:00:00:00", "29/Feb/2024:00:00:00"),
        ("28/Feb/2023:12:34:56", "28/Feb/2023:12:34:56"),
        ("31/Mar/2024:12:34:56", "31/Mar/2024:12:34:56"),
        ("30/Apr/2024:12:34:56", "30/Apr/2024:12:34:56"),
        ("31/May/2024:12:34:56", "31/May/2024:12:34:56"),
        ("30/Jun/2024:12:34:56", "30/Jun/2024:12:34:56"),
        ("31/Jul/2024:12:34:56", "31/Jul/2024:12:34:56"),
        ("31/Aug/2024:12:34:56", "31/Aug/2024:12:34:56"),
        ("30/Sep/2024:12:34:56", "30/Sep/2024:12:34:56"),
        ("31/Oct/2024:12:34:56", "31/Oct/2024:12:34:56"),
        ("30/Nov/2024:12:34:56", "30/Nov/2024:12:34:56"),
        ("31/Dec/2024:12:34:56", "31/Dec/2024:12:34:56"),
    ];
    for (timestamp, rendered) in cases {
        let bytes = tx
            .serialize_audit_serial(AuditSerialContext {
                timestamp,
                ..serial_context()
            })
            .unwrap()
            .unwrap();
        let expected =
            format!("---fruitbnd---A--\n[{rendered} +0545] fruit 192.0.2.1 1234 192.0.2.2 80");
        assert!(bytes.starts_with(expected.as_bytes()), "{timestamp}");
    }

    for (offset, suffix) in [
        (-840, "-1400"),
        (-1, "-0001"),
        (0, "+0000"),
        (839, "+1359"),
        (840, "+1400"),
    ] {
        let bytes = tx
            .serialize_audit_serial(AuditSerialContext {
                utc_offset_minutes: offset,
                ..serial_context()
            })
            .unwrap()
            .unwrap();
        assert!(
            bytes
                .windows(suffix.len())
                .any(|part| part == suffix.as_bytes())
        );
    }

    for timestamp in [
        "01/XYZ/2024:12:00:00",
        "0x/Jan/2024:12:00:00",
        "01/Jan/20x4:12:00:00",
        "01/Jan/2024:2x:00:00",
        "01/Jan/2024:12:0x:00",
        "01/Jan/2024:12:00:0x",
        "29/Feb/2023:12:00:00",
        "31/Apr/2024:12:00:00",
        "00/Jan/2024:12:00:00",
        "01/Jan/2024:24:00:00",
        "01/Jan/2024:12:60:00",
        "01/Jan/2024:12:00:61",
    ] {
        assert_eq!(
            tx.serialize_audit_serial(AuditSerialContext {
                timestamp,
                ..serial_context()
            }),
            Err(modsec::AuditTextError::InvalidContext),
            "accepted invalid timestamp {timestamp}"
        );
    }
}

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
        .load("SecAuditEngine On\nSecAuditLogParts C\nSecRuleEngine On\n")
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
            modsec::AuditLogPart::C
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
fn serial_emits_selected_b_and_f_sections_in_finalized_order() {
    use modsec::Header;
    let req = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let rsp = [Header {
        name: b"X-Fruit",
        value: b"plum",
    }];
    let rules = Engine
        .load(
            "SecAuditEngine On\nSecAuditLogParts BF\nSecAuditLogFormat Native\nSecRuleEngine On\n",
        )
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_protocol(b"HTTP/1.1")
            .with_headers(&req)
            .with_response_headers(&rsp)
            .with_response_status(207)
            .with_response_protocol(b"HTTP/2")
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let bytes = tx
        .serialize_audit_serial(AuditSerialContext {
            time_provenance: AuditTimeProvenance::Synthetic,
            ..serial_context()
        })
        .unwrap()
        .unwrap();
    assert_eq!(
        bytes,
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---B--\nGET /fruit HTTP/1.1\nX-Fruit: apple\nX-Fruit: pear\n\n---fruitbnd---F--\nHTTP/1.1 207\nX-Fruit: plum\n\n---fruitbnd---Z--\n\n"
    );
    let b_marker = b"---fruitbnd---B--\n";
    let f_marker = b"---fruitbnd---F--\n";
    assert!(bytes.windows(b_marker.len()).any(|w| w == b_marker));
    assert!(bytes.windows(f_marker.len()).any(|w| w == f_marker));
    assert!(
        bytes
            .windows(b"GET /fruit HTTP/1.1\n".len())
            .any(|w| w == b"GET /fruit HTTP/1.1\n")
    );
    assert!(
        bytes
            .windows(b"HTTP/1.1 207\nX-Fruit: plum\n".len())
            .any(|w| w == b"HTTP/1.1 207\nX-Fruit: plum\n")
    );
    assert!(
        bytes
            .windows(b"X-Fruit: apple\nX-Fruit: pear\n".len())
            .any(|w| w == b"X-Fruit: apple\nX-Fruit: pear\n")
    );
    let a = bytes
        .windows(b_marker.len())
        .position(|w| w == b_marker)
        .unwrap();
    let b = bytes
        .windows(f_marker.len())
        .position(|w| w == f_marker)
        .unwrap();
    assert!(a < b);
    assert_eq!(bytes.windows(9).filter(|w| *w == b"X-Fruit: ").count(), 3);
}

#[test]
fn serial_b_final_section_matches_native_framing_before_z() {
    use modsec::Header;
    let req = [Header {
        name: b"X-Fruit",
        value: b"apple",
    }];
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts ABZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_protocol(b"HTTP/1.1")
            .with_headers(&req)
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.serialize_audit_serial(serial_context()).unwrap().unwrap(),
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---B--\nGET /fruit HTTP/1.1\nX-Fruit: apple\n\n\n---fruitbnd---Z--\n\n"
    );
}

#[test]
fn serial_b_only_and_text_b_f_sections_have_exact_bytes_and_changed_facts() {
    use modsec::Header;
    let apple = [Header {
        name: b"X-Fruit",
        value: b"apple",
    }];
    let pear = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts ABZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let render = |method: &'static [u8], uri: &'static [u8], header_value: &'static [u8]| {
        let mut tx = rules.transaction(
            Request::with_uri(method, uri)
                .with_protocol(b"HTTP/1.1")
                .with_headers(if header_value == b"apple" {
                    &apple
                } else {
                    &pear
                })
                .with_unique_id(b"fruit-id")
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80"),
        );
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx
    };
    let first = render(b"GET", b"/fruit", b"apple");
    let expected_serial = b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---B--\nGET /fruit HTTP/1.1\nX-Fruit: apple\n\n\n---fruitbnd---Z--\n\n";
    assert_eq!(
        first
            .serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
        expected_serial
    );
    assert_eq!(
        first.serialize_audit_text(AuditTextContext {
            transaction_id: "fruit-id", boundary: "fruit", timestamp: "20261216-120000",
        }).unwrap().unwrap(),
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nGET /fruit HTTP/1.1\nX-Fruit: apple\n\n--fruit-Z--\n"
    );
    let empty: [Header<'_>; 0] = [];
    let mut empty_headers = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_protocol(b"HTTP/1.1")
            .with_headers(&empty)
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    empty_headers.process_request_headers().unwrap();
    empty_headers.process_logging().unwrap();
    assert_eq!(
        empty_headers.serialize_audit_text(AuditTextContext {
            transaction_id: "fruit-id", boundary: "fruit", timestamp: "20261216-120000",
        }).unwrap().unwrap(),
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nGET /fruit HTTP/1.1\n\n--fruit-Z--\n"
    );
    let mut missing_headers = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    missing_headers.process_request_headers().unwrap();
    missing_headers.process_logging().unwrap();
    assert_eq!(
        missing_headers.serialize_audit_text(AuditTextContext {
            transaction_id: "fruit-id",
            boundary: "fruit",
            timestamp: "20261216-120000",
        }),
        Err(modsec::AuditTextError::MissingSectionFacts(
            modsec::AuditLogPart::B
        ))
    );
    let changed = render(b"POST", b"/other", b"pear");
    assert_eq!(
        changed.serialize_audit_serial(serial_context()).unwrap().unwrap(),
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---B--\nPOST /other HTTP/1.1\nX-Fruit: pear\n\n\n---fruitbnd---Z--\n\n"
    );
    let changed_bytes = changed
        .serialize_audit_text(AuditTextContext {
            transaction_id: "fruit-id",
            boundary: "fruit",
            timestamp: "20261216-120000",
        })
        .unwrap()
        .unwrap();
    assert_eq!(
        changed_bytes,
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nPOST /other HTTP/1.1\nX-Fruit: pear\n\n--fruit-Z--\n"
    );
}

#[test]
fn serial_f_only_has_exact_framing_and_missing_response_headers_are_typed() {
    use modsec::Header;
    let response = [Header {
        name: b"X-Fruit",
        value: b"plum",
    }];
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts AFZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let make_tx = |attach| {
        let request = Request::with_uri(b"GET", b"/fruit")
            .with_protocol(b"HTTP/1.1")
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_response_status(207)
            .with_response_protocol(b"HTTP/2");
        let request = if attach {
            request.with_response_headers(&response)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx
    };
    assert_eq!(
        make_tx(true)
            .serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---F--\nHTTP/1.1 207\nX-Fruit: plum\n\n---fruitbnd---Z--\n\n"
    );
    assert_eq!(
        make_tx(true)
            .serialize_audit_text(AuditTextContext {
                transaction_id: "fruit-id",
                boundary: "fruit",
                timestamp: "20261216-120000",
            })
            .unwrap()
            .unwrap(),
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nHTTP/2 207\nX-Fruit: plum\n\n--fruit-Z--\n"
    );
    assert_eq!(
        make_tx(false).serialize_audit_serial(serial_context()),
        Err(modsec::AuditTextError::MissingSectionFacts(
            modsec::AuditLogPart::F
        ))
    );
    assert_eq!(
        make_tx(false).serialize_audit_text(AuditTextContext {
            transaction_id: "fruit-id",
            boundary: "fruit",
            timestamp: "20261216-120000",
        }),
        Err(modsec::AuditTextError::MissingSectionFacts(
            modsec::AuditLogPart::F
        ))
    );
    let empty: [Header<'_>; 0] = [];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_protocol(b"HTTP/1.1")
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80")
            .with_response_status(207)
            .with_response_protocol(b"HTTP/2")
            .with_response_headers(&empty),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.serialize_audit_serial(serial_context()).unwrap().unwrap(),
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---F--\nHTTP/1.1 207\n\n---fruitbnd---Z--\n\n"
    );
}

#[test]
fn text_bf_sections_have_exact_status_ordered_headers_and_framing() {
    use modsec::Header;
    let request_headers = [
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let response_headers = [
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
        Header {
            name: b"X-Fruit",
            value: b"grape",
        },
    ];
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts ABFZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_protocol(b"HTTP/1.1")
            .with_headers(&request_headers)
            .with_response_headers(&response_headers)
            .with_response_status(207)
            .with_response_protocol(b"HTTP/2")
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.serialize_audit_text(AuditTextContext {
            transaction_id: "fruit-id",
            boundary: "fruit",
            timestamp: "20261216-120000",
        }).unwrap().unwrap(),
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nGET /fruit HTTP/1.1\nX-Fruit: apple\nX-Fruit: pear\n\nHTTP/2 207\nX-Fruit: plum\nX-Fruit: grape\n\n--fruit-Z--\n"
    );
    assert_eq!(
        tx.serialize_audit_serial(serial_context()).unwrap().unwrap(),
        b"---fruitbnd---A--\n[17/Dec/2026:12:00:00 +0545] fruit-id 192.0.2.1 1234 192.0.2.2 80\n---fruitbnd---B--\nGET /fruit HTTP/1.1\nX-Fruit: apple\nX-Fruit: pear\n\n---fruitbnd---F--\nHTTP/1.1 207\nX-Fruit: plum\nX-Fruit: grape\n\n---fruitbnd---Z--\n\n"
    );
    let native = tx
        .serialize_audit_text_native(AuditTextContext {
            transaction_id: "fruit-id",
            boundary: "fruit",
            timestamp: "20261216-120000",
        })
        .unwrap()
        .unwrap();
    assert!(native.windows(12).any(|part| part == b"HTTP/1.1 207"));
    assert!(!native.windows(10).any(|part| part == b"HTTP/2 207"));
}

#[test]
fn native_f_protocol_tracks_request_protocol_without_erasing_empty_or_missing_facts() {
    use modsec::Header;
    let response_headers = [
        Header {
            name: b"X-Fruit",
            value: b"plum",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
    ];
    let empty_headers: [Header<'_>; 0] = [];
    let f_rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts FZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let bf_rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts BFZ\nSecAuditLogFormat Native\n")
        .unwrap();
    let render = |parts: &str,
                  request_protocol: Option<&'static [u8]>,
                  response_protocol: &'static [u8],
                  attach_headers: bool| {
        let mut request = Request::with_uri(b"GET", b"/fruit")
            .with_response_status(202)
            .with_response_protocol(response_protocol)
            .with_unique_id(b"fruit-id")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80");
        if let Some(protocol) = request_protocol {
            request = request.with_protocol(protocol);
        }
        if attach_headers {
            request = request.with_response_headers(&response_headers);
        } else {
            request = request.with_response_headers(&empty_headers);
        }
        let mut tx = if parts == "FZ" {
            f_rules.transaction(request)
        } else {
            bf_rules.transaction(request)
        };
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx
    };
    let context = AuditTextContext {
        transaction_id: "fruit-id",
        boundary: "fruit",
        timestamp: "20261216-120000",
    };

    // Public counterexample: request HTTP/1.0 and response HTTP/1.1/status 202.
    let swapped = render("FZ", Some(b"HTTP/1.0"), b"HTTP/1.1", true);
    let native = swapped
        .serialize_audit_text_native(context)
        .unwrap()
        .unwrap();
    assert_eq!(
        native,
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nHTTP/1.0 202\nX-Fruit: plum\nX-Fruit: pear\n\n--fruit-Z--\n"
    );
    // Legacy keeps response bytes; Native Serial follows the request version.
    let legacy = swapped.serialize_audit_text(context).unwrap().unwrap();
    assert!(legacy.windows(12).any(|bytes| bytes == b"HTTP/1.1 202"));
    assert!(
        swapped
            .serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap()
            .windows(12)
            .any(|bytes| bytes == b"HTTP/1.0 202")
    );

    // Equal protocol control, and explicitly supplied empty response protocol.
    let equal = render("FZ", Some(b"HTTP/1.1"), b"HTTP/1.1", false);
    assert!(
        equal
            .serialize_audit_text_native(context)
            .unwrap()
            .unwrap()
            .windows(12)
            .any(|bytes| bytes == b"HTTP/1.1 202")
    );
    let empty = render("FZ", Some(b"HTTP/1.1"), b"", false);
    let empty_native = empty.serialize_audit_text_native(context).unwrap().unwrap();
    assert_eq!(
        empty_native,
        b"--fruit-A--\n20261216-120000 fruit-id fruit-id 192.0.2.1 1234 192.0.2.2 80\nHTTP/1.1 202\n\n--fruit-Z--\n"
    );
    assert!(
        empty
            .serialize_audit_text(context)
            .unwrap()
            .unwrap()
            .windows(5)
            .any(|bytes| bytes == b" 202\n")
    );

    // The facts are distinct from an absent request protocol; never guess it.
    let missing = render("FZ", None, b"HTTP/1.1", false);
    assert_eq!(
        missing.serialize_audit_text_native(context),
        Err(modsec::AuditTextError::MissingSectionFacts(
            modsec::AuditLogPart::F
        ))
    );

    assert_eq!(
        missing.serialize_audit_serial(serial_context()),
        Err(modsec::AuditTextError::MissingSectionFacts(
            modsec::AuditLogPart::F
        ))
    );

    // BF and full Serial controls protect the request projection and Serial path.
    let bf = render("BFZ", Some(b"HTTP/1.0"), b"HTTP/1.1", true);
    let bf_native = bf.serialize_audit_text_native(context).unwrap().unwrap();
    assert!(
        bf_native
            .windows(20)
            .any(|bytes| bytes == b"GET /fruit HTTP/1.0\n")
    );
    assert!(bf_native.windows(12).any(|bytes| bytes == b"HTTP/1.0 202"));
    let serial = bf
        .serialize_audit_serial(serial_context())
        .unwrap()
        .unwrap();
    assert!(serial.windows(12).any(|bytes| bytes == b"HTTP/1.0 202"));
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

#[test]
fn explicit_delivery_reports_sink_failure_and_allows_repeated_attempts() {
    struct Sink(Vec<Vec<u8>>);
    impl modsec::AuditSink for Sink {
        type Error = &'static str;
        fn write_record(
            &mut self,
            _: &modsec::AuditDestination,
            record: &[u8],
        ) -> Result<(), Self::Error> {
            self.0.push(record.to_vec());
            if self.0.len() == 1 {
                Err("synthetic sink failure")
            } else {
                Ok(())
            }
        }
    }
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\n",
            "SecAuditLog /synthetic/never-opened\nSecAuditLogParts AZ\n"
        ))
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
    let context = AuditTextContext {
        transaction_id: "fruit-tx",
        boundary: "fruit",
        timestamp: "20261216-120000",
    };
    let mut sink = Sink(Vec::new());
    assert_eq!(
        tx.deliver_audit_text(context, &mut sink),
        Ok(Some(Err("synthetic sink failure")))
    );
    assert_eq!(tx.deliver_audit_text(context, &mut sink), Ok(Some(Ok(()))));
    assert_eq!(sink.0.len(), 2);
    assert_eq!(sink.0[0], sink.0[1]);
}

#[test]
fn delivery_without_destination_or_finalized_record_never_calls_sink() {
    struct Sink(usize);
    impl modsec::AuditSink for Sink {
        type Error = &'static str;
        fn write_record(
            &mut self,
            _: &modsec::AuditDestination,
            _: &[u8],
        ) -> Result<(), Self::Error> {
            self.0 += 1;
            Ok(())
        }
    }
    let ctx = AuditTextContext {
        transaction_id: "fruit",
        boundary: "fruit",
        timestamp: "20261216-120000",
    };
    let plain = Engine.load("SecRuleEngine On").unwrap();
    let tx = plain.transaction(Request::new("GET"));
    let mut sink = Sink(0);
    assert_eq!(tx.deliver_audit_text(ctx, &mut sink), Ok(None));

    let configured = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\nSecAuditLog fruit.log\nSecAuditLogParts AZ").unwrap();
    let tx = configured.transaction(Request::new("GET"));
    assert_eq!(tx.deliver_audit_text(ctx, &mut sink), Ok(None));
    assert_eq!(sink.0, 0);
}
#[test]
fn json_audit_is_a_z_only_transaction_bound_and_escaped() {
    use modsec::{AuditLogFormat, AuditTextContext, Engine, Header, Request};
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AZ\n")
        .unwrap();
    assert_eq!(rules.audit_log_format(), AuditLogFormat::Json);
    let headers = [Header {
        name: b"Host",
        value: b"basket.invalid",
    }];
    let request = Request::with_uri(b"GET", b"/fruit")
        .with_headers(&headers)
        .with_protocol(b"HTTP/1.1")
        .with_response_status(200)
        .with_remote_addr(b"192.0.2.1")
        .with_remote_port(b"1234")
        .with_server_addr(b"192.0.2.2")
        .with_server_port(b"80");
    let mut tx = rules.transaction(request);
    assert_eq!(
        tx.serialize_audit_json(AuditTextContext {
            transaction_id: "x",
            boundary: "unused",
            timestamp: "20261217-120000"
        })
        .unwrap(),
        None
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let bytes = tx
        .serialize_audit_json(AuditTextContext {
            transaction_id: "id\"fruit",
            boundary: "unused",
            timestamp: "20261217-120000",
        })
        .unwrap()
        .unwrap();
    assert_eq!(bytes, b"{\"transaction\":{\"client_ip\":\"192.0.2.1\",\"time_stamp\":\"20261217-120000\",\"server_id\":\"unused\",\"client_port\":1234,\"host_ip\":\"192.0.2.2\",\"host_port\":80,\"unique_id\":\"id\\\"fruit\",\"is_interrupted\":false,\"request\":{\"method\":\"GET\",\"http_version\":\"HTTP/1.1\",\"hostname\":\"basket.invalid\",\"uri\":\"/fruit\"},\"response\":{\"http_code\":200}}}\n");
    let unsupported = Engine
        .load("SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts ABZ\n")
        .unwrap();
    let mut tx = unsupported.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.serialize_audit_json(AuditTextContext {
            transaction_id: "x",
            boundary: "unused",
            timestamp: "20261217-120000"
        })
        .unwrap_err(),
        modsec::AuditTextError::MissingSectionFacts(modsec::AuditLogPart::A)
    );
}

#[test]
fn json_audit_serializes_selected_ordinary_bodies_only() {
    use modsec::{AuditTextContext, Engine, Header, Request};
    let ctx = AuditTextContext {
        transaction_id: "fruit",
        boundary: "edge",
        timestamp: "20261217-120000",
    };
    let config =
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts ACEZ\n";
    let rules = Engine.load(config).unwrap();
    let headers = [Header {
        name: b"Host",
        value: b"basket.invalid",
    }];
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&headers)
            .with_protocol(b"HTTP/1.1")
            .with_request_body(b"apple\r\npear")
            .with_response_body(b"plum\nfig")
            .with_response_status(200)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let json = String::from_utf8(tx.serialize_audit_json(ctx).unwrap().unwrap()).unwrap();
    assert!(json.contains("\"body\":\"apple\\\\x0d\\\\x0apear\""));
    assert!(json.contains("\"body\":\"plum\\nfig\""));

    let empty_rules = Engine
        .load(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts ACEZ\n",
        )
        .unwrap();
    let mut empty = empty_rules.transaction(
        Request::new("GET")
            .with_headers(&headers)
            .with_protocol(b"HTTP/1.1")
            .with_request_body(b"")
            .with_response_status(200)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    empty.process_request_headers().unwrap();
    empty.process_logging().unwrap();
    let json = String::from_utf8(empty.serialize_audit_json(ctx).unwrap().unwrap()).unwrap();
    assert!(json.contains("\"body\":\"\""));
    assert!(json.contains("\"response\":{\"body\":\"\",\"http_code\":200"));
}

#[test]
fn json_audit_omits_response_bytes_when_response_mime_is_unselected() {
    use modsec::{AuditTextContext, Engine, Header, Request};

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\n",
            "SecAuditLogParts ACEZ\nSecResponseBodyAccess On\n",
            "SecResponseBodyMimeType text/plain\n",
            "SecRule REQUEST_BODY \"@contains nectarine\" \"id:885301,phase:2,pass,auditlog\"\n",
        ))
        .unwrap();
    let request_headers = [
        Header {
            name: b"Host",
            value: b"basket.invalid",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
    ];
    let response_headers = [Header {
        name: b"Content-Type",
        value: b"application/fruit",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket/nectarine")
            .with_headers(&request_headers)
            .with_protocol(b"HTTP/1.1")
            .with_request_body(b"nectarine")
            .with_response_headers(&response_headers)
            .with_response_status(203)
            .with_response_body(b"persimmon\nloquat")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_logging().unwrap();

    let json = tx
        .serialize_audit_json(AuditTextContext {
            transaction_id: "fruit",
            boundary: "edge",
            timestamp: "20261217-120000",
        })
        .unwrap()
        .unwrap();
    assert!(
        String::from_utf8(json)
            .unwrap()
            .contains("\"response\":{\"body\":\"\",\"http_code\":203}")
    );
}

#[test]
fn json_audit_uses_processed_partial_body_prefixes() {
    use modsec::{AuditTextContext, Engine, Header, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts ACEZ\n",
            "SecRequestBodyLimit 5\nSecRequestBodyLimitAction ProcessPartial\n",
            "SecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n",
            "SecResponseBodyLimit 5\nSecResponseBodyLimitAction ProcessPartial\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"Host",
            value: b"basket.invalid",
        },
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
    ];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_protocol(b"HTTP/1.1")
            .with_request_body(b"apple pear")
            .with_response_headers(&headers)
            .with_response_body(b"mango plum")
            .with_response_status(200)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_body().unwrap();
    tx.process_logging().unwrap();
    let json = String::from_utf8(
        tx.serialize_audit_json(AuditTextContext {
            transaction_id: "fruit",
            boundary: "edge",
            timestamp: "20261217-120000",
        })
        .unwrap()
        .unwrap(),
    )
    .unwrap();
    assert!(json.contains("\"body\":\"apple\""));
    assert!(json.contains("\"body\":\"mango\""));
    assert!(!json.contains("apple pear"));
    assert!(!json.contains("mango plum"));
}

#[test]
fn json_serializer_requires_json_format_selection() {
    use modsec::{AuditLogFormat, AuditTextContext, Engine, Request};

    for (configuration, format) in [
        (
            "SecAuditEngine On\nSecAuditLogParts AZ\n",
            AuditLogFormat::Native,
        ),
        (
            "SecAuditEngine On\nSecAuditLogFormat Native\nSecAuditLogParts AZ\n",
            AuditLogFormat::Native,
        ),
    ] {
        let rules = Engine.load(configuration).unwrap();
        assert_eq!(rules.audit_log_format(), format);
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            tx.serialize_audit_json(AuditTextContext {
                transaction_id: "fruit",
                boundary: "unused",
                timestamp: "20261217-120000",
            }),
            Err(modsec::AuditTextError::UnsupportedFormatSelection(format))
        );
    }
}

#[test]
fn json_audit_requires_measured_mandatory_a_facts() {
    use modsec::{AuditTextContext, Engine, Request};
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AZ\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.serialize_audit_json(AuditTextContext {
            transaction_id: "fruit",
            boundary: "edge-a",
            timestamp: "synthetic-time",
        }),
        Err(modsec::AuditTextError::MissingSectionFacts(
            modsec::AuditLogPart::A
        ))
    );
}
