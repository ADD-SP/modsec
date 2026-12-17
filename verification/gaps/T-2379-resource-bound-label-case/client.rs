use modsec::{Engine, Request, Header};
use std::{env,fs,error::Error};
fn main()->Result<(),Box<dyn Error>> {
 let root=env::args().nth(1).ok_or("root")?;
 for name in fs::read_to_string(format!("{root}/configs.txt"))?.lines() {
 let rules=Engine.load(&fs::read_to_string(format!("{root}/{name}.conf"))?)?;
 println!("LOAD\t{name}\taccepted");
 for line in fs::read_to_string(format!("{root}/cases.tsv"))?.lines() {
 let cols:Vec<_>=line.split('\t').collect(); let (case,method,uri)=(cols[0],cols[1],cols[2]);
 let reqheaders=[Header{name:b"Host",value:b"fruit.invalid"},Header{name:b"Content-Length",value:b"0"}];
 let respheaders=[Header{name:b"Content-Type",value:b"text/plain"},Header{name:b"Content-Length",value:b"5"}];
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&reqheaders).with_request_body(b"").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&respheaders));
 println!("PHASE\t{name}\t{case}\t1\t{:?}",tx.process_request_headers()?);
 println!("PHASE\t{name}\t{case}\t2\t{:?}",tx.process_request_body()?);
 println!("PHASE\t{name}\t{case}\t3\t{:?}",tx.process_response_headers()?);
 tx.submit_response_body(b"fruit")?;
 println!("PHASE\t{name}\t{case}\t4\t{:?}",tx.process_response_body()?);
 println!("PHASE\t{name}\t{case}\t5\t{:?}",tx.process_logging()?);
 for (i,m) in tx.messages().iter().enumerate() {
 println!("MSG\t{name}\t{case}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),String::from_utf8_lossy(tx.message_logdata_bytes(i).unwrap_or_default()));
 }
 }
 } Ok(())
}
