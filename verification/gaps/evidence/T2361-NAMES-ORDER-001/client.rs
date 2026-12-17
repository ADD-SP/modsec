use modsec::{Engine, Header, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let config = std::fs::read_to_string(&args[1])?;
    let rules = Engine.load(&config)?;
    println!("LOAD accepted bytes={}", config.len());
    for (index, uri) in std::fs::read_to_string(&args[2])?.lines().enumerate() {
        let headers = [Header { name: b"Host", value: b"fruit.invalid" }];
        let request = Request::with_uri(b"GET", uri.as_bytes())
            .with_protocol(b"HTTP/1.1").with_headers(&headers)
            .with_remote_addr(b"127.0.0.1").with_remote_port(b"15555")
            .with_server_addr(b"127.0.0.1").with_server_port(b"8080");
        let mut tx = rules.transaction(request);
        println!("INPUT {index} GET {uri}");
        println!("RETURN {index} connection {:?}", tx.process_connection()?);
        let mut offset = 0;
        for phase in ["headers", "body"] {
            let result = if phase == "headers" { tx.process_request_headers()? } else { tx.process_request_body()? };
            println!("RETURN {index} {phase} {result:?}");
            for message in &tx.messages()[offset..] {
                println!("RAW {index} {phase} {message:?}");
                println!("OBS\t{index}\t{phase}\t{}\t{}\t{}", message.rule_id,
                    message.message.as_deref().unwrap_or(""), message.logdata.as_deref().unwrap_or(""));
            }
            offset = tx.messages().len();
        }
    }
    Ok(())
}
