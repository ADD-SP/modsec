//! Finite ordinary garden-label observations through the public Rust API.
use modsec::{Engine, Header, Outcome, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let rules = Engine.load(&std::fs::read_to_string(&args[1])?)?;
    let uris = std::fs::read_to_string(&args[2])?;
    for uri in uris.lines() {
        let headers = [Header {
            name: b"Host",
            value: b"garden.test",
        }];
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers()?, Outcome::Continue);
        println!("TX {uri}");
        for message in tx.messages() {
            println!(
                "{} {}",
                message.rule_id,
                message.logdata.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}
