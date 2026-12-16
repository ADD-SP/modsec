use modsec::{Engine,Header,Request,Transaction};
use std::{fs,env};
fn hex(b:&[u8])->String {b.iter().map(|v|format!("{v:02x}")).collect()}
fn snap(t:&Transaction<'_, '_>, label:&str, phase:&str) {
 println!("SNAP {label} {phase} typed_status={:?} typed_protocol={:?}",t.response_status(),t.response_protocol().map(hex));
 for s in [b"RESPONSE_STATUS".as_slice(),b"response_protocol",b"RESPONSE_STATUS:",b"RESPONSE_PROTOCOL:apple",b"&RESPONSE_STATUS",b"STATUS",b"STATUS_LINE",b"RESPONSE_STATUS|RESPONSE_PROTOCOL",b"RESPONSE_STATUS\0",b"RESPONSE_STATUS,RESPONSE_STATUS"] {
  let v=t.readback(s).map(|x|x.map(|a|a.into_iter().map(|v|(v.key.map(hex),hex(v.bytes.as_ref()))).collect::<Vec<_>>()));
  println!("READ {} {v:?}",hex(s));
 }
 for k in ["p30","p31","p40","p41"] {println!("TX {k} {:?}",t.tx_get(k).map(|x|x.map(hex)));}
 for (i,m) in t.messages().iter().enumerate() {println!("MSG {} {:?} {:?}",m.rule_id,t.message_text_bytes(i).map(hex),t.message_logdata_bytes(i).map(hex));}
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let dir=env::args().nth(1).ok_or("directory")?;
 let rules=Engine.load(&fs::read_to_string(format!("{dir}/rules.conf"))?)?;
 println!("LOAD Ok");
 for line in fs::read_to_string(format!("{dir}/cases.tsv"))?.lines(){
 let c:Vec<_>=line.split('\t').collect();let label=c[0];let status=c[1].parse::<u16>()?;let update=c[3].parse::<u16>()?;
 let protocol:Vec<u8>=if c[2]=="-"{vec![]}else{(0..c[2].len()).step_by(2).map(|i|u8::from_str_radix(&c[2][i..i+2],16).unwrap()).collect()};
 let headers=[Header{name:b"Content-Type",value:b"text/plain"}];
 let mut tx=rules.transaction(Request::with_uri(b"GET",b"/apple"));
 snap(&tx,label,"fresh");
 println!("PHASE1 {:?}",tx.process_request_headers());println!("PHASE2 {:?}",tx.process_request_body());
 println!("ATTACH {:?} {:?} {:?}",tx.attach_response_headers(&headers),tx.attach_response_status(status),tx.attach_response_protocol(&protocol));
 println!("DUPLICATE {:?} {:?}",tx.attach_response_status(status),tx.attach_response_protocol(&protocol));
 snap(&tx,label,"attached");
 // Move the transaction while its protocol/header buffers are non-static caller-owned locals.
 let mut tx=std::thread::scope(|scope|scope.spawn(move||tx).join().unwrap());
 println!("PHASE3 {:?}",tx.process_response_headers());snap(&tx,label,"phase3");
 if update!=0 {println!("UPDATE {:?}",tx.update_response_status(update));snap(&tx,label,"updated");}
 println!("LATE_ATTACH {:?} {:?}",tx.attach_response_status(status),tx.attach_response_protocol(&protocol));
 println!("BODY {:?}",tx.attach_response_body(b"apple"));println!("PHASE4 {:?}",tx.process_response_body());snap(&tx,label,"phase4");
 println!("LATE_UPDATE {:?}",tx.update_response_status(204));
 println!("PHASE5 {:?}",tx.process_logging());snap(&tx,label,"phase5");
 println!("INVALID_UPDATE {:?}",tx.update_response_status(0));
 }
 let fresh=rules.transaction(Request::new("GET"));snap(&fresh,"final-fresh","fresh");
 Ok(())
}
