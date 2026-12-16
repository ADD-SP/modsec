use modsec::{Engine, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("expected a rules file")?;
    let engine = Engine.load_file(path)?;
    for index in 0..2 {
        let mut tx = engine.transaction(Request::with_uri(b"PUT", b"/quince"));
        let headers = tx.process_request_headers()?;
        let body = tx.process_request_body()?;
        println!("TX {index} headers={headers:?} body={body:?}");
        for message in tx.messages() {
            println!("REC id={} tags={:?}", message.rule_id, message.tags);
        }
    }
    Ok(())
}
