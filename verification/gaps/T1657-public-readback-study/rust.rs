use modsec::{Engine, Header, Request, Transaction};
use std::borrow::Cow;
fn hex(v: &[u8]) -> String { v.iter().map(|b| format!("{b:02x}")).collect() }
fn unhex(v: &str) -> Vec<u8> { (0..v.len()).step_by(2).map(|i| u8::from_str_radix(&v[i..i+2],16).unwrap()).collect() }
fn snapshot(tx: &Transaction<'_, '_>, stage: &str) {
 for selector in [b"RESPONSE_CONTENT_TYPE".as_slice(), b"response_content_type", b"RESPONSE_HEADERS:content-type", b"RESPONSE_HEADERS_NAMES:content-type", b"RESPONSE_CONTENT_TYPE:x", b"&RESPONSE_CONTENT_TYPE", b"RESPONSE_CONTENT_TYPES"] {
  print!("host={stage} selector={} ",hex(selector));
  match tx.readback(selector) {
   Ok(None)=>println!("unavailable"),
   Ok(Some(v))=>{print!("len={}",v.len());for x in v {print!(" value={} borrowed={} key={}",hex(x.bytes.as_ref()),matches!(x.bytes,Cow::Borrowed(_)),x.key.map(hex).unwrap_or_else(||"none".into()));}println!();},
   Err(e)=>println!("error={e:?}"),
  }
 }
}
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=std::env::args().collect();let source=std::fs::read_to_string(&args[1])?;
 let rules=Engine.load(&source)?;println!("load=accepted");
 for line in std::fs::read_to_string(&args[2])?.lines() {
  let f:Vec<_>=line.split('\t').collect();
  let owned:Vec<_>=if f[2]=="-"{vec![]}else{f[2].split(',').map(|h|{let(k,v)=h.split_once(':').unwrap();(unhex(k),unhex(v))}).collect()};
  let headers:Vec<_>=owned.iter().map(|(k,v)|Header{name:k,value:v}).collect();
  let mut tx=rules.transaction(Request::with_uri(b"GET", b"/fruit"));println!("case={}",f[0]);snapshot(&tx,"initial");
  if f[1]=="early" {tx.attach_response_headers(&headers)?;snapshot(&tx,"early");}
  println!("p1={:?}",tx.process_request_headers());println!("p2={:?}",tx.process_request_body());
  if f[1]=="late" {tx.attach_response_headers(&headers)?;}
  snapshot(&tx,"attached");
  println!("p3={:?}",tx.process_response_headers());snapshot(&tx,"p3");println!("p4={:?}",tx.process_response_body());println!("p5={:?}",tx.process_logging());snapshot(&tx,"p5");
  for m in tx.messages(){println!("message={} msg={} data={}",m.rule_id,hex(m.message.as_deref().unwrap_or_default().as_bytes()),hex(m.logdata.as_deref().unwrap_or_default().as_bytes()));}
 }
 Ok(())
}
