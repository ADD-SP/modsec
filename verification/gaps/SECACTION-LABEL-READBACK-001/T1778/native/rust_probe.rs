use modsec::{Engine, Request};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os().nth(1).ok_or("expected one configuration path")?;
    let source = fs::read_to_string(&path)?;
    let rules = Engine.load(&source)?;
    let mut tx = rules.transaction(Request::with_uri(b"PATCH", b"/basket"));
    println!("phase1={:?}", tx.process_request_headers()?);
    for message in tx.messages() {
        println!("{}|{}|{}", message.rule_id, message.message.as_deref().unwrap_or(""), message.logdata.as_deref().unwrap_or(""));
    }
    Ok(())
}
