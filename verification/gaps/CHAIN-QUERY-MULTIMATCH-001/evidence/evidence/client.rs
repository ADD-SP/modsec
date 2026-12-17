use modsec::{Engine, Request};
fn hex(s: &str) -> String {s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let a:Vec<String>=std::env::args().collect();
 let rules=Engine.load(&std::fs::read_to_string(&a[1])?)?;
 println!("LOAD\taccepted");
 for (i,uri) in std::fs::read_to_string(&a[2])?.lines().enumerate(){
 let req=Request::with_uri(b"GET",uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200).with_response_protocol(b"HTTP/1.1");
 let mut tx=rules.transaction(req);
 println!("TX\t{i}\t{}",hex(uri));
 println!("STAGE\tconnection\t{:?}",tx.process_connection()?);
 println!("STAGE\trequest_headers\t{:?}",tx.process_request_headers()?);
 println!("STAGE\trequest_body\t{:?}",tx.process_request_body()?);
 println!("STAGE\tresponse_headers\t{:?}",tx.process_response_headers()?);
 println!("STAGE\tresponse_body\t{:?}",tx.process_response_body()?);
 println!("STAGE\tlogging\t{:?}",tx.process_logging()?);
 for (m,c) in tx.messages().iter().zip(tx.message_contexts()) {println!("MSG\t{}\t{}\t{}\t{}",m.rule_id,c.phase,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));}
 }
 Ok(())
}
