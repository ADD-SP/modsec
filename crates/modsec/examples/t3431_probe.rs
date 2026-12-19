use modsec::{Engine, Outcome, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path)?;
        let rules = Engine.load(&source)?;
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/probe")
                .with_remote_addr(b"198.51.100.71")
                .with_remote_port(b"32123")
                .with_server_addr(b"203.0.113.9")
                .with_server_port(b"8080"),
        );
        let outcome = tx.process_request_headers()?;
        let status = match outcome {
            Outcome::Deny { status, .. } => status,
            _ => 0,
        };
        println!("file={path} outcome={outcome:?} status={status}");
    }
    Ok(())
}
