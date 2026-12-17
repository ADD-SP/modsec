use modsec::{Engine, Header, Request, TransactionError};
use std::{env,fs};
fn main() {
 let args:Vec<_>=env::args().collect(); let dir=&args[1]; let mode=&args[2]; let scheme=&args[3];
 let source=fs::read_to_string(format!("{dir}/{mode}.conf")).unwrap();
 let rules=Engine.load(&source).unwrap(); println!("LOAD\taccepted");
 let input=fs::read_to_string(format!("{dir}/inputs.tsv")).unwrap();
 for line in input.lines() {
  let f:Vec<_>=line.split('\t').collect(); let (id,method,uri,fruit)=(f[0],f[1],f[2],f[3]);
  let mut h=vec![Header { name: b"Host", value:b"fruit.invalid" }]; if fruit!="-" { h.push(Header { name:b"X-Harvest", value:fruit.as_bytes() }); }
  let req=Request::with_uri(method.as_bytes(),uri.as_bytes()).with_headers(&h).with_protocol(b"HTTP/1.1").with_unique_id(id.as_bytes()).with_remote_addr(b"198.51.100.61").with_remote_port(b"7257").with_server_addr(b"198.51.100.62").with_server_port(b"8097");
  let mut tx=rules.transaction(req);
  println!("EARLY\t{id}\t{}",matches!(tx.re_evaluate_logging(),Err(TransactionError::State(_))));
  let response=[Header { name:b"Content-Type", value:b"text/plain" }];
  println!("PHASE\t{id}\t{:?}\t{:?}\t{:?}",tx.process_connection(),tx.process_request_headers(),tx.process_request_body());
  tx.attach_response_headers(&response).unwrap();tx.attach_response_status(202).unwrap();tx.attach_response_protocol(b"HTTP/1.1").unwrap();
  println!("RESPONSE\t{id}\t{:?}\t{:?}",tx.process_response_headers(),tx.process_response_body());
  for call in 1..=3 {
   let result=if call==1 || scheme=="default" {tx.process_logging()} else {tx.re_evaluate_logging()};
   println!("CALL\t{id}\t{call}\t{result:?}\t{}\t{}\t{:?}",tx.messages().len(),tx.finalized_audit_record().is_some(),tx.audit_decision());
   for m in tx.messages() {println!("MSG\t{id}\t{call}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
   let n=tx.messages().len();let selected=tx.finalized_audit_record().is_some();let identity=tx.unique_id().unwrap();
   println!("READ\t{id}\t{call}\t{}\t{}\t{}",n==tx.messages().len() && selected==tx.finalized_audit_record().is_some(),identity==id.as_bytes(),tx.finalized_audit_record().map_or(0,|r|r.sections.iter().filter_map(|s|s.messages).map(|m|m.len()).sum::<usize>()));
   for key in ["count","peach","guava"] {println!("TX\t{id}\t{call}\t{key}\t{:?}",tx.tx_get(key).unwrap().map(String::from_utf8_lossy));}
  }
 }
}
