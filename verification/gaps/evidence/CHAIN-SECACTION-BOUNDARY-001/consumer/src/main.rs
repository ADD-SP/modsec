use modsec::{Engine, Header, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let args: Vec<_> = env::args().collect();
 let mode=&args[1]; let path=&args[2];
 println!("mode={mode} path={path}");
 let loaded=if mode=="file" { Engine.load_file(path).map_err(|e|format!("{e:?}")) } else { Engine.load(&fs::read_to_string(path)?).map_err(|e|format!("{e:?}")) };
 let rules=match loaded { Ok(r)=>r,Err(e)=> { println!("load=rejected error={e}"); return Ok(()); } };
 println!("load=accepted");
 for r in rules.enrolled_rules() { println!("group {r:?}"); }
 let methods=["PATCH","PATCH","GET","PATCH","PATCH","PATCH"];
 let fruits=["pear","plum","pear","pear","pear","pear"];
 let children=["QUINCE","QUINCE","QUINCE","plum","QUINCE","QUINCE"];
 let uris=["/fruit?fruit=pear","/fruit?fruit=pear","/fruit?fruit=pear","/fruit?fruit=pear","/fruit?fruit=plum","/fruit?fruit=pear"];
 for i in 0..6 {
  println!("tx={i} method={} fruit={} child={} uri={}",methods[i],fruits[i],children[i],uris[i]);
  let hs=[Header{name:b"Host",value:b"localhost"},Header{name:b"X-Fruit1",value:fruits[i].as_bytes()},Header{name:b"X-Child",value:children[i].as_bytes()}];
  let req=Request::with_uri(methods[i].as_bytes(),uris[i].as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_headers(&hs);
  let mut tx=rules.transaction(req);
  println!(" phase1={:?}",tx.process_request_headers());
  println!(" snapshot=phase1 count={}",tx.messages().len());
  for m in tx.messages() { println!(" message id={} msg=[{}] data=[{}]",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or("")); }
  for k in ["a","b","c"] {println!(" txvar {k}={:?}",tx.tx_get(k)?.map(String::from_utf8_lossy));}
  println!(" phase2={:?}",tx.process_request_body());
  println!(" snapshot=phase2 count={}",tx.messages().len());
  for m in tx.messages() { println!(" message id={} msg=[{}] data=[{}]",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or("")); }
 }
 Ok(())
}
