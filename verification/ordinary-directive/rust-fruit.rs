use modsec::{Engine, Header, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let rules = Engine.load(&std::fs::read_to_string(&path)?)?;
        println!("fixture={path} load=accepted");
        for value in ["MANGO", "plum", "mango"] {
            let headers = [Header { name: b"X-Fruit", value: value.as_bytes() }];
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit").with_headers(&headers));
            println!("fruit={value} outcome={:?}", tx.process_request_headers()?);
            for message in tx.messages() {
                println!("log={} {:?}", message.rule_id, message.message);
            }
        }
    }
    Ok(())
}
