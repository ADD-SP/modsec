use modsec::{Engine, Header, Request};
use std::{env, fs};
fn hex(s: &str) -> String { s.bytes().map(|b| format!("{b:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let args:Vec<_>=env::args().collect();
 let rules=Engine.load(&fs::read_to_string(&args[1])?)?;
 println!("LOAD\tok");
 let input=fs::read_to_string(&args[2])?;
 for line in input.lines() {
  let mut row=line.split('\t');let label=row.next().ok_or("label")?;
  let headers:Vec<_>=row.map(|entry| {let (name,value)=entry.split_once('=').unwrap();Header {name:name.as_bytes(),value:value.as_bytes()}}).collect();
  let mut tx=rules.transaction(Request::with_uri(b"GET",b"/orchard").with_protocol(b"HTTP/1.1").with_headers(&headers).with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"8080"));
  for phase in [1,3] {
   let outcome=if phase==1 { tx.process_request_headers()? } else {tx.attach_response_headers(&headers)?;tx.attach_response_status(200)?;tx.attach_response_protocol(b"HTTP/1.1")?;tx.process_response_headers()?};
   println!("RET\t{label}\t{phase}\t{outcome:?}");
   for m in tx.messages() {println!("MSG\t{label}\t{phase}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));}
  }
 }
 Ok(())
}
