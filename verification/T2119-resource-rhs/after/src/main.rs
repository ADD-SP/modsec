use modsec::{Engine, Request};
fn main() {
 let args: Vec<String> = std::env::args().collect();
 let source = std::fs::read_to_string(&args[1]).unwrap();
 let input = std::fs::read_to_string(&args[2]).unwrap();
 let rules = match Engine.load(&source) { Ok(r) => {println!("load=success"); r}, Err(e) => {println!("load=error {e:?}"); return} };
 for (i,line) in input.lines().enumerate() {
 let v:Vec<_>=line.split_whitespace().collect();
 let mut tx = rules.transaction(Request::with_uri(v[0].as_bytes(),v[1].as_bytes()).with_protocol(v[2].as_bytes()).with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200));
 println!("tx={i} method={} uri={} version={} connection={:?}",v[0],v[1],v[2],tx.process_connection());
 for phase in 1..=5 {
 let r=match phase {1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
 println!("tx={i} phase={phase} result={r:?}");
 for m in tx.messages() { println!("record tx={i} phase={phase} id={} msg={} data={}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or("")); }
 }
 }
}
