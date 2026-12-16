use modsec::{ConfigSource, Engine, Request, Observer, PhaseEvent, LogDeliveryObservation};
use std::sync::{Arc,Mutex};
#[derive(Debug,Clone,Default)]
struct Seen(Arc<Mutex<Vec<u64>>>);
impl Observer for Seen {
 fn on_phase(&self, _: PhaseEvent) {}
 fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
  self.0.lock().unwrap().push(e.rule_id);
  println!("HOST id={} msg={:?} data={:?}",e.rule_id,e.message.message.as_deref().unwrap_or(""),e.message.logdata.as_deref().unwrap_or(""));
 }
}
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let a:Vec<_>=std::env::args().collect();
 let mode=&a[1]; let origin=&a[2]; let input=&a[3];
 let texts:Vec<_>=a[4..].iter().map(std::fs::read_to_string).collect::<Result<_,_>>()?;
 let sources:Vec<_>=a[4..].iter().zip(&texts).map(|(p,t)|ConfigSource::new(if origin=="shared" {"fruit-unit.conf"} else {p},t)).collect();
 for (p,t) in a[4..].iter().zip(&texts) {println!("INPUT path={} origin={} bytes={}",p,if origin=="shared" {"fruit-unit.conf"} else {p},t.len());}
 let result=match mode.as_str() {
  "method"=>Engine.load_method_sources(&sources),
  "sources"=>Engine.load_sources(&sources),
  "load"=>Engine.load(&texts.join("")).map_err(modsec::SourceError::Rule),
  "composed"=>COMPOSED_CALL,
  _=>return Err("unknown API".into()),
 };
 let rules=match result {Ok(r)=>{println!("LOAD accepted");r},Err(e)=>{println!("LOAD rejected debug={e:?} display={e}");return Ok(())}};
 let seen=Seen::default(); let rules=rules.with_phase_observer(seen.clone());
 for repeat in 0..3 {
  seen.0.lock().unwrap().clear();
  let hit=input=="hit" && repeat!=1;
  let method=if hit {b"PEAR".as_slice()} else {b"PLUM".as_slice()};
  let uri=if hit {b"/fruit?fruit=%20PEAR%20".as_slice()} else {b"/fruit?fruit=PLUM".as_slice()};
  println!("TX {} uri={} method={} version=1.1",repeat,String::from_utf8_lossy(uri),String::from_utf8_lossy(method));
  let mut tx=rules.transaction(Request::with_uri(method,uri));
  println!("CONNECTION {:?}",tx.process_connection());
  let result=tx.process_request_headers();
  println!("HEADERS {:?} retained={} host={}",result,tx.messages().len(),seen.0.lock().unwrap().len());
  for m in tx.messages() {println!("RETAINED id={} msg={:?} data={:?}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
 Ok(())
}
