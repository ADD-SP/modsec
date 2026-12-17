use modsec::{Engine, Request, Header};
use std::{env,fs,error::Error};
fn hex(s: &[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn Error>> {
 let a:Vec<String>=env::args().collect(); let source=fs::read_to_string(&a[1])?;
 let rules=match Engine.load(&source){Ok(r)=>{println!("LOAD\taccepted");r},Err(e)=>{println!("LOAD\trejected\nERROR\t{}",hex(e.to_string().as_bytes()));return Ok(())}};
 let hs=[Header{name:b"Host",value:b"localhost"}];let rhs=[Header{name:b"Content-Type",value:b"text/plain"}];
 for line in fs::read_to_string(&a[2])?.lines(){let (case,uri)=line.split_once('\t').ok_or("bad input")?;
 let mut tx=rules.transaction(Request::with_uri(b"GET",uri.as_bytes()).with_headers(&hs).with_response_headers(&rhs).with_response_status(200).with_response_protocol(b"HTTP/1.1"));
 println!("PREP\t{case}\tconnection\t{:?}",tx.process_connection()?);
 for phase in 1..=5 {let ret=match phase{1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()}?;println!("RETURN\t{case}\t{phase}\t{ret:?}");
 for (i,m) in tx.messages().iter().enumerate(){println!("MESSAGE\t{case}\t{phase}\t{i}\t{}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()),m.tags.iter().map(|t|hex(t.as_bytes())).collect::<Vec<_>>().join(","));}}
 }Ok(())
}
