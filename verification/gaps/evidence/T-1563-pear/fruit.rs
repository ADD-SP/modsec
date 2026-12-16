use modsec::{Engine, Request};
fn hex(b: &[u8]) -> String { b.iter().map(|v|format!("{v:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let args:Vec<_>=std::env::args().collect(); let mode=&args[1]; let path=&args[2];
 let bytes=std::fs::read(path)?; let text=std::str::from_utf8(&bytes)?;
 println!("mode={mode}\npath={path}\nconfig_hex={}",hex(&bytes));
 let rules=if mode=="file" { Engine.load_file(path) } else { Engine.load_with_source(text,path) };
 let rules=match rules { Ok(r)=>{println!("load=accept");r},Err(e)=>{println!("load=reject\nerror={e:?}");return Ok(())} };
 for (n,method) in [b"GET".as_slice(),b"POST",b"GET"].into_iter().enumerate() {
  let mut tx=rules.transaction(Request::with_uri(method,b"/fruit"));
  let result=tx.process_request_headers();
  println!("tx={n} method={} headers={result:?} messages={}",std::str::from_utf8(method)?,tx.messages().len());
  for (i,m) in tx.messages().iter().enumerate() {println!("message={i} id={} msg_hex={} data_hex={}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));}
 }
 Ok(())
}
