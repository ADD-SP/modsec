// Public Rust API counterpart; never opens a destination.
use modsec::{AuditTextContext, Engine, Header, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parts = std::env::args().nth(1).ok_or("expected parts")?;
    let rules = Engine.load(&format!("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts {parts}\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n"))?;
    let octets = std::env::args().nth(2).is_some();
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
            value: if octets {
                b"caf\xc3\xa9\t"
            } else {
                b"ripe\"\\"
            },
        },
    ];
    let response = [
        Header {
            name: b"Content-Type",
            value: b"text/plain",
        },
        Header {
            name: b"X-Fruit",
            value: if octets { b"caf\xc3\xa9\t" } else { b"fig" },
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
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/garden")
            .with_unique_id(b"garden")
            .with_headers(&headers)
            .with_protocol(b"1.1")
            .with_request_body(b"apple")
            .with_response_body(b"plum")
            .with_response_headers(&response)
            .with_response_status(200)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80"),
    );
    tx.process_request_headers()?;
    tx.process_request_body()?;
    tx.process_response_headers()?;
    tx.process_response_body()?;
    tx.process_logging()?;
    let bytes = tx
        .serialize_audit_json(AuditTextContext {
            transaction_id: "garden",
            boundary: "deployment",
            timestamp: "local",
        })?
        .ok_or("missing record")?;
    print!("{}", std::str::from_utf8(&bytes)?);
    Ok(())
}
