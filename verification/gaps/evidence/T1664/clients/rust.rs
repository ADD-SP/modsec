use modsec::{Engine, Request};
use std::{env, fs};
fn hex(s: &str) -> String { s.as_bytes().iter().map(|b|format!("{b:02x}")).collect() }
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=env::args().collect();
 let source=fs::read_to_string(&args[1])?;
 let rules=match Engine.load(&source) {Ok(r)=>r,Err(e)=>{println!("load=error {e:?}");return Ok(());}};
 println!("load=ok");
 for (n,line) in fs::read_to_string(&args[2])?.lines().enumerate() {
 let mut words=line.split_whitespace();let method=words.next().ok_or("method")?;let uri=words.next().ok_or("uri")?;
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()));
 let outcome=tx.process_request_headers();println!("tx={n} method={method} headers={outcome:?}");
 for m in tx.messages() {println!("message={}|{}|{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));}
 }
 Ok(())
}
