use modsec::{Engine, Request};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1]).unwrap();
    match Engine.load(&source) {
        Err(e) => println!("LOAD false {e}"),
        Ok(rules) => {
            println!("LOAD true");
            let mut tx = rules.transaction(Request::with_uri(b"GET", args[2].as_bytes()));
            println!("PHASE {:?}", tx.process_request_headers());
            for m in tx.messages() {
                println!(
                    "MSG {}|{}",
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                );
            }
            for key in ["leaf", "hit", "name", "value", "names", "values"] {
                println!("TX {key} {:?}", tx.tx_get(key).unwrap());
            }
        }
    }
}
