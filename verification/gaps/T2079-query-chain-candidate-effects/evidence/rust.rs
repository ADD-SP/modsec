use modsec::{Engine,Request};
use std::{error::Error,fs};
fn main()->Result<(),Box<dyn Error>> {
 let root=std::env::args().nth(1).ok_or("fixture root required")?;
 let mut current=String::new();let mut rules=None;
 for line in fs::read_to_string(format!("{root}/inputs.tsv"))?.lines(){
  let f:Vec<_>=line.split('\t').collect();let(name,index,uri)=(f[0],f[1],f[2]);
  if current!=name{rules=Some(Engine.load(&fs::read_to_string(format!("{root}/fixtures/{name}.conf"))?)?);println!("LOAD\t{name}\tOK");current=name.into();}
  let mut tx=rules.as_ref().ok_or("no rules")?.transaction(Request::with_uri(b"GET",uri.as_bytes()).with_protocol(b"HTTP/1.1"));
  println!("TX\t{name}\t{index}\t{uri}");
  println!("RETURN\tconnection\t{:?}",tx.process_connection()?);
  println!("RETURN\theaders\t{:?}",tx.process_request_headers()?);
  for m in tx.messages(){println!("HEADER_MSG\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
  println!("RETURN\tbody\t{:?}",tx.process_request_body()?);
  for m in tx.messages(){println!("RETAINED_MSG\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
  for key in ["hits","children","labels","childlabel","1"]{println!("TXGET\t{key}\t{}",tx.tx_get(key)?.map(|v|String::from_utf8_lossy(v).into_owned()).unwrap_or("<absent>".into()));}
 }
 Ok(())
}
