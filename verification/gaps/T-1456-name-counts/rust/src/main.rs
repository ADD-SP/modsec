use modsec::{Engine,Header,Request};
use std::{env,fs};
fn dump(tx:&modsec::Transaction<'_, '_>,stage:&str) {
 println!("retained {stage} {}",tx.messages().len());
 for m in tx.messages() {println!("message {} |{}| |{}|",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
}
fn main()->Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=env::args().collect();
 let source=fs::read_to_string(&args[1])?;
 let rules=match Engine.load(&source){Ok(r)=>{println!("load accepted");r},Err(e)=>{println!("load rejected {e:?} {e}");return Ok(())}};
 let inputs=fs::read_to_string(&args[2])?;
 for line in inputs.lines(){
  let f:Vec<_>=line.split('\t').collect();
  let (label,uri,body)=(f[0],f[1],f[2]);
  println!("case {label} uri={uri} body={body}");
  let length=body.len().to_string();
  let headers=[Header{name:b"Content-Type",value:b"application/x-www-form-urlencoded"},Header{name:b"Content-Length",value:length.as_bytes()}];
  let request=Request::with_uri(b"POST",uri.as_bytes()).with_headers(&headers).with_request_body(body.as_bytes());
  let mut tx=rules.transaction(request);
  println!("phase1 {:?}",tx.process_request_headers());dump(&tx,"p1");
  println!("phase2 {:?}",tx.process_request_body());dump(&tx,"p2");dump(&tx,"reread-p2");
 }
 Ok(())
}
