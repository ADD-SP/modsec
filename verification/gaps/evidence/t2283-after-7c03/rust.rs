use modsec::{Engine,Request};
fn hex(s:&str)->String{s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=std::env::args().collect();
 let text=std::fs::read_to_string(&a[1])?;
 let rules=Engine.load(&text)?; eprintln!("LOAD OK");
 for (i,line) in std::fs::read_to_string(&a[2])?.lines().enumerate(){
  let v:Vec<_>=line.split('\t').collect(); let (method,uri,body)=(v[0],v[1],v[2]);
  let headers = &[modsec::Header { name:b"Content-Type", value:b"application/x-www-form-urlencoded" }];
  let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_headers(headers).with_request_body(body.as_bytes()).with_protocol(b"HTTP/1.1").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"4242").with_server_addr(b"127.0.0.1").with_server_port(b"8080"));
  eprintln!("TX {i} connection {:?}",tx.process_connection()?);
  for p in 1..=5{
   let ret=match p{1=>tx.process_request_headers()?,2=>tx.process_request_body()?,3=>tx.process_response_headers()?,4=>tx.process_response_body()?,_=>tx.process_logging()?};
   eprintln!("TX {i} phase {p} return {ret:?}");
   println!("SNAP\t{i}\t{p}");
   for m in tx.messages(){
    println!("M\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));
    eprintln!("TX {i} phase {p} message {m:?}");
   }
  }
 }
 Ok(())
}
