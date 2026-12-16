use modsec::{Argument, Engine, Request, Observer, PhaseEvent, LogDeliveryObservation};
use std::{fs, sync::{Arc, atomic::{AtomicUsize,Ordering}}};
#[derive(Debug)] struct Host { tx: Arc<AtomicUsize> }
impl Observer for Host {
 fn on_phase(&self,_:PhaseEvent) {}
 fn on_log_delivery(&self,e:LogDeliveryObservation<'_>) {
 println!("HOST tx={} phase={} rule={} msg={:?} data={:?}",self.tx.load(Ordering::SeqCst),e.phase,e.rule_id,e.message.message,e.message.logdata);
 }
}
fn main()->Result<(),Box<dyn std::error::Error>> {
 let path=std::env::args().nth(1).ok_or("config path required")?;
 let text=fs::read_to_string(path)?;
 let n=Arc::new(AtomicUsize::new(0));
 let rules=Engine.load(&text)?.with_phase_observer(Host{tx:n.clone()}); println!("LOAD accepted");
 for i in 1..=3 {
 n.store(i,Ordering::SeqCst);
 let (method,fruit,uri)=if i==2 {(b"GET".as_slice(),b"pear".as_slice(),b"/x?fruit=pear".as_slice())}else{(b"POST".as_slice(),b"apple".as_slice(),b"/x?fruit=apple".as_slice())};
 let args=[Argument{name:b"fruit",value:fruit}];
 let mut tx=rules.transaction(Request::with_uri(method,uri).with_argument_sources(Some(&args),None));
 println!("CALL tx={i} phase=1 result={:?}",tx.process_request_headers());
 let r=tx.process_request_body(); println!("CALL tx={i} phase=2 result={r:?} retained={}",tx.messages().len());
 for m in tx.messages(){ println!("RETAIN tx={i} rule={} msg={:?} data={:?}",m.rule_id,m.message,m.logdata); }
 }
 Ok(())
}
