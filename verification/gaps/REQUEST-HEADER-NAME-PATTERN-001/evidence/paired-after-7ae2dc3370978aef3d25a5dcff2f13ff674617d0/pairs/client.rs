use modsec::{Engine,Header,Request};
fn main()->Result<(),Box<dyn std::error::Error>> {
 let root=std::env::args().nth(1).ok_or("root")?;
 let rules=Engine.load(&std::fs::read_to_string(format!("{root}/rules.conf"))?)?;
 println!("LOAD accepted");
 let input=std::fs::read_to_string(format!("{root}/inputs.tsv"))?;
 for line in input.lines(){
  let(label,fields)=line.split_once('\t').ok_or("row")?;
  let pairs:Vec<_>=if fields=="-"{vec![]}else{fields.split(';').map(|x|x.split_once('=').ok_or("header")).collect::<Result<_,_>>()?};
  let h:Vec<_>=pairs.iter().map(|(n,v)|Header{name:n.as_bytes(),value:v.as_bytes()}).collect();
  let request=Request::with_uri(b"GET",b"/fruit-conformance").with_protocol(b"HTTP/1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"1234").with_server_addr(b"127.0.0.1").with_server_port(b"80");
  let mut tx=rules.transaction(request);
  println!("CASE {label}");
  println!("PHASE connection {:?}",tx.process_connection()?);
  println!("PHASE 1 {:?}",tx.process_request_headers()?);
  for m in tx.messages(){println!("MSG {} {} | {}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""))}
  println!("READ trace {}",String::from_utf8_lossy(tx.tx_get("trace")?.unwrap_or(b"")));
 }
 Ok(())
}
