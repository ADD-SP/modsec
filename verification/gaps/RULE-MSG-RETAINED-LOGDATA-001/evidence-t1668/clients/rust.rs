use modsec::{Engine, Request};
use std::{env, fs};
fn hex(s: &str) -> String { s.as_bytes().iter().map(|b|format!("{b:02x}")).collect() }
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=env::args().collect();
 let source=fs::read_to_string(&args[1])?;
 println!("source={}", hex(&source));
 let rules=match Engine.load(&source) {Ok(r)=>r,Err(e)=>{println!("load=error {e:?}");return Ok(());}};
 println!("load=ok");
 for (n,line) in fs::read_to_string(&args[2])?.lines().enumerate() {
 let mut words=line.split_whitespace();let method=words.next().ok_or("method")?;let uri=words.next().ok_or("uri")?;
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200).with_response_protocol(b"HTTP/1.1"));
 let outcome=tx.process_request_headers();println!("tx={n} method={method} headers={outcome:?}");
 if outcome.is_ok() {println!("body={:?}",tx.process_request_body()); println!("response_headers={:?}",tx.process_response_headers()); println!("response_body={:?}",tx.process_response_body()); println!("logging={:?}",tx.process_logging());}
 for key in ["TX.copy", "TX.fruit"] { println!("value={key}|{:?}",tx.tx_get(key)); }
 for m in tx.messages() {println!("message={}|{}|{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));}
 }
 Ok(())
}
