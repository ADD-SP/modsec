use modsec::{Engine, Request, Observer, PhaseEvent, LogDeliveryObservation, Transaction};
use std::{env, fs};
fn hex(s: &[u8]) -> String { s.iter().map(|x| format!("{x:02x}")).collect() }
#[derive(Debug)]
struct Host;
impl Observer for Host {
 fn on_phase(&self, _: PhaseEvent) {}
 fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
  println!("HOSTR {} {} {}|{}",e.rule_id,e.phase,hex(e.message.message.as_deref().unwrap_or("").as_bytes()),hex(e.message.logdata.as_deref().unwrap_or("").as_bytes()));
 }
}
fn snapshot(tx: &Transaction<'_, '_>, stage: &str) {
 println!("SNAP {stage}");
 for (m,c) in tx.messages().iter().zip(tx.message_contexts()) {
  println!("EVENT {} {} {}|{}",m.rule_id,c.phase,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));
 }
 for key in ["saved","label"] {
  match tx.tx_get(key) {
   Ok(Some(v)) => println!("TX {key} present {}",hex(v)),
   Ok(None) => println!("TX {key} missing -"),
   Err(e) => println!("TXERROR {key} {e:?}"),
  }
 }
}
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let path=env::args().nth(1).ok_or("config path")?;
 let bytes=fs::read(&path)?;
 println!("CONFIG {}",hex(&bytes));
 let rules=match Engine.load_with_source(std::str::from_utf8(&bytes)?,&path) {
  Ok(r) => {println!("LOAD 1");r.with_phase_observer(Host)},
  Err(e) => {println!("LOAD -1 {}",hex(format!("{e:?}").as_bytes()));return Ok(())},
 };
 for (index,method) in ["PUT","GET","PUT","PATCH","GET","PATCH","POST","DELETE"].iter().enumerate() {
  println!("BEGIN {index} {method}");
  let request=Request::with_uri(method.as_bytes(), b"/nectarine").with_protocol(b"HTTP/1.1")
   .with_remote_addr(b"127.0.0.1").with_remote_port(b"12400").with_server_addr(b"127.0.0.1").with_server_port(b"80");
  let mut tx=rules.transaction(request);
  println!("RETURN connection {:?}",tx.process_connection());
  println!("RETURN uri construction");
  println!("RETURN request_headers {:?}",tx.process_request_headers());
  snapshot(&tx,"request_headers");
  println!("RETURN request_body {:?}",tx.process_request_body());
  println!("ATTACH status {:?}",tx.attach_response_status(200));
  println!("ATTACH protocol {:?}",tx.attach_response_protocol(b"HTTP/1.1"));
  println!("RETURN response_headers {:?}",tx.process_response_headers());
  println!("RETURN response_body {:?}",tx.process_response_body());
  println!("RETURN logging {:?}",tx.process_logging());
  snapshot(&tx,"logging");println!("END");
 }
 Ok(())
}
