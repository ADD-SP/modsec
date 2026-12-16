use modsec::{Engine, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = fs::read_to_string(env::args().nth(1).ok_or("config path")?)?;
    let rules = Engine.load(&source)?;
    println!("load=ok");
    for method in ["GET", "POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
        let outcome = tx.process_request_headers();
        println!("transaction={method} headers={outcome:?}");
        for m in tx.messages() {
            println!(
                "{}|{}|{}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
    }
    Ok(())
}
