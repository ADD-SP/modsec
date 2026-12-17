use modsec::{Engine, Request};
fn main() {
    let path = std::env::args().nth(1).unwrap();
    let source = std::fs::read_to_string(&path).unwrap();
    let rules = match Engine.load(&source) {
        Ok(rules) => {
            println!("load=accepted");
            rules
        }
        Err(error) => {
            println!("load=rejected error={error}");
            return;
        }
    };
    for method in ["PATCH", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        let outcome = tx.process_request_headers().unwrap();
        println!(
            "method={method} outcome={outcome:?} messages={}",
            tx.messages().len()
        );
        for message in tx.messages() {
            println!(
                "id={} message={:?} data={:?} severity={:?} accuracy={:?} maturity={:?}",
                message.rule_id,
                message.message,
                message.logdata,
                message.message_severity(),
                message.accuracy,
                message.maturity
            );
            for tag in &message.tags {
                println!("tag={tag:?}");
            }
        }
    }
}
