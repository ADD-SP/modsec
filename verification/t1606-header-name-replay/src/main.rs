use modsec::{Engine, Header, Request};
use std::{env, fs};
fn parse(s: &str) -> Vec<(&str, &str)> {
    if s == "-" {
        vec![]
    } else {
        s.split(';').map(|h| h.split_once('=').unwrap()).collect()
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    let rules = Engine.load(&fs::read_to_string(&a[1])?)?;
    println!("LOAD accepted");
    let data = fs::read_to_string(&a[2])?;
    for l in data.lines() {
        let f: Vec<_> = l.split('\t').collect();
        let req = parse(f[1]);
        let res = parse(f[2]);
        let rh: Vec<_> = req
            .iter()
            .map(|(n, v)| Header {
                name: n.as_bytes(),
                value: v.as_bytes(),
            })
            .collect();
        let sh: Vec<_> = res
            .iter()
            .map(|(n, v)| Header {
                name: n.as_bytes(),
                value: v.as_bytes(),
            })
            .collect();
        println!("CASE {}", f[0]);
        println!("INPUT {} {}", f[1], f[2]);
        let input = Request::with_uri(b"GET", b"/orchard-probe")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80")
            .with_headers(&rh);
        let mut tx = rules.transaction(input);
        println!("P1 {:?}", tx.process_request_headers());
        println!("P2 {:?}", tx.process_request_body());
        tx.attach_response_headers(&sh)?;
        tx.attach_response_status(200)?;
        tx.attach_response_protocol(b"HTTP/1.1")?;
        println!("P3 {:?}", tx.process_response_headers());
        println!("P4 {:?}", tx.process_response_body());
        println!("P5 {:?}", tx.process_logging());
        for m in tx.messages() {
            println!(
                "LOG {} MSG {:?} DATA {:?}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        for k in ["hits", "trace", "label", "val"] {
            println!("TX {k} {:?}", tx.tx_get(k)?.map(String::from_utf8_lossy));
        }
        println!("HOST_REQUEST {:?}", tx.request_headers());
        println!("HOST_RESPONSE {:?}", tx.response_headers());
        println!(
            "HOST_UNCHANGED {} {}",
            tx.request_headers() == rh,
            tx.response_headers() == Some(sh.as_slice())
        );
    }
    Ok(())
}
