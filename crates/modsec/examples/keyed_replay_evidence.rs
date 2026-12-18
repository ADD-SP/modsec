//! Offline ordinary garden-label observation client.
use modsec::{Engine, Header, Outcome, Request};

fn main() {
    let root = std::path::Path::new("verification/gaps/ARGS-LITERAL-REPLAY-001");
    let source = std::fs::read_to_string(root.join("rules.template")).unwrap();
    let targets = std::fs::read_to_string(root.join("targets.txt")).unwrap();
    let cases = std::fs::read_to_string(root.join("cases.tsv")).unwrap();
    for target in targets.lines() {
        let rules = Engine.load(&source.replace("TARGET", target)).unwrap();
        for line in cases.lines() {
            let (label, uri) = line.split_once('\t').unwrap();
            let headers = [Header {
                name: b"Host",
                value: b"garden.test",
            }];
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri.as_bytes()).with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            print!("{target}\t{label}\tapi=1,1");
            for message in tx.messages() {
                print!(
                    "\t{}:{}",
                    message.message.as_deref().unwrap_or(""),
                    message.logdata.as_deref().unwrap_or("")
                );
            }
            println!();
        }
    }
}
