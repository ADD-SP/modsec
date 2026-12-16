use modsec::{Engine, Request, Transaction};
use std::{env,fs};
fn readback(tx: &Transaction<'_, '_>, stage: &str) {
    print!("READ {stage}");
    for selector in [b"MATCHED_VAR".as_slice(), b"MATCHED_VAR_NAME", b"TX:hit", b"TX:later", b"TX:observed"] {
        print!(" {}={:?}", String::from_utf8_lossy(selector), tx.readback(selector));
    }
    println!();
}
fn messages(tx: &Transaction<'_, '_>, stage: &str) {
    for m in tx.messages() {
        println!("RETAINED_{stage} id={} msg={:?} data={:?}",m.rule_id,m.message,m.logdata);
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len()!=3 { return Err("usage: rust_client RULES INPUTS".into()); }
    let text=fs::read_to_string(&args[1])?;
    let input=fs::read_to_string(&args[2])?;
    let rules=match Engine.load(&text) {
        Ok(r)=>{println!("LOAD accepted");r},
        Err(e)=>{println!("LOAD rejected {e:?}");std::process::exit(3)}
    };
    for (index,uri) in input.lines().enumerate() {
        println!("TX {} URI {uri:?}",index+1);
        let request=Request::with_uri(b"GET",uri.as_bytes()).with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1").with_remote_port(b"12345")
            .with_server_addr(b"127.0.0.1").with_server_port(b"8080");
        let mut tx=rules.transaction(request);
        readback(&tx,"fresh");
        println!("CONNECTION {:?}",tx.process_connection());
        println!("URI supplied_at_construction method=GET protocol=HTTP/1.1");
        println!("HEADERS_RESULT {:?}",tx.process_request_headers());
        readback(&tx,"headers");messages(&tx,"HEADERS");
        println!("BODY_RESULT {:?}",tx.process_request_body());
        readback(&tx,"body");messages(&tx,"BODY");
    }
    Ok(())
}
