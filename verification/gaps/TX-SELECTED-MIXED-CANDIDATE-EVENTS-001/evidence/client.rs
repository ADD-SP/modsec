use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1])?;
    let rules = Engine.load(&source)?;
    println!("LOAD ok bytes={}", source.len());
    for (n, method) in args[2..].iter().enumerate() {
        let request = Request::with_uri(method.as_bytes(), b"/local-fruit")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1").with_remote_port(b"15321")
            .with_server_addr(b"127.0.0.1").with_server_port(b"8080");
        let mut tx = rules.transaction(request);
        println!("PHASE {n} connection {:?}", tx.process_connection()?);
        println!("PHASE {n} request_headers {:?}", tx.process_request_headers()?);
        println!("RAW {n} {:?}", tx.messages());
        for m in tx.messages() {
            println!("OBS {n} {} {} {}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
        }
        let earlier = tx.messages().len();
        println!("PHASE {n} request_body {:?}", tx.process_request_body()?);
        for m in tx.messages().iter().skip(earlier) {
            println!("OBS {n} {} {} {}", m.rule_id, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
        }
    }
    Ok(())
}
