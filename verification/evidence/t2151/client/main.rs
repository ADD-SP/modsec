use modsec::{Engine, Request};
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=std::env::args().collect();
 let source=std::fs::read_to_string(&args[1])?;
 let rules=match Engine.load(&source) {Ok(r)=>{println!("LOAD ACCEPT");r},Err(e)=>{println!("LOAD REJECT\nERROR {e:?}");return Ok(())}};
 for (index,line) in std::fs::read_to_string(&args[2])?.lines().enumerate() {
  let fields:Vec<_>=line.split_whitespace().collect();
  let protocol=format!("HTTP/{}",fields[2]);
  let mut tx=rules.transaction(Request::with_uri(fields[0].as_bytes(),fields[1].as_bytes()).with_protocol(protocol.as_bytes()));
  let h=tx.process_request_headers();
  println!("TX {index} {} {} HEADERS {h:?}",fields[0],fields[1]);
  for m in tx.messages() {println!("MSG {} DATA {}",m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
 Ok(())
}
