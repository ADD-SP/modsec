use modsec::{Engine, Header, Outcome, Request};
fn main() {
    let path = std::env::args().nth(1).expect("fixture path");
    let source = std::fs::read_to_string(&path).expect("read fixture");
    let rules = Engine.load(&source).expect("load fixture");
    println!("LOAD\t{path}\tok");
    for (sequence, method) in ["PUT", "PATCH", "PUT"].into_iter().enumerate() {
        let headers = [Header { name: b"Host", value: b"fruit.invalid" }, Header { name: b"X-Fruit", value: b"Loquat" }];
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit/jabuticaba").with_headers(&headers));
        println!("TX\t{}\t{method}\tinitial\t{:?}", sequence + 1, tx.messages().iter().map(|m| (m.rule_id, m.message.as_deref())).collect::<Vec<_>>());
        let outcome = tx.process_request_headers().unwrap();
        assert_eq!(outcome, Outcome::Continue);
        println!("PHASE\t{}\t{method}\trequest_headers\t{:?}", sequence + 1, tx.messages().iter().map(|m| (m.rule_id, m.message.as_deref())).collect::<Vec<_>>());
        let outcome = tx.process_request_body().unwrap();
        assert_eq!(outcome, Outcome::Continue);
        println!("PHASE\t{}\t{method}\trequest_body\t{:?}", sequence + 1, tx.messages().iter().map(|m| (m.rule_id, m.message.as_deref())).collect::<Vec<_>>());
    }
}
