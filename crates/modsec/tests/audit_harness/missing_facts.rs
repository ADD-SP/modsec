//! Configured JSON uses measured native initial facts; explicit-context APIs stay strict.
use modsec::concurrent_audit::ConfiguredAuditError;
use modsec::{AuditTextContext, AuditTextError, Engine, Header, Request, TransactionError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "modsec-missing-facts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn records(root: &Path, kind: &str) -> Vec<String> {
    let index = std::fs::read_to_string(root.join("audit.log")).unwrap();
    if kind == "Serial" {
        return index.lines().map(str::to_owned).collect();
    }
    index
        .lines()
        .map(|row| {
            let fields: Vec<_> = row.split_whitespace().collect();
            let bytes = std::fs::read(fields[fields.len() - 4]).unwrap();
            let offset: usize = fields[fields.len() - 3].parse().unwrap();
            let len: usize = fields[fields.len() - 2]
                .trim_end_matches(".000000")
                .parse()
                .unwrap();
            let bytes = &bytes[offset..offset + len];
            use md5::Digest;
            assert_eq!(
                format!(
                    "md5:{}",
                    md5::Md5::digest(bytes)
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                ),
                fields[fields.len() - 1]
            );
            String::from_utf8(bytes.to_vec())
                .unwrap()
                .trim_end()
                .to_owned()
        })
        .collect()
}
fn context() -> AuditTextContext<'static> {
    AuditTextContext {
        transaction_id: "host",
        boundary: "deployment",
        timestamp: "local",
    }
}

#[test]
fn configured_json_missing_facts_preserve_selection_records_and_strict_api() {
    let headers = [Header {
        name: b"Host",
        value: b"willow.invalid",
    }];
    for kind in ["Serial", "Concurrent"] {
        for parts in [
            "",
            "SecAuditLogParts ABCFHZ\n",
            "SecAuditLogParts ABIJDEFHZ\n",
            "SecAuditLogParts AZ\n",
        ] {
            for initial in ["Off", "On", "RelevantOnly"] {
                // Partial connection facts have no exact native API counterpart:
                // each absent member uses its initial value without replacing present data.
                for missing in [
                    "none",
                    "connection",
                    "client-ip",
                    "client-port",
                    "host-ip",
                    "host-port",
                    "response",
                    "both",
                ] {
                    let scratch = Scratch::new();
                    let rules = Engine.load(&format!(concat!(
                        "SecRuleEngine On\nSecAuditEngine {}\nSecAuditLogType {}\nSecAuditLogFormat JSON\n",
                        "SecAuditLog audit.log\nSecAuditLogStorageDir records\nSecAuditLogRelevantStatus ^429$\n{}",
                        "SecRule REQUEST_URI \"@streq /allow-log\" \"id:79531,phase:1,pass,nolog,ctl:auditEngine=on\"\n",
                        "SecRule REQUEST_URI \"@streq /stop-log\" \"id:79532,phase:1,pass,nolog,ctl:auditEngine=off\"\n",
                        "SecRule REQUEST_URI \"@streq /status-log\" \"id:79533,phase:1,pass,nolog,ctl:auditEngine=relevantonly\"\n"
                    ), initial, kind, parts)).unwrap().with_configured_audit(&scratch.0).unwrap();
                    let mut expected_ids = Vec::new();
                    for (n, (uri, status)) in [
                        ("/allow-log", 200),
                        ("/plain", 200),
                        ("/stop-log", 429),
                        ("/status-log", 429),
                        ("/plain", 429),
                        ("/status-log", 200),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let id = format!("willow-{n}");
                        let connection_missing = ["connection", "both"].contains(&missing);
                        let mut request = Request::with_uri(b"POST", uri.as_bytes())
                            .with_unique_id(id.as_bytes())
                            .with_headers(&headers)
                            .with_protocol(b"HTTP/1.1")
                            .with_response_status(*status);
                        if !connection_missing && missing != "client-ip" {
                            request = request.with_remote_addr(b"192.0.2.51");
                        }
                        if !connection_missing && missing != "client-port" {
                            request = request.with_remote_port(b"8513");
                        }
                        if !connection_missing && missing != "host-ip" {
                            request = request.with_server_addr(b"192.0.2.52");
                        }
                        if !connection_missing && missing != "host-port" {
                            request = request.with_server_port(b"8081");
                        }
                        if !["response", "both"].contains(&missing) {
                            request = request.with_response_headers(&[]);
                        }
                        let mut tx = rules.transaction(request);
                        tx.process_request_headers().unwrap();
                        tx.process_request_body().unwrap();
                        tx.process_response_headers().unwrap();
                        tx.process_response_body().unwrap();
                        tx.process_logging().unwrap();
                        // Delivery is exactly once, including repeated logging.
                        tx.process_logging().unwrap();
                        let selected = n == 0
                            || n == 3
                            || (n == 1 && initial == "On")
                            || (n == 4 && initial != "Off");
                        if selected {
                            expected_ids.push(id.clone());
                            if connection_missing
                                || ["client-ip", "client-port", "host-ip", "host-port"]
                                    .contains(&missing)
                            {
                                assert_eq!(
                                    tx.serialize_audit_json(context()),
                                    Err(AuditTextError::IncompleteConnectionFacts)
                                );
                            } else if missing == "response" && parts != "SecAuditLogParts AZ\n" {
                                assert_eq!(
                                    tx.serialize_audit_json(context()),
                                    Err(AuditTextError::MissingSectionFacts(
                                        modsec::AuditLogPart::F
                                    ))
                                );
                            }
                        } else {
                            assert_eq!(tx.serialize_audit_json(context()).unwrap(), None);
                        }
                    }
                    let actual = records(&scratch.0, kind);
                    assert_eq!(
                        actual.len(),
                        expected_ids.len(),
                        "{kind} {parts} {initial} {missing}"
                    );
                    for (json, id) in actual.iter().zip(expected_ids) {
                        assert!(json.contains(&format!("\"unique_id\":\"{id}\"")), "{json}");
                        assert!(
                            json.contains(
                                if ["connection", "both", "client-ip"].contains(&missing) {
                                    "\"client_ip\":\"\""
                                } else {
                                    "\"client_ip\":\"192.0.2.51\""
                                }
                            ),
                            "{json}"
                        );
                        assert!(
                            json.contains(
                                if ["connection", "both", "client-port"].contains(&missing) {
                                    "\"client_port\":0,"
                                } else {
                                    "\"client_port\":8513,"
                                }
                            ),
                            "{json}"
                        );
                        assert!(
                            json.contains(
                                if ["connection", "both", "host-ip"].contains(&missing) {
                                    "\"host_ip\":\"\""
                                } else {
                                    "\"host_ip\":\"192.0.2.52\""
                                }
                            ),
                            "{json}"
                        );
                        assert!(
                            json.contains(
                                if ["connection", "both", "host-port"].contains(&missing) {
                                    "\"host_port\":0,"
                                } else {
                                    "\"host_port\":8081,"
                                }
                            ),
                            "{json}"
                        );
                        if parts == "SecAuditLogParts AZ\n" {
                            assert!(!json.contains("\"headers\""));
                        } else {
                            assert!(
                                json.contains(if parts == "SecAuditLogParts ABIJDEFHZ\n" {
                                    "\"response\":{\"body\":\"\",\"http_code\":"
                                } else {
                                    "\"response\":{\"http_code\":"
                                }),
                                "{json}"
                            );
                            assert!(json.contains("\"headers\":{}"));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn configured_json_present_invalid_facts_remain_typed_sticky_errors() {
    let headers = [Header {
        name: b"Host",
        value: b"willow.invalid",
    }];
    for kind in ["Serial", "Concurrent"] {
        for (addr, port) in [
            (b"\xff".as_slice(), b"0".as_slice()),
            (b"192.0.2.1", b""),
            (b"192.0.2.1", b"65536"),
            (b"192.0.2.1", b"not-a-port"),
        ] {
            let scratch = Scratch::new();
            let rules = Engine.load(&format!("SecAuditEngine On\nSecAuditLogType {kind}\nSecAuditLogFormat JSON\nSecAuditLog audit.log\nSecAuditLogStorageDir records\n")).unwrap().with_configured_audit(&scratch.0).unwrap();
            let mut tx = rules.transaction(
                Request::with_uri(b"GET", b"/willow")
                    .with_headers(&headers)
                    .with_protocol(b"HTTP/1.1")
                    .with_response_status(200)
                    .with_remote_addr(addr)
                    .with_remote_port(port),
            );
            tx.process_request_headers().unwrap();
            assert!(matches!(
                tx.process_logging(),
                Err(TransactionError::ConfiguredAudit(
                    ConfiguredAuditError::Serialization(AuditTextError::InvalidContext)
                ))
            ));
            assert!(matches!(
                tx.process_logging(),
                Err(TransactionError::ConfiguredAudit(
                    ConfiguredAuditError::PreviousFailure
                ))
            ));
            assert!(records(&scratch.0, kind).is_empty());
        }
    }
}

#[test]
fn configured_json_uses_native_initial_response_facts_when_host_omits_them() {
    let scratch = Scratch::new();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\n",
        "SecAuditLogFormat JSON\nSecAuditLog audit.log\n",
        "SecAuditLogParts ABIJDEFHZ\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:79534,phase:1,deny,status:403,msg:'synthetic deny'\"\n",
    )).unwrap().with_configured_audit(&scratch.0).unwrap();
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/missing-response")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"12345")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_logging().unwrap();
    let emitted = records(&scratch.0, "Serial");
    assert_eq!(emitted.len(), 1);
    assert!(
        emitted[0].contains("\"hostname\":\"127.0.0.1\""),
        "{}",
        emitted[0]
    );
    assert!(
        emitted[0].contains("\"response\":{\"body\":\"\",\"http_code\":200,\"headers\":{}}"),
        "{}",
        emitted[0]
    );
    assert!(
        emitted[0].contains("\"message\":\"synthetic deny\""),
        "{}",
        emitted[0]
    );
}
