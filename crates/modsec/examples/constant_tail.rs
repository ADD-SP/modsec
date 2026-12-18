//! Bounded public SecLang comparison client; see verification/constant-tail.
use modsec::{Engine, Outcome, Request};

fn main() {
    let path = std::env::args().nth(1).expect("fixture path");
    let source = std::fs::read_to_string(path).expect("read fixture");
    let loaded = Engine.load(&source);
    println!("load={}", u8::from(loaded.is_ok()));
    let Ok(rules) = loaded else { return };
    for method in [b"GET".as_slice(), b"POST", b"GET"] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/marigold"));
        println!("method={}", String::from_utf8_lossy(method));
        let first = tx.process_request_headers().expect("headers");
        println!(
            "phase=1 rc=1 intervention={}",
            u8::from(first != Outcome::Continue)
        );
        let second = tx.process_request_body().expect("body");
        println!(
            "phase=2 rc=1 intervention={}",
            u8::from(second != Outcome::Continue)
        );
        for message in tx.messages() {
            println!(
                "message={}:{}",
                message.rule_id,
                message.message.as_deref().unwrap_or("")
            );
        }
    }
}
