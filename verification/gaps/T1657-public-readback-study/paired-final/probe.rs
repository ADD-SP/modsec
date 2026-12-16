use modsec::{Engine, Header, Request};
use std::{env,fs};
fn hex(b:&[u8])->String { b.iter().map(|x|format!("{x:02x}")).collect() }
fn unhex(s:&str)->Vec<u8>{ (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect() }
fn main()->Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=env::args().collect();
 let rules=Engine.load(&fs::read_to_string(&args[1])?)?;
 println!("LOAD\tok");
 for line in fs::read_to_string(&args[2])?.lines(){
  let fields:Vec<_>=line.split('\t').collect(); let label=fields[0]; let body=unhex(fields[1]);
  let owned:Vec<_>=fields[2..].iter().map(|f| {let (k,v)=f.split_once('=').unwrap();(unhex(k),unhex(v))}).collect();
  let headers:Vec<_>=owned.iter().map(|(k,v)|Header{name:k,value:v}).collect();
  let request_headers=[Header{name:b"Host",value:b"local.invalid"}];
  let mut tx=rules.transaction(Request::with_uri(b"GET",b"/palette").with_protocol(b"1.1").with_headers(&request_headers));
  let p1=tx.process_request_headers()?; let p2=tx.process_request_body()?;
  tx.attach_response_headers(&headers)?;tx.attach_response_status(200)?;tx.attach_response_protocol(b"HTTP/1.1")?;
  let p3=tx.process_response_headers()?;
  let sub=tx.submit_response_body(&body)?;
  println!("RETURN\t{label}\t{p1:?}\t{p2:?}\t{p3:?}\tsubmit={sub:?}");
  println!("RETAIN\t{label}\tappend\t{}",hex(tx.retained_response_body().unwrap_or_default()));
  let p4=tx.process_response_body()?;
  println!("RETAIN\t{label}\tp4\t{}",hex(tx.retained_response_body().unwrap_or_default()));
  let p5=tx.process_logging()?;
  println!("FINAL\t{label}\t{p4:?}\t{p5:?}");
  for m in tx.messages(){println!("MSG\t{label}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or_default().as_bytes()),hex(m.logdata.as_deref().unwrap_or_default().as_bytes()));}
  for sel in [b"RESPONSE_CONTENT_TYPE".as_slice(),b"RESPONSE_HEADERS",b"TX:palette",b"TX:stage",b"TX:fruit"] {println!("HOST\t{label}\t{}\t{:?}",String::from_utf8_lossy(sel),tx.readback(sel));}
 }
 Ok(())
}
