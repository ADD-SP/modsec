// Offline public-API adapter; the same local rule files are passed to native.cpp.
use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(std::env::args().nth(1).ok_or("missing rules")?)?;
    let rules = match Engine.load(&text) {
        Ok(rules) => { println!("accepted=1"); rules }
        Err(error) => { println!("accepted=0\nerror={error}"); return Ok(()); }
    };
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
        let outcome = tx.process_request_headers();
        println!("method={method} outcome={outcome:?} messages={:?}", tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>());
    }
    Ok(())
}
