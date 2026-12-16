use modsec::{Engine, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let p = std::env::args().nth(1).ok_or("fixture missing")?;
 match Engine.load(&std::fs::read_to_string(&p)?) {
  Err(e)=> println!("LOAD rejected KIND {:?} ERROR {}",e.kind(),e),
  Ok(r)=> { println!("LOAD accepted");
   for uri in [b"/miss".as_slice(), b"/hit"] {
    let mut t=r.transaction(Request::with_uri(b"GET",uri));
    println!("URI {} P1 {:?}",String::from_utf8_lossy(uri),t.process_request_headers());
    for m in t.messages(){println!("LOG {} MSG {:?} DATA {:?}",m.rule_id,m.message,m.logdata); for tag in &m.tags { println!("TAG {}",tag); }}
    for k in ["label","after"] {println!("TX {} {:?}",k,t.tx_get(k)?.map(String::from_utf8_lossy));}
   }
  }
 }; Ok(())
}
