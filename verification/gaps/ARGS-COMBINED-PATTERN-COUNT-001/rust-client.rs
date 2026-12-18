use modsec::{Engine, Request};
fn main() {
    let rules = include_str!("rules.conf");
    let rules = Engine.load(rules).expect("rules load");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?other=plum&fruit=apple"));
    tx.process_request_headers().expect("phase 1");
    for m in tx.messages() {
        println!("rule={};msg={};data={}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
    }
    println!("tx-count={:?}", tx.readback(b"TX:count").expect("readback").map(|v| v.into_iter().map(|x| String::from_utf8_lossy(&x.bytes).into_owned()).collect::<Vec<_>>()));
}
