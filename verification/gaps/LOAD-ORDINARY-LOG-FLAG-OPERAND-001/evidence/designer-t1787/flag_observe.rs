use modsec::{Engine, Request, RuleSet};
use std::{fs, path::Path};
fn execute(rules: RuleSet) {
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    let outcome = tx.process_request_headers();
    println!("TX headers={outcome:?} messages={}", tx.messages().len());
    for message in tx.messages() {
        println!("MESSAGE id={} message={:?} data={:?}", message.rule_id, message.message, message.logdata);
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut paths: Vec<_> = fs::read_dir(std::env::args().nth(1).ok_or("fixture directory required")?)?
        .map(|entry| entry.map(|entry| entry.path())).collect::<Result<_, _>>()?;
    paths.sort();
    for path in paths {
        if path.extension().and_then(|x| x.to_str()) != Some("conf") { continue; }
        let source = fs::read_to_string(&path)?;
        for api in ["text", "named", "file"] {
            println!("CASE fixture={} api={api}", Path::new(&path).file_name().ok_or("filename")?.to_string_lossy());
            match api {
                "text" => match Engine.load(&source) {
                    Ok(rules) => { println!("LOAD accept"); execute(rules); }
                    Err(error) => println!("LOAD reject debug={error:?} display={error}"),
                },
                _ => {
                    let result = if api == "named" { Engine.load_with_source(&source, &path) } else { Engine.load_file(&path) };
                    match result {
                        Ok(rules) => { println!("LOAD accept"); execute(rules); }
                        Err(error) => println!("LOAD reject debug={error:?} display={error}"),
                    }
                }
            }
        }
    }
    Ok(())
}
