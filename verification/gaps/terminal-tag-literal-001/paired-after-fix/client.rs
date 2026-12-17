use modsec::{Engine, Header, Request};
use std::{error::Error, fs};
fn hex(s: &str) -> String { s.as_bytes().iter().map(|b| format!("{b:02x}")).collect() }
fn main() -> Result<(), Box<dyn Error>> {
 let manifest=fs::read_to_string(std::env::args().nth(1).ok_or("manifest required")?)?;
 for line in manifest.lines() {
 let (path, hit)=line.split_once('|').ok_or("bad manifest")?;
 let source=fs::read_to_string(path)?;
 let rules=match Engine.load(&source) {
  Ok(r)=>{println!("LOAD\t{path}\tOK");r},
  Err(e)=>{println!("LOAD\t{path}\tERR\nERROR\t{}",hex(&e.to_string()));continue;}
 };
 for (n,method) in [hit,"POST",hit,"GET"].iter().enumerate() {
 let headers=[Header{name:b"Host",value:b"orchard.invalid"}];
 let response=[Header{name:b"Content-Type",value:b"text/plain"}];
 let req=Request::with_uri(method.as_bytes(),b"/orchard-check")
  .with_protocol(b"HTTP/1.1").with_headers(&headers)
  .with_remote_addr(b"127.0.0.1").with_remote_port(b"1234")
  .with_server_addr(b"127.0.0.1").with_server_port(b"80")
  .with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&response);
 let mut tx=rules.transaction(req);
 for stage in ["connection","headers","body","response_headers","response_body","logging"] {
 let rc=match stage {
  "connection"=>tx.process_connection(), "headers"=>tx.process_request_headers(),
  "body"=>tx.process_request_body(), "response_headers"=>tx.process_response_headers(),
  "response_body"=>tx.process_response_body(), _=>tx.process_logging()
 };
 println!("PHASE\t{path}\t{n}\t{stage}\t{rc:?}");
 if rc.is_err() {return Err("phase error".into());}
 println!("COUNT\t{path}\t{n}\t{stage}\t{}",tx.messages().len());
 for (j,m) in tx.messages().iter().enumerate() {
 println!("MSG\t{path}\t{n}\t{stage}\t{j}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));
 for (k,tag) in m.tags.iter().enumerate() {println!("TAG\t{path}\t{n}\t{stage}\t{j}\t{k}\t{}",hex(tag));}
 }
 }
 }
 }
 Ok(())
}
