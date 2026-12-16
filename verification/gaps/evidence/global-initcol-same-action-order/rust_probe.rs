use modsec::collections::GlobalCollection;
use modsec::{Engine, Header, Request};
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    let global = GlobalCollection::new();
    let rules = Engine
        .load(&fs::read_to_string(&args[1]).unwrap())
        .unwrap()
        .with_global_state(&global);
    let input = fs::read_to_string(&args[2]).unwrap();
    for row in input.lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let headers: Vec<Header<'_>> = fields[1..]
            .chunks(2)
            .map(|p| Header {
                name: p[0].as_bytes(),
                value: p[1].as_bytes(),
            })
            .collect();
        let request = Request::with_uri(b"GET", b"/fruit-label-study")
            .with_protocol(b"1.1")
            .with_headers(&headers)
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"12345")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"8080");
        let mut tx = rules.transaction(request);
        let p1 = tx.process_request_headers().unwrap();
        tx.attach_response_headers(&headers).unwrap();
        tx.attach_response_status(200).unwrap();
        tx.attach_response_protocol(b"HTTP/1.1").unwrap();
        let p3 = tx.process_response_headers().unwrap();
        println!("PHASE\t{}\t{:?}\t{:?}", fields[0], p1, p3);
        for message in tx.messages() {
            println!(
                "MESSAGE\t{}\t{}\t{}\t{}",
                fields[0],
                message.rule_id,
                message.message.as_deref().unwrap_or(""),
                message.logdata.as_deref().unwrap_or("")
            );
        }
    }
}
