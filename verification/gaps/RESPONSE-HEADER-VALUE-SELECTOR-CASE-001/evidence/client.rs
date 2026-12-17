use modsec::{Engine, Header, Request};
use std::{error::Error,fs};
fn main()->Result<(),Box<dyn Error>> {
 let root=std::env::args().nth(1).ok_or("root")?;
 let rules=match Engine.load(&fs::read_to_string(format!("{root}/rules.conf"))?) {Ok(r)=>r,Err(e)=>{println!("LOAD\tERROR\t{e:?}");return Ok(())}};
 println!("LOAD\tOK");
 for line in fs::read_to_string(format!("{root}/inputs.tsv"))?.lines(){
 let row:Vec<_>=line.split('\t').collect();
 let headers:Vec<_>=row[2].split(';').map(|s|{let (n,v)=s.split_once('=').unwrap();Header{name:n.as_bytes(),value:v.as_bytes()}}).collect();
 println!("CASE\t{}",row[0]);
 let req=Request::with_uri(b"GET",b"/fruit").with_protocol(b"HTTP/1.1");
 let mut tx=rules.transaction(if row[1]=="early"{req.with_response_headers(&headers)}else{req});
 tx.process_connection()?;tx.process_request_headers()?;
 println!("SNAP\trequest");for m in tx.messages(){println!("MSG\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 tx.process_request_body()?;if row[1]=="delayed"{tx.attach_response_headers(&headers)?;}
 tx.process_response_headers()?;
 println!("SNAP\tresponse");for m in tx.messages(){println!("MSG\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
 Ok(())
}
