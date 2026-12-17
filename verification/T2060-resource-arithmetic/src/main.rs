use modsec::{Engine, Request};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let rules = match Engine.load(&text) { Ok(r) => { println!("load=success"); r }, Err(e) => { println!("load=error {e}"); return; } };
    for (i, method) in ["POST","GET","PUT","GET","PATCH","GET","HEAD","GET","POST","GET"].iter().enumerate() {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit").with_protocol(b"HTTP/1.1"));
        println!("tx={} method={} phase1={:?}", i, method, tx.process_request_headers());
        for m in tx.messages() {
            println!("record id={} msg={} data={}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
        }
        println!("tx={} phase2={:?}", i, tx.process_request_body());
        for m in tx.messages() {
            println!("retained id={} msg={} data={}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
        }
    }
}
