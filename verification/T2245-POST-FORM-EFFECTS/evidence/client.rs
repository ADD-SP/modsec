use modsec::{Engine,Header,Request};
use std::{env,fs};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=env::args().collect();let rules=fs::read_to_string(&a[1])?;
 let engine=Engine.load(&rules)?;println!("LOAD accepted bytes={}",rules.len());
 for (i,line) in fs::read_to_string(&a[2])?.lines().enumerate(){
 let v:Vec<_>=line.split('\t').collect();let (method,uri,body)=(v[0].as_bytes(),v[1].as_bytes(),v[2].as_bytes());
 let len=body.len().to_string();let headers=[Header{name:b"Host",value:b"fruit.invalid"},Header{name:b"Content-Type",value:b"application/x-www-form-urlencoded"},Header{name:b"Content-Length",value:len.as_bytes()}];
 let mut tx=engine.transaction(Request::with_uri(method,uri).with_headers(&headers).with_request_body(body));
 println!("INPUT {i} {line}");println!("RETURN {i} connection {:?}",tx.process_connection()?);
 let mut seen=0;
 for phase in ["headers","body","logging"]{
 let result=match phase {"headers"=>tx.process_request_headers()?, "body"=>tx.process_request_body()?,_=>tx.process_logging()?};println!("RETURN {i} {phase} {result:?}");
 for m in &tx.messages()[seen..]{println!("RAW {i} {phase} {m:?}");println!("OBS {i} {phase} {} {} {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 seen=tx.messages().len();
 }
 }Ok(())
}
