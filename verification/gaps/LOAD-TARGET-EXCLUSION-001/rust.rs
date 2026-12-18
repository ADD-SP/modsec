use modsec::{Engine, Request};
fn main() {
    for path in std::env::args().skip(1) {
        println!("CASE {path}");
        let text = std::fs::read_to_string(&path).unwrap();
        match Engine.load(&text) {
            Err(error) => println!("load=error kind={:?} error={error}", error.kind()),
            Ok(rules) => {
                println!("load=ok");
                for fresh in 0..2 {
                    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?apple=red&pear=green"));
                    println!("fresh={fresh} headers={:?}", tx.process_request_headers());
                    println!("messages={:?}", tx.messages().iter().map(|message| message.rule_id).collect::<Vec<_>>());
                }
            }
        }
    }
}
