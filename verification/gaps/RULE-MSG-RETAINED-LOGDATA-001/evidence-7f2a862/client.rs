use modsec::{Engine,Request};
fn hex(b:&[u8])->String {b.iter().map(|x|format!("{x:02x}")).collect()}
fn main(){
 let path=std::env::args().nth(1).expect("fixture argument");
 let source=std::fs::read(&path).expect("fixture read");
 println!("READ bytes={} hex={}",source.len(),hex(&source));
 let rules=match Engine.load(std::str::from_utf8(&source).expect("fixture utf8")){Ok(r)=>{println!("LOAD ok");r},Err(e)=>{println!("LOAD error {e:?}");return;}};
 for (i,method) in ["PATCH","GET","PATCH"].iter().enumerate(){
  let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),b"/fruit"));
  println!("TX {i} {method} headers={:?}",tx.process_request_headers());
  for m in tx.messages(){println!("EVENT {} {} {}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
  for key in ["fruit","copied"] {println!("VALUE {key} {:?}",tx.tx_get(key).map(|v|v.map(hex)));}
 }
}
