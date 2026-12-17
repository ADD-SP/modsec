use modsec::{Engine,Request};
use std::{env,fs,error::Error};
fn hex(v:&[u8])->String{v.iter().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn Error>>{
 let a:Vec<_>=env::args().collect();
 let rules=match Engine.load_file(&a[1]){Ok(r)=>{println!("LOAD\taccepted");r},Err(e)=>{println!("LOAD\trejected");println!("ERROR\t{e:?}\t{e}");return Ok(())}};
 for l in fs::read_to_string(&a[2])?.lines(){
 let (case,uri)=l.split_once('\t').ok_or("bad row")?;
 let mut tx=rules.transaction(Request::with_uri(b"GET",uri.as_bytes()));
 for phase in 1..=2{
 let r=if phase==1{tx.process_request_headers()}else{tx.process_request_body()};
 println!("RETURN\t{case}\t{phase}\t{r:?}");
 for m in tx.messages(){println!("MESSAGE\t{case}\t{phase}\t{}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()),m.tags.iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>().join(","));}
 println!("END\t{case}\t{phase}");
 }
 }
 Ok(())
}
