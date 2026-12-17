use modsec::{Engine, Request};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let source = std::fs::read_to_string(path).unwrap();
    let rules = match Engine.load(&source) {
        Ok(rules) => rules,
        Err(error) => { println!("rejected {error}"); return; }
    };
    println!("accepted");
    for method in ["POST", "GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit?plum=peach&plum=plum"));
        println!("transaction {method}");
        assert_eq!(tx.process_request_headers().unwrap(), modsec::Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), modsec::Outcome::Continue);
        for message in tx.retained_messages() {
            println!("{} {:?} {:?}", message.rule_id, message.message.as_deref().unwrap_or(""), message.logdata.as_deref().unwrap_or(""));
        }
        for key in ["melon", "fern", "trail", "echo"] {
            println!("host {key} {:?}", tx.tx_get(key).unwrap().map(|v| String::from_utf8(v.to_vec()).unwrap()));
        }
    }
}
