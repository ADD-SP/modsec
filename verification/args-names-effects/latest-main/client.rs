use modsec::{Engine, Outcome, Request};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let source = std::fs::read_to_string(path).unwrap();
    let rules = Engine.load(&source).unwrap();
    for (run, method) in [b"POST".as_slice(), b"GET", b"POST"].into_iter().enumerate() {
        let uri = b"/fruit";
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        for phase in 1..=2 {
            let result = if phase == 1 { tx.process_request_headers() } else { tx.process_request_body() }.unwrap();
            println!("run={run} phase={phase} continue={}", u8::from(result == Outcome::Continue));
            for m in tx.messages() {
                println!("{}\t{}\t{}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
            }
        }
    }
}
