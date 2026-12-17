use modsec::{Engine,Header,Request};
use std::{env,fs};
fn main() {
 let root=env::args().nth(1).unwrap();
 for config in fs::read_to_string(format!("{root}/configs.txt")).unwrap().lines() {
  let source=fs::read_to_string(format!("{root}/fixtures/{config}.conf")).unwrap();
  let rules=match Engine.load(&source) {Ok(r)=>r,Err(e)=>{println!("LOAD\t{config}\trejected\t{e}");continue}};
  println!("LOAD\t{config}\taccepted");
  for row in fs::read_to_string(format!("{root}/cases.tsv")).unwrap().lines(){
   let v:Vec<_>=row.split('\t').collect(); let (label,uri,body)=(v[0],v[1],v[2]);
   let len=body.len().to_string();
   let headers=[Header{name:b"Content-Type",value:b"application/x-www-form-urlencoded"},Header{name:b"Content-Length",value:len.as_bytes()}];
   let response=[Header{name:b"Content-Type",value:b"text/plain"},Header{name:b"Content-Length",value:b"4"}];
   let req=Request::with_uri(b"POST",uri.as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&headers).with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&response).with_response_body(b"plum");
   let mut tx=rules.transaction(req);
   let p1=tx.process_request_headers(); let attach=tx.set_request_body(body.as_bytes());
   let p2=tx.process_request_body(); let p3=tx.process_response_headers(); let p4=tx.process_response_body();let p5=tx.process_logging();
   println!("CASE\t{config}\t{label}\tp1={p1:?}\tattach={attach:?}\tp2={p2:?}\tp3={p3:?}\tp4={p4:?}\tp5={p5:?}\tcount={}",tx.messages().len());
   for m in tx.messages(){println!("MESSAGE\t{config}\t{label}\t{}\t{}\t{}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""),m.version.as_deref().unwrap_or(""),m.revision.as_deref().unwrap_or(""),m.tags.join(","));}
  }
 }
}
