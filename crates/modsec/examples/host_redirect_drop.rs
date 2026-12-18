//! Offline compatibility receipt: prints inert host metadata and never follows destinations.
use modsec::{Engine, Outcome, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("expected rules file")?;
    let source = std::fs::read_to_string(path)?;
    let rules = match Engine.load(&source) {
        Ok(rules) => rules,
        Err(error) => {
            println!("load\t0\n{error}");
            return Ok(());
        }
    };
    println!("load\t1");
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?param1=   test   &param2=test2",
    ));
    let mut outcome = tx.process_request_headers()?;
    if outcome == Outcome::Continue {
        outcome = tx.process_request_body()?;
    }
    match outcome {
        Outcome::Continue => println!("intervention\t0\t200\t0\t"),
        Outcome::Deny { status, .. } => println!("intervention\t1\t{status}\t1\t"),
        Outcome::Redirect { status, path, .. } => {
            let hex: String = path.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
            println!("intervention\t1\t{status}\t1\t{hex}");
        }
        other => return Err(format!("unexpected outcome: {other:?}").into()),
    }
    Ok(())
}
