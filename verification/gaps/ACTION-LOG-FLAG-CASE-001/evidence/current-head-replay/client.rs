use modsec::{Engine, Request};
fn main() {
    let path = std::env::args().nth(1).expect("fixture path");
    let source = std::fs::read_to_string(path).expect("read fixture");
    let rules = match Engine.load(&source) {
        Ok(rules) => rules,
        Err(error) => {
            println!("LOAD ERR {error}");
            return;
        }
    };
    for method in ["PUT", "PATCH", "PUT"] {
        let mut tx = rules.transaction(Request::new(method));
        let outcome = tx.process_request_headers();
        let labels: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| {
                format!(
                    "{}|{}|{}",
                    m.rule_id,
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                )
            })
            .collect();
        println!("{method} result={outcome:?} messages={labels:?}");
    }
}
