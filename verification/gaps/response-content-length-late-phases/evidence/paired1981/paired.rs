use modsec::{Engine,Header,Request};
fn main() {
 let a:Vec<_>=std::env::args().collect();
 let rules=Engine.load(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
 println!("LOAD accepted");
 let cases=std::fs::read_to_string(&a[2]).unwrap();
 for l in cases.lines() {
 let c:Vec<_>=l.split('\t').collect(); assert_eq!(c.len(),7);
 println!("CASE {}",c[0]);
 let rq=[Header{name:b"Host",value:b"produce.invalid"}];
 let mut rh=Vec::new();
 if c[2]!="-" {rh.push(Header{name:b"Content-Type",value:c[2].as_bytes()});}
 if c[3]!="-" {rh.push(Header{name:b"Content-Length",value:c[3].as_bytes()});}
 let mut t=rules.transaction(Request::with_uri(b"GET",c[1].as_bytes()).with_headers(&rq).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"32000").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
 println!("P1 {:?}\nP2 {:?}",t.process_request_headers(),t.process_request_body());
 t.attach_response_headers(&rh).unwrap();
 t.attach_response_status(c[4].parse().unwrap()).unwrap();
 t.attach_response_protocol(b"HTTP/1.1").unwrap();
 println!("P3 {:?}",t.process_response_headers());
 if c[5]=="present" {println!("SUBMIT {:?}",t.submit_response_body(c[6].as_bytes()));}
 println!("P4 {:?}\nP5 {:?}",t.process_response_body(),t.process_logging());
 println!("STATUS {}",t.response_status().unwrap());
 assert_eq!(t.response_body().is_some(),c[5]=="present");
 println!("RUST_VIEW body={:?} retained={:?}",t.response_body(),t.retained_response_body());
 for m in t.messages(){println!("MSG {} {} DATA {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
}
