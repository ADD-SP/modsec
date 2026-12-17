use modsec::{Engine,Request};
use std::{env,fs};
fn main() {
 let args:Vec<_>=env::args().collect();
 let rules=match Engine.load(&fs::read_to_string(&args[1]).unwrap()) {Ok(r)=>r,Err(e)=>{println!("LOAD_ERROR {e}");return;}};
 println!("LOAD_OK");
 for (i,line) in fs::read_to_string(&args[2]).unwrap().lines().enumerate() {
  let input:Vec<_>=line.split('\t').collect();
  let mut tx=rules.transaction(Request::with_uri(input[0].as_bytes(),input[1].as_bytes()).with_protocol(input[2].as_bytes()));
  println!("TX {i}");
  for phase in [1,2,5] {
   let result=match phase {1=>tx.process_request_headers(),2=>tx.process_request_body(),_=>tx.process_logging()};
   println!("PHASE {phase} {result:?}");
   for m in tx.messages() {println!("LEGACY {} {} {:?}",m.rule_id,m.message.as_deref().unwrap_or(""),m.audit_logging);}
   for (m,v) in tx.message_visibility() {println!("RETAIN {} {} {} {} {}",m.rule_id,m.message.as_deref().unwrap_or(""),v.server_log,v.audit_retained,v.audit_logging_enabled);}
   println!("MESSAGES {} AUDIT {:?} H_AVAILABLE {}",tx.messages().len(),tx.audit_decision(),tx.audit_sections().is_some());
  }
 }
}
