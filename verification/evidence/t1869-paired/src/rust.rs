use modsec::{Engine,Request};
fn hex(s: &[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn main(){
 let path=std::env::args().nth(1).expect("input path");
 let rules=match Engine.load_file(path) {Ok(r)=>{println!("LOAD OK");r},Err(e)=>{println!("LOAD ERROR\nERROR {}\nDEBUG {:?}",hex(e.to_string().as_bytes()),e);return;}};
 let hit=std::env::args().nth(2).unwrap_or_else(||"PUT".into());
 for (i,method) in [hit.as_str(),"POST",hit.as_str()].into_iter().enumerate(){
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),b"/orchard"));
 let phase=tx.process_request_headers();println!("TX {i} {method} PHASE {phase:?}");
 for m in tx.messages(){println!("MSG {} {} {}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 for key in ["fruit","late"]{println!("VALUE {key} {}",tx.tx_get(key).unwrap().map(hex).unwrap_or_else(||"MISSING".into()));}
 }
}
