use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let args:Vec<String> = std::env::args().collect();
 let bytes=std::fs::read_to_string(&args[1])?;
 let rules=Engine.load(&bytes)?;
 println!("LOAD accepted bytes={}",bytes.len());
 for (i,method) in args[3..].iter().enumerate() {
  let request=Request::with_uri(method.as_bytes(),args[2].as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"15321").with_server_addr(b"127.0.0.1").with_server_port(b"8080");
  let mut tx=rules.transaction(request);
  println!("RETURN {i} connection {:?}",tx.process_connection()?);
  let mut count=0;
  for stage in ["headers","body"] {
   let result=if stage=="headers" {tx.process_request_headers()?} else {tx.process_request_body()?};
   println!("RETURN {i} {stage} {result:?}");
   for m in &tx.messages()[count..] {
    println!("RAW {i} {stage} {m:?}");
    println!("OBS {i} {stage} {} {} {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));
   }
   count=tx.messages().len();
  }
 }
 Ok(())
}
