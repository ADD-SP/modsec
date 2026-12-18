use modsec::{Engine, Header, Outcome, Request};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1]).unwrap();
    let inputs = std::fs::read_to_string(&args[2]).unwrap();
    let rules = Engine.load(&source).unwrap();
    for uri in inputs.lines() {
        let headers = [Header {
            name: b"Host",
            value: b"garden.invalid",
        }];
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        print!("{uri}");
        for message in tx.messages() {
            print!("\t{}", message.logdata.as_deref().unwrap_or(""));
        }
        println!();
    }
}
