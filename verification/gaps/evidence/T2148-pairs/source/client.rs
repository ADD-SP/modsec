use modsec::{Engine, Request};
use std::{env,fs,error::Error};
fn hx(b:&[u8])->String{b.iter().map(|v|format!("{v:02x}")).collect()}
fn main()->Result<(),Box<dyn Error>>{
 let a:Vec<_>=env::args().collect();let text=fs::read_to_string(&a[1])?;
 let rules=match Engine.load(&text){Ok(r)=>{println!("LOAD\taccepted");r},Err(e)=>{println!("ERROR\t{}",hx(e.to_string().as_bytes()));return Err(e.into())}};
 for (n,uri) in fs::read_to_string(&a[2])?.lines().enumerate(){
  let req=Request::with_uri(b"GET",uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"1234").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200).with_response_protocol(b"HTTP/1.1");
  let mut tx=rules.transaction(req);println!("BEGIN\t{n}\t{}",hx(uri.as_bytes()));
  println!("STAGE\tconnection\t{:?}",tx.process_connection()?);
  println!("STAGE\trequest_headers\t{:?}",tx.process_request_headers()?);
  println!("STAGE\trequest_body\t{:?}",tx.process_request_body()?);
  println!("STAGE\tresponse_headers\t{:?}",tx.process_response_headers()?);
  println!("STAGE\tresponse_body\t{:?}",tx.process_response_body()?);
  println!("STAGE\tlogging\t{:?}",tx.process_logging()?);
  for m in tx.messages(){println!("MESSAGE\t{}\tunavailable\t{}\t{}",m.rule_id,hx(m.message.as_deref().unwrap_or("").as_bytes()),hx(m.logdata.as_deref().unwrap_or("").as_bytes()));}
  for k in ["n","path","pairs","0","1"]{println!("TX\t{k}\t{}",hx(tx.tx_get(&format!("TX.{k}"))?.unwrap_or(b"")));}
  println!("END");
 }Ok(())
}
