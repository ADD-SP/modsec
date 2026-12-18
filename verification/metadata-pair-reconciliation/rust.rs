use modsec::{Engine, Request};

fn main() {
    let path = std::env::args().nth(1).expect("configuration path");
    let source = std::fs::read_to_string(path).expect("read configuration");
    let rules = match Engine.load(&source) {
        Ok(rules) => rules,
        Err(error) => {
            println!("load=reject error={error}");
            return;
        }
    };
    println!("load=accept");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/x"));
    println!("headers={:?}", tx.process_request_headers());
    for message in tx.messages() {
        println!("message={message:?}");
    }
}
