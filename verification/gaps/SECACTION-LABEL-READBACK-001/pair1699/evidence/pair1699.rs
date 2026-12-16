use modsec::{Engine, Request};
use std::{env, error::Error, fs};
fn main() -> Result<(), Box<dyn Error>> {
 let args: Vec<_> = env::args().collect();
 if args.len()!=3 {return Err("client CONFIG INPUT".into())}
 let rules=match Engine.load(&fs::read_to_string(&args[1])?) {Ok(r)=>{println!("LOAD accepted");r},Err(e)=>{println!("LOAD rejected {e:?}");return Ok(())}};
 let data=fs::read_to_string(&args[2])?;
 let rows:Vec<_>=data.lines().map(|line|line.split_whitespace().collect::<Vec<_>>()).collect();
 for fresh in 0..rows.len().max(2) {
  let row=rows.get(fresh).unwrap_or(&rows[0]);
  if row.len()!=3 {return Err("invalid input".into())}
  let request=Request::with_uri(row[0].as_bytes(),row[1].as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80");
  let mut tx=rules.transaction(request);
  println!("FRESH retained={}",tx.messages().len());
  for key in ["label","effect","meta","sourceid","order","readback","never","empty","fruit","picked"] {match tx.tx_get(key)? {Some(v)=>println!("FRESHVAR {key} present {:?}",String::from_utf8_lossy(v)),None=>println!("FRESHVAR {key} absent ")}}
  println!("TX {fresh} method={}",row[0]);
  for call in 0..2 {
   println!("CALL {call} BEGIN");
   match tx.process_request_headers() {Ok(result)=>println!("RETURN {result:?}"),Err(e)=>{println!("RUNTIME ERROR {e:?}");return Err(e.into())}}
   for (i,m) in tx.messages().iter().enumerate() {println!("RETAINED {i} id={} msg={:?} data={:?}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
   for key in ["label","effect","meta","sourceid","order","readback","never","empty","fruit","picked"] {match tx.tx_get(key)? {Some(v)=>println!("TXVAR {key} present {:?}",String::from_utf8_lossy(v)),None=>println!("TXVAR {key} absent ")}}
  }
 }
 Ok(())
}
