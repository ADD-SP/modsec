//! Public-API integration of selected serial records into a host-owned file.
use modsec::{
    AuditDestination, AuditLogType, AuditSerialContext, AuditSink, AuditTimeProvenance, Engine,
    Request,
};
use std::{
    fs::{File, OpenOptions},
    io::Write,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct FileSink(File);
impl AuditSink for FileSink {
    type Error = std::io::Error;
    fn write_record(
        &mut self,
        destination: &AuditDestination,
        record: &[u8],
    ) -> Result<(), Self::Error> {
        assert_eq!(destination.log_type, AuditLogType::Serial);
        self.0.write_all(record)
    }
}
#[test]
fn two_serial_records_keep_request_and_rule_messages_associated_in_file() {
    let path = std::env::temp_dir().join(format!(
        "modsec-audit-{}-{}.log",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let source = format!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\nSecAuditLogParts ABHZ\nSecAuditLog {}\nSecRule REQUEST_METHOD \"@streq GET\" \"id:987654,phase:1,pass,log,msg:'benign observation'\"\n",
        path.display()
    );
    let rules = Engine.load(&source).unwrap();
    let mut sink = FileSink(
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap(),
    );
    for (id, uri) in [("tx-one", "/one"), ("tx-two", "/two")] {
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", uri.as_bytes())
                .with_unique_id(id.as_bytes())
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80")
                .with_protocol(b"HTTP/1.1"),
        );
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let record = tx
            .serialize_audit_serial(AuditSerialContext {
                boundary: "serial-boundary",
                timestamp: "18/Dec/2026:12:00:00",
                utc_offset_minutes: 0,
                time_provenance: AuditTimeProvenance::Synthetic,
            })
            .unwrap()
            .unwrap();
        assert!(
            tx.dispatch_audit_record(&record, &mut sink)
                .unwrap()
                .is_ok()
        );
    }
    drop(sink);
    let text = String::from_utf8(std::fs::read(&path).unwrap()).unwrap();
    let records: Vec<_> = text.split("---serial-boundary---Z--\n\n").collect();
    assert_eq!(records.len(), 3);
    for (record, id, uri) in [
        (&records[0], "tx-one", "/one"),
        (&records[1], "tx-two", "/two"),
    ] {
        assert!(record.contains(&format!("{id} ")), "{record}");
        assert!(record.contains(&format!("GET {uri} HTTP/1.1")), "{record}");
        assert!(record.contains("benign observation"), "{record}");
        assert!(record.contains("987654"), "{record}");
    }
    let _ = std::fs::remove_file(path);
}

#[test]
fn configured_serial_writer_appends_across_reopen_and_closes_with_ruleset() {
    let root = std::env::temp_dir().join(format!(
        "modsec-configured-serial-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&root).unwrap();
    let config = "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\nSecAuditLog audit.log\nSecAuditLogParts ABHZ\n";
    for id in ["first", "second"] {
        let rules = Engine
            .load(config)
            .unwrap()
            .with_configured_audit(&root)
            .unwrap();
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/serial-lifecycle")
                .with_unique_id(id.as_bytes())
                .with_remote_addr(b"192.0.2.1")
                .with_remote_port(b"1234")
                .with_server_addr(b"192.0.2.2")
                .with_server_port(b"80")
                .with_protocol(b"HTTP/1.1"),
        );
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        drop(tx);
        drop(rules); // closes the owned file before the next authorization opens it.
    }
    let text = std::fs::read_to_string(root.join("audit.log")).unwrap();
    assert_eq!(text.matches("---Z--\n\n").count(), 2);
    for id in ["first", "second"] {
        assert!(
            text.contains(id),
            "missing {id} from appended records: {text}"
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
