//! Offline garden-label compatibility client; accepts only local rule files.
use modsec::{Engine, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path)?;
        let rules = Engine.load(&source)?;
        println!("file {path} load accepted");
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
            println!("headers {:?} {:?}", method, tx.process_request_headers()?);
            for message in tx.messages() {
                println!(
                    "message {} {:?} {:?}",
                    message.rule_id, message.message, message.logdata
                );
            }
            let view = tx.readback(b"TX")?.unwrap_or_default();
            println!("host TX {view:?}");
        }
    }
    Ok(())
}
