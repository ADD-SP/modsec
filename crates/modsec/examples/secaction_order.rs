//! Public-API offline receipt; redirect destinations are only printed, never fetched.
use modsec::{Engine, Header, Outcome, Request};

fn stage(name: &str, outcome: Outcome) {
    println!("stage\t{name}\t{outcome:?}");
}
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
    let headers = [
        Header::new(b"Content-Type", b"application/x-www-form-urlencoded"),
        Header::new(b"X-Apple", b"red"),
        Header::new(b"X-Pear", b"green"),
        Header::new(b"apple", b"red"),
        Header::new(b"Cookie", b"apple=red; pear=green"),
    ];
    let response = [Header::new(b"Content-Type", b"text/plain")];
    for fresh in 0..2 {
        println!("transaction\t{fresh}");
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?apple=red&pear=green").with_headers(&headers),
        );
        stage("connection", tx.process_connection()?);
        stage("request_headers", tx.process_request_headers()?);
        tx.attach_request_body(b"apple=red&pear=green")?;
        stage("request_body", tx.process_request_body()?);
        tx.attach_response_headers(&response)?;
        tx.attach_response_status(200)?;
        tx.attach_response_protocol(b"HTTP/1.1")?;
        stage("response_headers", tx.process_response_headers()?);
        tx.attach_response_body(b"fruit")?;
        stage("response_body", tx.process_response_body()?);
        stage("logging", tx.process_logging()?);
        println!("fruit\t{:?}", tx.tx_get("TX.fruit")?);
        println!("count\t{:?}", tx.tx_get("TX.count")?);
        for message in tx.messages() {
            println!("message\t{}\t{:?}", message.rule_id, message.message);
        }
    }
    Ok(())
}
