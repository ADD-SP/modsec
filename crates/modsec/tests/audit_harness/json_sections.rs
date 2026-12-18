use modsec::{AuditLogPart, AuditTextContext, AuditTextError, Engine, Header, Request};

fn context() -> AuditTextContext<'static> {
    AuditTextContext {
        transaction_id: "garden",
        boundary: "deployment",
        timestamp: "local",
    }
}

#[test]
fn json_audit_interruption_tracks_enforced_disruption_not_detection_only() {
    for (engine, rule, expected) in [("On", "deny", "true"), ("DetectionOnly", "deny", "false")] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine {engine}\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AZ\nSecRule REQUEST_METHOD \"@streq GET\" \"id:322914,phase:1,{rule},status:403\"\n"
            ))
            .unwrap();
        let headers = [Header {
            name: b"Host",
            value: b"basket.invalid",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/garden")
                .with_headers(&headers)
                .with_protocol(b"1.1")
                .with_response_status(if engine == "On" { 403 } else { 200 })
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80"),
        );
        let outcome = tx.process_request_headers().unwrap();
        if engine == "On" {
            assert!(matches!(outcome, modsec::Outcome::Deny { .. }));
        } else {
            assert_eq!(outcome, modsec::Outcome::Continue);
        }
        tx.process_logging().unwrap();
        let json = String::from_utf8(tx.serialize_audit_json(context()).unwrap().unwrap()).unwrap();
        assert!(
            json.contains(&format!("\"is_interrupted\":{expected}")),
            "{json}"
        );
    }
}

fn request<'a>(headers: &'a [Header<'a>], response: &'a [Header<'a>]) -> Request<'a> {
    Request::with_uri(b"GET", b"/garden")
        .with_headers(headers)
        .with_protocol(b"1.1")
        .with_response_headers(response)
        .with_response_status(200)
        .with_remote_addr(b"192.0.2.1")
        .with_remote_port(b"1234")
        .with_server_addr(b"192.0.2.2")
        .with_server_port(b"80")
}

#[test]
fn selected_headers_preserve_names_duplicates_order_and_association() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts ZFBAGDIJK\n")
        .unwrap();
    let headers = [
        Header {
            name: b"Host",
            value: b"basket.invalid",
        },
        Header {
            name: b"X-Fruit",
            value: b"apple",
        },
        Header {
            name: b"X-Fruit",
            value: b"pear",
        },
        Header {
            name: b"x-fruit",
            value: b"plum",
        },
        Header {
            name: b"X-Note",
            value: b"ripe\"\\",
        },
    ];
    let response = [
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Fruit",
            value: b"fig",
        },
        Header {
            name: b"X-Fruit",
            value: b"date",
        },
        Header {
            name: b"x-fruit",
            value: b"melon",
        },
    ];
    let mut tx = rules.transaction(request(&headers, &response));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let json = String::from_utf8(tx.serialize_audit_json(context()).unwrap().unwrap()).unwrap();
    assert!(json.contains(r#""uri":"/garden","headers":{"Host":"basket.invalid","X-Fruit":"apple","X-Fruit":"pear","x-fruit":"plum","X-Note":"ripe\"\\"}}"#), "{json}");
    assert!(json.ends_with("\"response\":{\"http_code\":200,\"headers\":{\"Content-Type\":\"text/plain\",\"X-Fruit\":\"fig\",\"X-Fruit\":\"date\",\"x-fruit\":\"melon\"}}}}\n"), "{json}");
}

#[test]
fn no_op_parts_are_identical_to_az_and_unselected_headers_are_absent() {
    let headers = [Header {
        name: b"Host",
        value: b"basket.invalid",
    }];
    let mut outputs = Vec::new();
    for parts in ["AZ", "AZDGIJK", "KJIGDZA"] {
        let rules = Engine
            .load(&format!(
                "SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts {parts}\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(request(&headers, &[]));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        outputs.push(tx.serialize_audit_json(context()).unwrap().unwrap());
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(outputs[0], outputs[2]);
    assert!(!String::from_utf8_lossy(&outputs[0]).contains("headers"));
}

#[test]
fn request_octets_are_printable_hex_and_response_invalid_utf8_is_typed() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts ABFZ\n")
        .unwrap();
    let headers = [
        Header {
            name: b"Host",
            value: b"basket.invalid",
        },
        Header {
            name: b"X-Note",
            value: b"\t\x7f\xc3\xa9",
        },
    ];
    let mut tx = rules.transaction(request(&headers, &[]));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let json = String::from_utf8(tx.serialize_audit_json(context()).unwrap().unwrap()).unwrap();
    assert!(
        json.contains(r#""X-Note":"\\x09\\x7f\\xc3\\xa9""#),
        "{json}"
    );
    assert!(json.contains(r#""headers":{}"#));
    let response = [Header {
        name: b"X-Note",
        value: b"\xff",
    }];
    let mut bad = rules.transaction(request(&headers, &response));
    bad.process_request_headers().unwrap();
    bad.process_logging().unwrap();
    assert_eq!(
        bad.serialize_audit_json(context()).unwrap_err(),
        AuditTextError::InvalidContext
    );
    let mut absent = rules.transaction(
        Request::with_uri(b"GET", b"/garden")
            .with_headers(&headers)
            .with_protocol(b"1.1")
            .with_response_status(200)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    absent.process_request_headers().unwrap();
    absent.process_logging().unwrap();
    assert_eq!(
        absent.serialize_audit_json(context()).unwrap_err(),
        AuditTextError::MissingSectionFacts(AuditLogPart::F)
    );
}
