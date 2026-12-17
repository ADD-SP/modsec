use modsec::{Engine, Header, Request};
use std::{fs,error::Error};
fn main()->Result<(),Box<dyn Error>>{
 let root=std::env::args().nth(1).ok_or("root")?;
 for c in fs::read_to_string(format!("{root}/cases.txt"))?.lines(){
 println!("CASE\t{c}");
 let source=fs::read_to_string(format!("{root}/{c}.conf"))?;
 let rules=match Engine.load(&source){Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERROR\t{e:?}");continue}};
 for line in fs::read_to_string(format!("{root}/inputs.tsv"))?.lines(){
 let f:Vec<_>=line.split('\t').collect();println!("TX\t{}",f[0]);
 let headers:Vec<_>=if f[2]=="-"{vec![]}else{f[2].split('|').map(|h|{let(n,v)=h.split_once('=').unwrap();Header{name:n.as_bytes(),value:v.as_bytes()}}).collect()};
 let req=Request::with_uri(f[1].as_bytes(),b"/orchard/check").with_protocol(b"HTTP/1.1").with_headers(&headers);
 let mut tx=rules.transaction(req);
 println!("RETURN\tconnection\t{:?}",tx.process_connection());
 println!("RETURN\theaders\t{:?}",tx.process_request_headers());
 println!("KEY\t{:?}",tx.resource_collection_key());
 println!("RETURN\tbody\t{:?}",tx.process_request_body());
 for m in tx.messages(){println!("MSG\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
 } Ok(())
}
