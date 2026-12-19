use modsec::{AuditSerialContext, AuditTextContext, AuditTimeProvenance, Engine, Request};
fn request(id: &[u8]) -> Request<'_> {
    Request::with_uri(b"PUT", b"/orchard%2ftwo?q=pear")
        .with_protocol(b"HTTP/1.1")
        .with_unique_id(id)
        .with_remote_addr(b"192.0.2.1")
        .with_remote_port(b"1234")
        .with_server_addr(b"192.0.2.2")
        .with_server_port(b"80")
        .with_response_status(202)
        .with_headers(&[modsec::Header {
            name: b"Host",
            value: b"orchard.invalid",
        }])
}
fn text_context() -> AuditTextContext<'static> {
    AuditTextContext {
        transaction_id: "h-pear",
        boundary: "fruit",
        timestamp: "20261218-120000",
    }
}
fn serial_context() -> AuditSerialContext<'static> {
    AuditSerialContext {
        boundary: "fruit",
        timestamp: "18/Dec/2026:12:00:00",
        utc_offset_minutes: 0,
        time_provenance: AuditTimeProvenance::Synthetic,
    }
}
#[test]
fn empty_h_is_not_an_unsupported_section_and_serial_has_exact_framing() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts AHZ\n")
        .unwrap();
    let mut tx = rules.transaction(request(b"h-pear"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.serialize_audit_serial(serial_context()).unwrap().unwrap(), b"---fruit---A--\n[18/Dec/2026:12:00:00 +0000] h-pear 192.0.2.1 1234 192.0.2.2 80\n\n---fruit---H--\n\n---fruit---Z--\n\n");
    assert!(
        tx.serialize_audit_text(text_context())
            .unwrap()
            .unwrap()
            .windows(13)
            .any(|s| s == b"--fruit-H--\n\n")
    );
}
#[test]
fn native_h_retains_message_metadata_uri_identity_and_actual_save_order() {
    let source = concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts AHZ\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:279501,phase:1,pass,nolog,auditlog,msg:'audit-only',tag:'first'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:279502,phase:1,pass,log,msg:'fruit',logdata:'pear-%{UNIQUE_ID}',rev:2,ver:'v3',severity:4,maturity:'7',accuracy:'8',tag:'ripe',tag:'ripe'\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:279503,phase:1,pass,log,noauditlog,msg:'not retained'\"\n"
    );
    let rules = Engine.load_with_source(source, "synthetic").unwrap();
    let mut tx = rules.transaction(request(b"h-pear"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let serial = String::from_utf8(
        tx.serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let expected = "ModSecurity: Warning. Matched \"Operator `StrEq' with parameter `PUT' against variable `REQUEST_METHOD' (Value: `PUT' ) [file \"synthetic\"] [line \"5\"] [id \"279502\"] [rev \"2\"] [msg \"fruit\"] [data \"pear-h-pear\"] [severity \"4\"] [ver \"v3\"] [maturity \"7\"] [accuracy \"8\"] [tag \"ripe\"] [tag \"ripe\"] [hostname \"192.0.2.2\"] [uri \"/orchard/two\"] [unique_id \"h-pear\"] [ref \"v0,3\"]\n";
    assert!(serial.contains(expected), "{serial}");
    assert!(serial.contains("[line \"4\"] [id \"279501\"]"));
    assert!(serial.find("audit-only").unwrap() < serial.find("[id \"279502\"]").unwrap());
    assert!(!serial.contains("279503"));
    for bytes in [
        tx.serialize_audit_text(text_context()).unwrap().unwrap(),
        tx.serialize_audit_text_native(text_context())
            .unwrap()
            .unwrap(),
    ] {
        assert!(String::from_utf8(bytes).unwrap().contains(expected));
    }
}

#[test]
fn h_source_provenance_tracks_host_load_path_and_physical_rule_line() {
    // The paired artifact loads a native `fresh.conf`, while its Rust client
    // uses Engine::load (which intentionally has no source path).  Recreate
    // the same line layout through the equivalent in-memory API.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAuditEngine On\n",
        "SecAuditLogType Serial\n",
        "SecAuditLogParts AHZ\n",
        "SecAction \"id:98230,phase:1,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:98231,phase:1,deny,status:419,msg:'fresh pear'\"\n",
    );
    let rules = Engine.load_with_source(source, "fresh.conf").unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"PATCH", b"/fresh-patch-1")
            .with_protocol(b"HTTP/1.1")
            .with_unique_id(b"fresh-patch-1")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny { status: 419, .. }
    ));
    tx.attach_response_status(419).unwrap();
    tx.attach_response_headers(&[modsec::Header {
        name: b"Content-Length",
        value: b"0",
    }])
    .unwrap();
    tx.process_response_headers().unwrap();
    tx.process_logging().unwrap();
    let serial = String::from_utf8(
        tx.serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert!(serial.contains("[file \"fresh.conf\"] [line \"6\"] [id \"98231\"]"));

    // This is the paired client's different host call: an in-memory source
    // without provenance. Do not fabricate a filename to imitate native.
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"PATCH", b"/fresh-patch-1")
            .with_unique_id(b"fresh-patch-1")
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.attach_response_status(419).unwrap();
    tx.attach_response_headers(&[modsec::Header {
        name: b"Content-Length",
        value: b"0",
    }])
    .unwrap();
    tx.process_response_headers().unwrap();
    tx.process_logging().unwrap();
    let serial = String::from_utf8(
        tx.serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert!(serial.contains("[file \"\"] [line \"0\"] [id \"98231\"]"));
}
#[test]
fn json_h_has_native_schema_producer_and_messages_with_escaped_fields() {
    let rules = Engine.load_with_source(concat!("SecRuleEngine DetectionOnly\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AHZ\nSecComponentSignature \"orchard/1\"\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:279504,phase:1,pass,log,msg:'pear \\\"ripe\\\"',logdata:'%{UNIQUE_ID}',tag:'fruit',severity:2\"\n"), "synthetic").unwrap();
    let mut tx = rules.transaction(request(b"h-pear"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let json =
        String::from_utf8(tx.serialize_audit_json(text_context()).unwrap().unwrap()).unwrap();
    assert!(
        json.contains("\"secrules_engine\":\"DetectionOnly\",\"components\":[\"orchard/1\\\"\"]"),
        "{json}"
    );
    assert!(
        json.contains(r#""messages":[{"message":"pear \\\"ripe\\\"","details":{"#),
        "{json}"
    );
    for fact in [
        "\"ruleId\":\"279504\"",
        "\"file\":\"synthetic\"",
        "\"lineNumber\":\"6\"",
        "\"data\":\"h-pear\"",
        "\"severity\":\"2\"",
        "\"tags\":[\"fruit\"]",
        "\"reference\":\"v0,3\"",
    ] {
        assert!(json.contains(fact), "{fact}: {json}");
    }
    let mut parser = json_event_parser::LowLevelJsonParser::new();
    let mut rest = json.as_bytes();
    loop {
        let parsed = parser.parse_next(rest, true);
        rest = &rest[parsed.consumed_bytes..];
        match parsed.event {
            Some(event) => {
                event.unwrap();
            }
            None => break,
        }
    }
    assert!(rest.is_empty());
}
#[test]
fn unselected_h_stays_absent_and_other_sections_still_error() {
    {
        let (format, part) = ("Native", "G");
        let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat {format}\nSecAuditLogParts A{part}HZ\n")).unwrap();
        let mut tx = rules.transaction(request(b"h-pear"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let error = tx.serialize_audit_text(text_context()).unwrap_err();
        assert!(matches!(
            error,
            modsec::AuditTextError::UnsupportedSection(_)
        ));
    }
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AZ\n")
        .unwrap();
    let mut tx = rules.transaction(request(b"h-pear"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let json =
        String::from_utf8(tx.serialize_audit_json(text_context()).unwrap().unwrap()).unwrap();
    assert!(!json.contains("producer") && !json.contains("messages"));
}

#[test]
fn json_h_invalid_utf8_message_is_lossy_in_both_audit_formats() {
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts AHZ\nSecRule REQUEST_METHOD \"@streq PUT\" \"id:279507,phase:1,pass,log,msg:'%{REQUEST_HEADERS:X-Fruit}'\"\n").unwrap();
    let headers = [
        modsec::Header {
            name: b"Host",
            value: b"orchard.invalid",
        },
        modsec::Header {
            name: b"X-Fruit",
            value: b"\xff\n",
        },
    ];
    let mut tx = rules.transaction(request(b"h-pear").with_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let json =
        String::from_utf8(tx.serialize_audit_json(text_context()).unwrap().unwrap()).unwrap();
    // Message interpolation produces valid UTF-8 replacement text before either
    // audit serializer sees it. The original request bytes remain available in
    // the transaction, but are not the message's serialized bytes.
    assert!(json.contains("\u{fffd}\\u000a"), "{json}");
    let native = String::from_utf8(
        tx.serialize_audit_serial(serial_context())
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert!(
        native.contains("[msg \"\\xef\\xbf\\xbd\\x0a\"]"),
        "{native}"
    );
}
