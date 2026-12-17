use modsec::{Engine, Header, Request};
fn main() {
 let args: Vec<String> = std::env::args().collect();
 let source=std::fs::read_to_string(&args[1]).unwrap();
 let inputs=std::fs::read_to_string(&args[2]).unwrap();
 let rules=Engine.load(&source).unwrap();
 println!("{{\"load\":\"accepted\"}}");
 for line in inputs.lines(){
  let (id,fruit)=line.split_once('\t').unwrap();
  let headers=[Header { name: b"Host", value: b"fruit.invalid" },Header { name: b"X-Fruit", value: fruit.as_bytes() }];
  let rh=[Header { name: b"Content-Type", value: b"text/plain" }];
  let request=Request::with_uri(b"GET",b"/fruit/plum").with_headers(&headers).with_response_headers(&rh).with_response_status(200).with_response_protocol(b"HTTP/1.1").with_remote_addr(b"192.0.2.21").with_remote_port(b"4123").with_server_addr(b"192.0.2.22").with_server_port(b"8080").with_unique_id(id.as_bytes());
  let mut tx=rules.transaction(request);
  println!("{{\"id\":{id:?},\"setup\":{:?}}}",format!("{:?} {:?} {:?} {:?} {:?}",tx.process_request_headers(),tx.process_request_body(),tx.process_response_headers(),tx.process_response_body(),tx.tx_get("fruitcount")));
  assert_eq!(tx.correlation_id(),Some(id.as_bytes()));
  for n in 1..=3 {
   let result=if args[3]=="reentry" && n>1 {tx.re_evaluate_logging()}else{tx.process_logging()};
   print!("{{\"id\":{id:?},\"step\":{n},\"call\":{:?},\"result\":{:?},\"counter\":{:?},\"correlation\":{:?},\"messages\":[",if args[3]=="reentry" && n>1 {"re_evaluate_logging"}else{"process_logging"},format!("{result:?}"),format!("{:?}",tx.tx_get("fruitcount")),String::from_utf8_lossy(tx.correlation_id().unwrap()));
   for (i,m) in tx.messages().iter().enumerate(){if i>0{print!(",");}let c=&tx.message_contexts()[i];print!("{{\"rule\":{},\"phase\":{},\"opaque_transaction\":{},\"message\":{:?},\"data\":{:?}}}",m.rule_id,c.phase,c.transaction_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
   println!("]}}");
   let a=tx.messages().to_vec(); let b=tx.messages().to_vec();assert_eq!(a,b);
  }
 }
}
