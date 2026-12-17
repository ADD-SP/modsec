use modsec::{Engine,Request};
use std::{fs,error::Error};
fn main()->Result<(),Box<dyn Error>>{
 let a:Vec<_>=std::env::args().collect();let source=fs::read_to_string(&a[1])?;
 let rules=match Engine.load(&source){Ok(x)=>{println!("LOAD\tOK");x},Err(e)=>{println!("LOAD\tERR\t{e}");return Ok(())}};
 for line in fs::read_to_string(&a[2])?.lines(){let f:Vec<_>=line.split('\t').collect();let mut tx=rules.transaction(Request::with_uri(f[1].as_bytes(),f[2].as_bytes()).with_protocol(b"HTTP/1.1"));
 let r=tx.process_request_headers();println!("RETURN\t{}\t1\t{r:?}",f[0]);dump(f[0],1,&tx);
 let r=tx.process_request_body();println!("RETURN\t{}\t2\t{r:?}",f[0]);dump(f[0],2,&tx);
 }Ok(())}
fn dump(id:&str,phase:u8,tx:&modsec::Transaction<'_, '_>){for (i,m) in tx.messages().iter().enumerate(){println!("MSG\t{id}\t{phase}\t{i}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}}
