use modsec::{Engine, Header, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let text = fs::read_to_string(&args[1])?;
    let rules = Engine.load(&text)?;
    println!("LOAD ok");
    for line in fs::read_to_string(format!("{}/cases.tsv", args[2]))?.lines() {
        let (name, file) = line.split_once('\t').ok_or("case format")?;
        let body = fs::read(format!("{}/{}", args[2], file))?;
        let length = body.len().to_string();
        let headers = [
            Header { name: b"Content-Type", value: b"application/json" },
            Header { name: b"Content-Length", value: length.as_bytes() },
        ];
        let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit?q=plum").with_protocol(b"HTTP/1.1").with_headers(&headers));
        println!("CASE {name} bytes={}", body.len());
        println!("HOST headers {:?}", tx.process_request_headers());
        println!("HOST attach {:?}", tx.set_request_body(&body));
        println!("HOST body {:?}", tx.process_request_body());
        println!("HOST logging {:?}", tx.process_logging());
        for msg in tx.messages() {
            println!("MESSAGE {} {:?} {:?}", msg.rule_id, msg.message.as_deref().unwrap_or(""), msg.logdata.as_deref().unwrap_or(""));
        }
        println!("END {name}");
    }
    Ok(())
}
