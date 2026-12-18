use modsec::{Engine, Request, RuleLabelLookup};
fn main() {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path).unwrap();
        match Engine.load(&source) {
            Err(error) => println!("{path} rejected: {error}"),
            Ok(rules) => {
                println!("{path} accepted");
                if let RuleLabelLookup::Rule(label) = rules.rule_label(293901) {
                    print!("label rev=");
                    for byte in label.revision.unwrap_or("").bytes() {
                        print!("{byte:02x}");
                    }
                    println!();
                }
                let mut tx = rules.transaction(Request::new("GET"));
                println!("headers={:?}", tx.process_request_headers());
                for message in tx.messages() {
                    print!("id={} rev=", message.rule_id);
                    for byte in message.revision.as_deref().unwrap_or("").bytes() {
                        print!("{byte:02x}");
                    }
                    println!();
                }
            }
        }
    }
}
