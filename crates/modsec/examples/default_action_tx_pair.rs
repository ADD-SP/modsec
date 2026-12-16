use modsec::{Engine, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("rules path required")?;
    let source = fs::read_to_string(path)?;
    let rules = Engine.load(&source)?;
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/synthetic"));
        let outcome = tx.process_request_headers()?;
        println!(
            "method={method} outcome={outcome:?} copy={:?}",
            tx.tx_get("TX.copy")?
        );
        for m in tx.messages() {
            println!(
                "message={}:{}",
                m.rule_id,
                m.message.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}
