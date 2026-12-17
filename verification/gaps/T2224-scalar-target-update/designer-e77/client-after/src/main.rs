use modsec::{Engine,Request};
fn hex(s:&str)->String {s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn std::error::Error>> {
 let a:Vec<String>=std::env::args().collect();
 let source=std::fs::read_to_string(&a[1])?;
 let rules=match Engine.load(&source) {Ok(r)=>{println!("LOAD\taccept");r},Err(e)=>{println!("LOAD\treject\t{}",hex(&e.to_string()));return Ok(())}};
 for line in std::fs::read_to_string(&a[2])?.lines() {
 let (id,uri)=line.split_once('\t').ok_or("input")?;
 let mut tx=rules.transaction(Request::with_uri(b"POST",uri.as_bytes()).with_protocol(b"1.1"));
 let p1=tx.process_request_headers();let p2=tx.process_request_body();
 println!("PHASE\t{id}\t{p1:?}\t{p2:?}");
 for m in tx.messages(){println!("MSG\t{id}\t{}\t{}\t{}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")),hex(&m.tags.join("|")),hex(m.version.as_deref().unwrap_or("")),hex(m.revision.as_deref().unwrap_or("")));}
 }
 Ok(())
}
