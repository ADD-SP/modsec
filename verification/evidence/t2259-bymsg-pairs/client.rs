use modsec::{Engine, Request, Header};
use std::{error::Error, fs};
fn main() -> Result<(), Box<dyn Error>> {
    let a: Vec<_> = std::env::args().collect();
    let source = fs::read_to_string(&a[1])?;
    let rules = match Engine.load(&source) {
        Ok(r) => { println!("LOAD\tOK"); r }
        Err(e) => { println!("LOAD\tERR\t{e}"); return Ok(()); }
    };
    let req=[Header{name:b"Host",value:b"localhost"}];
    let resp=[Header{name:b"Content-Type",value:b"text/plain"}];
    for row in fs::read_to_string(&a[2])?.lines() {
        let v: Vec<_> = row.split('\t').collect();
        let mut tx = rules.transaction(Request::with_uri(v[1].as_bytes(),v[2].as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&req).with_response_headers(&resp).with_response_status(200).with_response_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
        for phase in 1..=5 {
            let r = match phase {1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
            println!("RETURN\t{}\t{phase}\t{r:?}",v[0]);
            for (i,m) in tx.messages().iter().enumerate() {
                println!("MSG\t{}\t{phase}\t{i}\t{}\t{}\t{}",v[0],m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));
            }
        }
    }
    Ok(())
}
