use modsec::{Engine,Header,Request};
use std::{fs,error::Error};
fn main()->Result<(),Box<dyn Error>> {
 let d=std::env::args().nth(1).ok_or("directory")?;
 let rules=Engine.load(&fs::read_to_string(format!("{d}/rules.conf"))?)?;
 println!("LOAD OK");
 let input=fs::read_to_string(format!("{d}/inputs.tsv"))?;
 for row in input.lines().filter(|s| !s.is_empty()) {
  let(label,fields)=row.split_once('\t').ok_or("tab")?;
  let pairs:Vec<_>=if fields=="-"{vec![]}else{fields.split(';').map(|p|p.split_once('=').ok_or("equals")).collect::<Result<_,_>>()?};
  let h:Vec<_>=pairs.iter().map(|(n,v)|Header{name:n.as_bytes(),value:v.as_bytes()}).collect();
  let mut tx=rules.transaction(Request::with_uri(b"GET",b"/fruit-conformance").with_protocol(b"HTTP/1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"1234").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
  println!("CASE {label}");
  println!("CONNECTION {:?}",tx.process_connection()?);
  println!("PHASE 1 {:?}",tx.process_request_headers()?);
  for m in tx.messages(){println!("MSG {} {} | {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
 Ok(())
}
