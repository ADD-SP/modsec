use modsec::{Engine, Header, Request};
use std::{env,fs};
fn main() {
 let a:Vec<String>=env::args().collect(); 
 let rules=Engine.load(&fs::read_to_string(&a[1]).unwrap()).unwrap(); println!("LOAD\taccepted");
 let input=fs::read_to_string(&a[2]).unwrap();
 for l in input.lines(){let f:Vec<&str>=l.split('\t').collect(); let h:Vec<Header<'_>>=f[1..].chunks(2).map(|p|Header{name:p[0].as_bytes(),value:p[1].as_bytes()}).collect();
 let req=Request::with_uri(b"GET",a.get(3).map_or(b"/fruit-label-study".as_slice(), |x|x.as_bytes())).with_protocol(b"1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"8080");
 let mut tx=rules.transaction(req); let p1=tx.process_request_headers().unwrap();
 tx.attach_response_headers(&h).unwrap();tx.attach_response_status(200).unwrap();tx.attach_response_protocol(b"HTTP/1.1").unwrap();let p3=tx.process_response_headers().unwrap();
 println!("PHASE\t{}\t{:?}\t{:?}",f[0],p1,p3);
 for m in tx.messages(){println!("MESSAGE\t{}\t{}\t{}\t{}",f[0],m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 for k in ["trace","name","value","count"] {println!("HOST_TX\t{}\t{}\t{:?}",f[0],k,tx.tx_get(k).unwrap().map(|x|String::from_utf8_lossy(x).into_owned()));}
 }
}

