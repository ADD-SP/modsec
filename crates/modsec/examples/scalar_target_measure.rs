use modsec::{Engine, Request};
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let root = env::args().nth(1).ok_or("fixture directory required")?;
    for (rule_file, cases_file) in [
        ("rules.conf", "cases.tsv"),
        ("multimatch.conf", "multimatch-cases.tsv"),
    ] {
        let rules_source = fs::read_to_string(format!("{root}/{rule_file}"))?;
        let rules = match Engine.load(&rules_source) {
            Ok(rules) => rules,
            Err(error) => {
                println!("LOAD\t{rule_file}\trejected\t{:?}\t{error}", error.kind());
                continue;
            }
        };
        println!("LOAD\t{rule_file}\taccepted");
        for line in fs::read_to_string(format!("{root}/{cases_file}"))?.lines() {
            let (case, uri) = line.split_once('\t').ok_or("invalid case row")?;
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            let headers = tx.process_request_headers()?;
            let body = tx.process_request_body()?;
            println!(
                "CASE\t{case}\tURI={uri}\theaders={headers:?}\tbody={body:?}\tcount={}",
                tx.messages().len()
            );
            for (index, message) in tx.messages().iter().enumerate() {
                println!(
                    "MESSAGE\t{case}\tid={}\tmsg={:?}\tdata={:?}\ttags={:?}\tver={:?}\trev={:?}",
                    message.rule_id,
                    message.message,
                    tx.message_logdata_bytes(index),
                    tx.message_tag_bytes(index),
                    message.version,
                    message.revision
                );
            }
        }
    }
    Ok(())
}
