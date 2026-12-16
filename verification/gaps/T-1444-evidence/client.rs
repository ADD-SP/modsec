use modsec::{Engine, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = fs::read_to_string(env::args().nth(1).ok_or("fixture path")?)?;
    for section in input.split("=== ").filter(|s| !s.is_empty()) {
        let (name, conf) = section.split_once('\n').ok_or("section")?;
        let rules = match Engine.load(conf) {
            Ok(rules) => { println!("CASE {name} LOAD accepted"); rules }
            Err(e) => { println!("CASE {name} LOAD rejected\nERROR {e}"); continue; }
        };
        for (seq, method) in ["GET", "POST", "GET"].iter().enumerate() {
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
            let h = tx.process_request_headers();
            let l = tx.process_logging();
            println!("TX {seq} {method} headers={h:?} logging={l:?} count={}", tx.messages().len());
            for m in tx.messages() {
                print!("MSG id={} message=[{}] data=[{}] tags=", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
                for t in &m.tags { print!("[{t}]"); }
                println!();
            }
        }
    }
    Ok(())
}
