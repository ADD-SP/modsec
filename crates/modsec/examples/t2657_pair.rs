use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let source = std::fs::read_to_string(&a[1])?;
    let rules = Engine.load(&source)?;
    println!("LOAD accepted bytes={}", source.len());
    let cases = std::fs::read_to_string(&a[2])?;
    for (i, line) in cases.lines().enumerate() {
        let (method, uri) = line.split_once('\t').ok_or("tsv")?;
        let req = Request::with_uri(method.as_bytes(), uri.as_bytes())
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"15321")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"8080");
        let mut tx = rules.transaction(req);
        println!("INPUT {i} {method} {uri}");
        println!("RETURN {i} connection {:?}", tx.process_connection()?);
        let mut seen = 0;
        for phase in ["headers", "body"] {
            let result = if phase == "headers" {
                tx.process_request_headers()?
            } else {
                tx.process_request_body()?
            };
            println!("RETURN {i} {phase} {result:?}");
            for m in &tx.messages()[seen..] {
                println!("RAW {i} {phase} {m:?}");
                println!(
                    "OBS {i} {phase} {} {} {}",
                    m.rule_id,
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                );
            }
            seen = tx.messages().len();
        }
    }
    Ok(())
}
