use modsec::{Engine,Header,Request};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=std::env::args().collect();
 let bytes=std::fs::read_to_string(&a[1])?;
 let rules=Engine.load(&bytes)?;
 println!("LOAD accepted {}",bytes.len());
 for (i,uri) in std::fs::read_to_string(&a[2])?.lines().enumerate(){
  let h=[Header{name:b"Host",value:b"fruit.invalid"}];
  let req=Request::with_uri(b"GET",uri.as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"15555").with_server_addr(b"127.0.0.1").with_server_port(b"8080");
  let mut tx=rules.transaction(req);
  println!("INPUT {i} GET {uri}");
  println!("RETURN {i} connection {:?}",tx.process_connection()?);
  let mut seen=0;
  for phase in ["headers","body"]{
   let result=if phase=="headers"{tx.process_request_headers()?}else{tx.process_request_body()?};
   println!("RETURN {i} {phase} {result:?}");
   for m in &tx.messages()[seen..]{
    println!("RAW {i} {phase} {m:?}");
    println!("OBS\t{i}\t{phase}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));
   }
   seen=tx.messages().len();
  }
 }
 Ok(())
}
