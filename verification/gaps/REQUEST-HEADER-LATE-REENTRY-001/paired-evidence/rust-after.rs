use modsec::{Engine,Request,Header,Transaction};
fn snap(tx:&Transaction<'_, '_>, id:&str, stage:&str, ret:impl std::fmt::Debug) {
 println!("STEP|{id}|{stage}|{ret:?}");
 for m in tx.messages() {println!("MSG|{}|{}|{}|{}|{}|{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""),m.version.as_deref().unwrap_or(""),m.revision.as_deref().unwrap_or(""),m.tags.iter().map(|x|format!("{x},")).collect::<String>());}
 println!("END");
}
fn main(){
 let a:Vec<_>=std::env::args().collect(); let text=std::fs::read_to_string(&a[1]).unwrap();
 let rs=Engine.load(&text).unwrap(); println!("LOAD|accepted");
 let inputs=std::fs::read_to_string(&a[2]).unwrap();
 for line in inputs.lines(){let f:Vec<_>=line.split('\t').collect();
 let headers=[Header{name:b"Host",value:b"orchard.invalid"},Header{name:b"X-Fruit",value:f[3].as_bytes()}];
 let response=[Header{name:b"Content-Type",value:b"text/plain"}];
 let request=Request::with_uri(f[1].as_bytes(),f[2].as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&headers).with_response_headers(&response).with_response_status(202).with_remote_addr(b"198.51.100.81").with_remote_port(b"6437").with_server_addr(b"198.51.100.82").with_server_port(b"8089").with_unique_id(f[0].as_bytes());
 let mut tx=rs.transaction(request);
 let r=tx.process_connection();snap(&tx,f[0],"connection",r);
 // URI fields were supplied through Request, not a separate executable phase.
 if a[3]=="early" {let r=tx.process_logging();snap(&tx,f[0],"early5",r);}
 let r=tx.process_request_headers();snap(&tx,f[0],"headers",r);
 let r=tx.process_request_body();snap(&tx,f[0],"body",r);
 let r=tx.process_response_headers();snap(&tx,f[0],"response_headers",r);
 let r=tx.process_response_body();snap(&tx,f[0],"response_body",r);
 let r=if a[3]=="early" && a[4]=="opt" {tx.re_evaluate_logging()}else{tx.process_logging()};snap(&tx,f[0],"logging1",r);
 if a[3]=="late" || a[3]=="twice" {let r=if a[4]=="opt" {tx.re_evaluate_request_headers_after_logging()}else{tx.process_request_headers()};snap(&tx,f[0],"late_headers1",r);}
 if a[3]=="twice" {let r=if a[4]=="opt" {tx.re_evaluate_request_headers_after_logging()}else{tx.process_request_headers()};snap(&tx,f[0],"late_headers2",r);}
 let r=if a[4]=="opt" {tx.re_evaluate_logging()}else{tx.process_logging()};snap(&tx,f[0],"logging2",r);
 println!("COUNTER|{}|{:?}",f[0],tx.tx_get("counter"));
 }
}
