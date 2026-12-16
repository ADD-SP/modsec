use modsec::{Engine, Request, Header, Observer, PhaseEvent, LogDeliveryObservation};
use std::{fs,sync::{Arc,atomic::{AtomicUsize,Ordering}}};
#[derive(Debug)] struct Host { tx: Arc<AtomicUsize> }
impl Observer for Host {
 fn on_phase(&self,_:PhaseEvent) {}
 fn on_log_delivery(&self,e:LogDeliveryObservation<'_>) {println!("HOST tx={} phase={} rule={} msg={:?}",self.tx.load(Ordering::SeqCst),e.phase,e.rule_id,e.message.message);}
}
fn main()->Result<(),Box<dyn std::error::Error>> {
 let argv:Vec<String>=std::env::args().collect();
 let text=fs::read_to_string(&argv[1])?; let inputs=fs::read_to_string(&argv[2])?;
 let counter=Arc::new(AtomicUsize::new(0));
 let rules=match Engine.load(&text) {Ok(r)=>r.with_phase_observer(Host{tx:counter.clone()}),Err(e)=>{println!("LOAD rejected ERROR {e}");std::process::exit(3)}}; println!("LOAD accepted");
 for (idx,fruit) in inputs.lines().enumerate() {let i=idx+1;counter.store(i,Ordering::SeqCst); println!("TX {i} input={fruit}");
  let all=[Header{name:b"Content-Type",value:b"text/plain"},Header{name:b"X-Fruit",value:fruit.as_bytes()}];
  let headers=if fruit=="absent" {&all[..1]}else{&all[..]};
  let request=Request::with_uri(b"GET",b"/fruit").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(headers);
  let request=if fruit=="absent" {request}else{request.with_response_body(fruit.as_bytes())};
  let mut tx=rules.transaction(request);
  println!("CALL tx={i} phase=1 result={:?}",tx.process_request_headers());
  println!("CALL tx={i} phase=2 result={:?}",tx.process_request_body());
  for n in 1..=if argv[3]=="repeat" {2}else{1} {
   let r=tx.process_response_headers(); println!("CALL tx={i} phase=3 n={n} result={r:?} retained={}",tx.messages().len());
   let r=tx.process_response_body(); println!("CALL tx={i} phase=4 n={n} result={r:?} retained={}",tx.messages().len());
  }
  for m in tx.messages(){ println!("RETAIN tx={i} rule={} msg={:?}",m.rule_id,m.message); }
 }
 Ok(())
}
