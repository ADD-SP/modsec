use modsec::{Engine, Request};
use modsec::collections::GlobalCollection;
fn hex(b: &[u8]) -> String { b.iter().map(|v|format!("{v:02x}")).collect() }
fn main() {
 let path=std::env::args().nth(1).expect("fixture path"); let b=std::fs::read(&path).expect("fixture read");
 println!("fixture_hex={}",hex(&b));
 let rules=match Engine.load(std::str::from_utf8(&b).expect("utf8")) { Ok(r)=>{println!("LOAD Ok");r}, Err(e)=>{println!("LOAD Err({e:?})");return;} };
 let namespace=GlobalCollection::new(); let binding=namespace.bind(); let rules=rules.with_global_state(&namespace);
 for method in [b"GET".as_slice(),b"POST",b"GET"] {
 let mut tx=rules.transaction(Request::with_uri(method,b"/fruit"));
 println!("TX method={}",String::from_utf8_lossy(method));
 println!("PHASE request_headers={:?}",tx.process_request_headers());
 for m in tx.messages() {println!("EVENT id={} message_hex={} data_hex={}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 for name in ["rind","plum","apple","copy"] {
 let g=binding.get_for("fruit",name).expect("read label");let v=tx.tx_get(name).expect("read tx");
 println!("READ GLOBAL.{name} present={} hex={} TX.{name} present={} hex={}",u8::from(g.is_some()),g.as_deref().map(hex).unwrap_or_default(),u8::from(v.is_some()),v.map(hex).unwrap_or_default());
 }
 }
}
