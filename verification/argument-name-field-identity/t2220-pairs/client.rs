use modsec::{Engine,Request,Header};
use std::{env,fs};
fn hex(b:&[u8])->String {b.iter().map(|v|format!("{v:02x}")).collect()}
fn main(){
 let a:Vec<_>=env::args().collect();let rules=Engine.load(&fs::read_to_string(&a[1]).unwrap()).unwrap();println!("LOAD accepted");
 let cases=fs::read_to_string(&a[2]).unwrap();
 for line in cases.lines(){
 let c:Vec<_>=line.split('\t').collect();
 let headers=[Header{name:b"Content-Type",value:b"application/x-www-form-urlencoded"}];
 let mut tx=rules.transaction(Request::with_uri(c[1].as_bytes(),c[2].as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&headers).with_request_body(c[3].as_bytes()));
 println!("STATUS {} p1 {:?}",c[0],tx.process_request_headers());
 for m in tx.messages(){println!("MSG\t{}\tp1\t{}\t{}\t{}",c[0],m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 println!("STATUS {} p2 {:?}",c[0],tx.process_request_body());
 for m in tx.messages(){println!("MSG\t{}\tp2\t{}\t{}\t{}",c[0],m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 println!("STATUS {} p3 {:?}",c[0],tx.process_response_headers());
 println!("STATUS {} p4 {:?}",c[0],tx.process_response_body());
 println!("STATUS {} p5 {:?}",c[0],tx.process_logging());
 for m in tx.messages(){println!("MSG\t{}\tfinal\t{}\t{}\t{}",c[0],m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 for key in ["qn","qv","fn","fv"] {println!("TX {} {} {:?}",c[0],key,tx.tx_get(key).unwrap().map(hex));}
 for (names,args) in [(b"ARGS_GET_NAMES".as_slice(),b"ARGS_GET".as_slice()),(b"ARGS_POST_NAMES",b"ARGS_POST"),(b"ARGS_NAMES",b"ARGS")] {
 let n=tx.readback(names).unwrap();let v=tx.readback(args).unwrap();
 assert_eq!(n.as_ref().map(|x|x.iter().map(|x|x.bytes.as_ref()).collect::<Vec<_>>()),v.as_ref().map(|x|x.iter().map(|x|x.key.as_deref().unwrap()).collect::<Vec<_>>()));
 assert!(n.as_ref().is_none_or(|v|v.iter().all(|x|x.key.is_none())));
 println!("HOST {} {} {:?}",c[0],String::from_utf8_lossy(names),n);
 }
 }
}
