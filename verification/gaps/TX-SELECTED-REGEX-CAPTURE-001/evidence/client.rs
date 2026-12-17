use modsec::{Engine, Request};
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let a:Vec<String>=std::env::args().collect();
 let s=std::fs::read_to_string(&a[1])?;
 let r=Engine.load(&s)?;
 println!("LOAD accepted bytes={}",s.len());
 for (i,method) in a[2..].iter().enumerate() {
 let req=Request::with_uri(method.as_bytes(),b"/local-fruit").with_protocol(b"HTTP/1.1")
 .with_remote_addr(b"127.0.0.1").with_remote_port(b"15321").with_server_addr(b"127.0.0.1").with_server_port(b"8080");
 let mut t=r.transaction(req);
 println!("RETURN {i} connection {:?}",t.process_connection()?);
 println!("RETURN {i} headers {:?}",t.process_request_headers()?);
 let mut count=0;
 for stage in ["headers","body"] {
 if stage=="body" {println!("RETURN {i} body {:?}",t.process_request_body()?);}
 for m in &t.messages()[count..] {
 println!("RAW {i} {stage} {m:?}");
 println!("OBS {i} {stage} {} {} {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));
 }
 count=t.messages().len();
 }
 }
 Ok(())
}
