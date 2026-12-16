use modsec::{Engine,Request};
use std::{env,fs,error::Error};
fn main() -> Result<(),Box<dyn Error>> {
 let args:Vec<String>=env::args().collect();
 if args.len()!=3 {return Err("usage: client CONFIG TRANSACTIONS".into())}
 let config=fs::read_to_string(&args[1])?;
 let inputs=fs::read_to_string(&args[2])?;
 let rules=match Engine.load(&config) { Ok(r)=>{println!("load=accepted");r}, Err(e)=>{println!("load=rejected error={e:?}");return Ok(())}};
 for (index,line) in inputs.lines().enumerate() {
  let row:Vec<&str>=line.split('\t').collect();
  if row.len()!=3 {return Err("invalid transaction row".into())}
  let mut tx=rules.transaction(Request::with_uri(row[0].as_bytes(),row[1].as_bytes()));
  let result=tx.process_request_headers();
  println!("tx={} method={} uri={} phase1={result:?}",index+1,row[0],row[1]);
  for m in tx.messages() { println!("{}|{}|{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or("")); }
  println!("events={}",tx.messages().len());
 }
 Ok(())
}
