use modsec::{Engine, Request};
fn hex(value: &[u8]) -> String {
    value.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path)?;
        let rules = match Engine.load(&source) {
            Ok(rules) => { println!("accepted"); rules }
            Err(error) => { println!("rejected {:?}", error.kind()); continue; }
        };
        for method in ["GET", "POST", "GET"] {
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
            println!("method={method} phase1={:?} phase2={:?}", tx.process_request_headers()?, tx.process_request_body()?);
            println!("resource-hex={}", hex(tx.resource_collection_key().unwrap_or("").as_bytes()));
            for (index, message) in tx.messages().iter().enumerate() {
                println!("id={} msg-hex={} data-hex={}", message.rule_id,
                    hex(tx.message_text_bytes(index).unwrap_or_default()),
                    hex(tx.message_logdata_bytes(index).unwrap_or_default()));
            }
        }
    }
    Ok(())
}
