//! Offline, in-memory selected Native audit sections.
use modsec::{AuditSerialContext, AuditTimeProvenance, Engine, Request};
use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stdout = std::io::stdout().lock();
    for parts in [
        "AHZ",
        "ADZ",
        "AGZ",
        "AIZ",
        "AJZ",
        "AKZ",
        "ABIJDEFHZ",
        "AKJIHGFEDCBZ",
    ] {
        let config = format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts {parts}\n");
        let rules = Engine.load_with_source(&config, "synthetic")?;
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
        let request = tx.process_request_headers()?;
        let response = tx.process_response_headers()?;
        let logging = tx.process_logging()?;
        writeln!(
            stdout,
            "CASE {parts}\n{config}PHASES request={request:?} response={response:?} logging={logging:?}"
        )?;
        if let Some(bytes) = tx.serialize_audit_serial(AuditSerialContext {
            boundary: "fruit",
            timestamp: "18/Dec/2026:12:00:00",
            utc_offset_minutes: 0,
            time_provenance: AuditTimeProvenance::Synthetic,
        })? {
            stdout.write_all(&bytes)?;
        }
        writeln!(stdout, "END")?;
    }
    Ok(())
}
