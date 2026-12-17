use modsec::{Engine,Request};
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let args:Vec<_>=std::env::args().collect();let source=std::fs::read_to_string(&args[1])?;
 let rules=match Engine.load(&source){Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR\t{e:?}");return Ok(())}};
 for line in std::fs::read_to_string(&args[2])?.lines(){
  let (name,uri)=line.split_once('\t').ok_or("invalid tsv")?;
  let mut tx=rules.transaction(Request::with_uri(b"GET",uri.as_bytes()));
  let h=tx.process_request_headers();let b=tx.process_request_body();
  println!("TX\t{name}\t{h:?}\t{b:?}\t{}",tx.messages().len());
  for m in tx.messages(){println!("MSG\t{}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""),m.tags.join("|"));}
 }
 Ok(())
}
