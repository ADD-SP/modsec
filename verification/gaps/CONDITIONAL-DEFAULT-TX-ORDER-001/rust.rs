use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("rules path required")?;
    let rules = Engine.load(&std::fs::read_to_string(path)?)?;
    println!("load=accepted");
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/synthetic"));
        let result = tx.process_request_headers()?;
        print!("method={method} outcome={result:?}");
        for key in ["fruit", "copy", "count"] {
            match tx.tx_get(&format!("TX.{key}"))? {
                Some(value) => print!(" {key}=[{}]", String::from_utf8_lossy(value)),
                None => print!(" {key}=<absent>"),
            }
        }
        println!();
    }
    Ok(())
}
