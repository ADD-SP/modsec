use modsec::{Engine, Header, Request, Severity};
use std::{env, fs, error::Error};
fn hex(s: &[u8]) -> String {s.iter().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn Error>>{
let a:Vec<_>=env::args().collect();let source=fs::read_to_string(&a[1])?;
let r=match Engine.load(&source){Ok(r)=>{println!("LOAD\taccepted");r},Err(e)=>{println!("LOAD\trejected");eprintln!("{e:?}");return Ok(())}};
for line in fs::read_to_string(&a[2])?.lines(){let a:Vec<_>=line.split('\t').collect();let headers:Vec<_>=if a[3]=="-"{Vec::new()}else{a[3].split(';').map(|h|{let(k,v)=h.split_once('=').ok_or("bad header")?;Ok(Header{name:k.as_bytes(),value:v.as_bytes()})}).collect::<Result<_,Box<dyn Error>>>()?};let mut t=r.transaction(Request::with_uri(a[1].as_bytes(),a[2].as_bytes()).with_protocol(b"1.1").with_headers(&headers));
for p in 1..=2 {let result=if p==1{t.process_request_headers()?}else{t.process_request_body()?};println!("PHASE\t{}\t{p}\t{result:?}",a[0]);for(i,m)in t.messages().iter().enumerate(){let severity=match m.message_severity(){Severity::Numeric(n)=>n,Severity::Notice=>5,_=>-1};println!("MSG\t{}\t{p}\t{i}\t{}\t{}\t{}\t{severity}",a[0],m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(t.message_logdata_bytes(i).unwrap_or_default()));}}
}Ok(())}
