//! Paired configured-writer probe; caller supplies an exclusively owned private tree.
use modsec::{Engine, Header, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err("expected config and private parent".into());
    }
    let config = std::fs::read_to_string(&args[1])?;
    let rules = Engine.load(&config)?.with_configured_audit(&args[2])?;
    println!("LOAD accepted");
    for diagnostic in rules.configured_audit_diagnostics() {
        println!("DIAGNOSTIC {diagnostic}");
    }
    let headers = [Header {
        name: b"Host",
        value: b"basket.invalid",
    }];
    let response = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for id in [b"apple".as_slice(), b"pear"] {
        let request = Request::with_uri(b"GET", b"/garden")
            .with_unique_id(id)
            .with_headers(&headers)
            .with_protocol(b"HTTP/1.1")
            .with_request_body(b"apple\r\npear")
            .with_response_body(b"plum\nfig")
            .with_response_headers(&response)
            .with_response_status(200)
            .with_remote_addr(b"192.0.2.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"192.0.2.2")
            .with_server_port(b"80");
        let mut tx = rules.transaction(request);
        println!(
            "TX {} headers={:?} request_body={:?} response_headers={:?} response_body={:?} logging={:?}",
            std::str::from_utf8(id)?,
            tx.process_request_headers()?,
            tx.process_request_body()?,
            tx.process_response_headers()?,
            tx.process_response_body()?,
            tx.process_logging()?
        );
        tx.process_logging()?; // Rust's intentionally idempotent default lifecycle.
    }
    Ok(())
}
