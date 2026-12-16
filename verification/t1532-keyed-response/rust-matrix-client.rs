use modsec::{Engine, Header, Request};
use std::{env, fs};
fn headers(s: &str) -> Vec<Header<'_>> {
    s.split(';')
        .map(|v| {
            let (n, v) = v.split_once('=').unwrap();
            Header {
                name: n.as_bytes(),
                value: v.as_bytes(),
            }
        })
        .collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    let rules = Engine.load(&fs::read_to_string(&a[1])?)?;
    println!("load=accepted");
    let data = fs::read_to_string(&a[2])?;
    for line in data.lines() {
        let f: Vec<_> = line.split('\t').collect();
        let req = headers(f[1]);
        let resp = headers(f[2]);
        let request = Request::with_uri(b"GET", b"/orchard-probe")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80")
            .with_headers(&req)
            .with_response_headers(&resp)
            .with_response_status(200)
            .with_response_protocol(b"HTTP/1.1");
        let mut tx = rules.transaction(request);
        println!("case={}", f[0]);
        println!("p1={:?}", tx.process_request_headers()?);
        println!("p2={:?}", tx.process_request_body()?);
        println!("p3={:?}", tx.process_response_headers()?);
        println!("p4={:?}", tx.process_response_body()?);
        println!("p5={:?}", tx.process_logging()?);
        for m in tx.messages() {
            println!(
                "message={}:{} data={}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        for k in ["hits", "trace", "label", "val", "saved", "savedname"] {
            println!("tx={k}:{:?}", tx.tx_get(k)?.map(String::from_utf8_lossy));
        }
    }
    Ok(())
}
