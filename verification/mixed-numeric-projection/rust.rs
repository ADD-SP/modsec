use modsec::{Engine, Outcome, Request};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let source = std::fs::read_to_string(path).unwrap();
    let rules = match Engine.load(&source) {
        Ok(rules) => rules,
        Err(error) => { println!("load=-1\n{error}"); return; }
    };
    let retained = [252101,252102].into_iter().filter(|id| matches!(rules.rule_label(*id), modsec::RuleLabelLookup::Rule(_))).count();
    println!("load={retained}");
    for method in ["HEAD", "GET", "HEAD"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        println!("method={method} headers=Continue");
        for m in tx.messages() {
            println!("retained={m:?}");
            println!("record={} msg={:?} data={:?} accuracy={:?} maturity={:?}", m.rule_id, m.message, m.logdata, m.accuracy, m.maturity);
        }
    }
}
