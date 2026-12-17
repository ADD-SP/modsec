use modsec::{Engine, Header, Request};
use std::{env, fs};
fn hex(s: &str) -> String { s.bytes().map(|b| format!("{b:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let root = env::args().nth(1).ok_or("root missing")?;
 let inputs=fs::read_to_string(format!("{root}/inputs.tsv"))?;
 for case in fs::read_to_string(format!("{root}/cases.txt"))?.lines() {
  let source=fs::read_to_string(format!("{root}/rules/{case}.conf"))?;
  let rules=match Engine.load(&source) { Ok(r)=>{println!("{case}|-|load|ok");r}, Err(e)=>{println!("{case}|-|load|error|{e:?}");continue} };
  for line in inputs.lines() {
   let f:Vec<_>=line.split('\t').collect(); let name=f[0];
   let headers=[Header { name:f[3].as_bytes(), value:f[4].as_bytes() }];
   let mut tx=rules.transaction(Request::with_uri(f[1].as_bytes(),f[2].as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&headers));
   let mut seen=0;
   for stage in 0..6 {
    let result=match stage {0=>tx.process_connection(),1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
    println!("{case}|{name}|{stage}|return|{result:?}");
    for m in &tx.messages()[seen..] { println!("{case}|{name}|{stage}|message|{}|{}|{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or(""))); }
    seen=tx.messages().len();
   }
  }
 }
 Ok(())
}
