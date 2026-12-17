use modsec::{Engine, Request};
use std::{env,fs,error::Error};
fn hex(v: &[u8])->String { v.iter().map(|b|format!("{b:02x}")).collect() }
fn main()->Result<(),Box<dyn Error>> {
 let root=env::args().nth(1).ok_or("fixture root")?;
 let cases=fs::read_to_string(format!("{root}/cases.tsv"))?;
 for name in fs::read_to_string(format!("{root}/manifest.txt"))?.lines() {
  println!("CASE\t{name}");
  let text=fs::read_to_string(format!("{root}/{name}.rules"))?;
  let rules=match Engine.load(&text) {Ok(r)=>{println!("LOAD\tOK");r}, Err(e)=>{println!("LOAD\tERROR\t{e:?}");continue}};
  for (index,line) in cases.lines().enumerate() {
   let f:Vec<_>=line.split('\t').collect();
   println!("TX\t{index}\t{}",f[0]);
   let protocol=if f[3]=="EMPTY" {""} else {f[3]};
   let request=if f[3]=="ABSENT" {Request::with_uri(b"",b"")} else {Request::with_uri(f[1].as_bytes(),f[2].as_bytes()).with_protocol(protocol.as_bytes())};
   let mut tx=rules.transaction(request.with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200).with_response_protocol(b"HTTP/1.1"));
   macro_rules! readout { ($stage:expr) => { for selector in [b"REQUEST_PROTOCOL".as_slice(),b"&REQUEST_PROTOCOL",b"TX:fruit_count"] { match tx.readback(selector) { Ok(Some(v))=> println!("READBACK\t{}\t{}\t{:?}",$stage,String::from_utf8_lossy(selector),v.iter().map(|x|hex(&x.bytes)).collect::<Vec<_>>()), other=>println!("READBACK\t{}\t{}\t{:?}",$stage,String::from_utf8_lossy(selector),other) } } }; }
   readout!("fresh");
   println!("RETURN\tconnection\t{:?}",tx.process_connection());
   println!("RETURN\theaders\t{:?}",tx.process_request_headers());
   readout!("after-phase1");
   println!("RETURN\tbody\t{:?}",tx.process_request_body());
   readout!("after-phase2");
   println!("RETURN\tresponse-headers\t{:?}",tx.process_response_headers());
   println!("RETURN\tresponse-body\t{:?}",tx.process_response_body());
   println!("RETURN\tlogging\t{:?}",tx.process_logging());
   readout!("after-phase5");
   for m in tx.messages() {println!("MESSAGE\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
  }
 }
 Ok(())
}
