//! Offline ordinary action evidence client. Reads local SecLang files only.
use modsec::{Engine, Outcome, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        println!("file\t{path}");
        let source = std::fs::read_to_string(path)?;
        let rules = match Engine.load(&source) {
            Ok(rules) => rules,
            Err(error) => {
                println!("load\treject\t{:?}\t{error}", error.kind());
                continue;
            }
        };
        println!("load\taccept");
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/test?test=test").with_request_body(b"pear"));
        for phase in 1..=5 {
            let outcome = match phase {
                1 => tx.process_request_headers()?,
                2 => tx.process_request_body()?,
                3 => tx.process_response_headers()?,
                4 => tx.process_response_body()?,
                _ => tx.process_logging()?,
            };
            let status = match outcome {
                Outcome::Deny { status, .. } | Outcome::RequestBodyRejected { status } => status,
                _ => 0,
            };
            println!("stage\t{phase}\t{status}\t{outcome:?}");
        }
        for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
            println!(
                "message\t{}:{}:{:?}:{:?}",
                context.phase, message.rule_id, message.message, message.logdata
            );
        }
    }
    Ok(())
}
