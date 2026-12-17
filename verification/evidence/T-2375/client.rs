use modsec::{Engine, Header, Request};
use std::{env, error::Error, fs};
fn hex(v: &[u8]) -> String {v.iter().map(|b|format!("{b:02x}")).collect()}
fn main() -> Result<(),Box<dyn Error>> {
 let a:Vec<_>=env::args().collect();
 let rules=match Engine.load_file(&a[1]) {Ok(r)=>{println!("LOAD\taccepted");r},Err(e)=>{println!("LOAD\trejected");println!("ERROR\t{e:?}\t{e}");return Ok(())}};
 let headers=[Header{name:b"Host",value:b"orchard.invalid"},Header{name:b"X-Seed",value:b"plum"}];
 let response=[Header{name:b"Content-Type",value:b"text/plain"}];
 for row in fs::read_to_string(&a[2])?.lines(){
 let (name,uri)=row.split_once('\t').ok_or("invalid input")?;
 let request=Request::with_uri(b"GET",uri.as_bytes()).with_headers(&headers).with_request_body(b"").with_response_headers(&response).with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_body(b"");
 let mut tx=rules.transaction(request);
 for phase in 1..=5 {
 let result=match phase {1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
 println!("RETURN\t{name}\t{phase}\t{result:?}");
 for m in tx.messages(){println!("MESSAGE\t{name}\t{phase}\t{}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()),m.tags.iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>().join(","));}
 println!("END\t{name}\t{phase}");
 }
 }
 Ok(())
}
