use modsec::{Engine,Header,Request,Transaction};
use std::{fs,error::Error};
fn hex(v:&[u8])->String{v.iter().map(|b|format!("{b:02x}")).collect()}
fn dump(t:&Transaction<'_, '_>, stage:&str){
    println!("HOST {stage} typed={:?}",t.response_headers_count());
    println!("META {stage} status={:?} protocol={:?}",t.response_status(),t.response_protocol());
    if let Some(v)=t.readback(b"RESPONSE_HEADERS").unwrap(){for x in v {println!("ENTRY {stage} {} {}",hex(x.key.unwrap_or_default()),hex(&x.bytes));}}
    for s in [b"RESPONSE_HEADERS".as_slice(),b"RESPONSE_HEADERS:X-Fruit",b"RESPONSE_HEADERS:X-Plum",b"RESPONSE_HEADERS_NAMES",b"RESPONSE_HEADERS_COUNT",b"response_headers_count",b"RESPONSE_HEADERS_COUNT:X-Fruit",b"&RESPONSE_HEADERS",b"FRUIT_UNKNOWN"] {
        println!("READ {} {:?}",String::from_utf8_lossy(s),t.readback(s));
    }
}
fn main()->Result<(),Box<dyn Error>> {
 let rules=Engine.load(&fs::read_to_string("rules.conf")?)?;
 println!("SCALAR_LOAD {:?}",Engine.load(&fs::read_to_string("scalar.conf")?));
 let hs=fs::read_to_string("headers.tsv")?;
 for c in fs::read_to_string("inputs.tsv")?.lines() {
  println!("CASE {c}");
  let headers:Vec<_>=hs.lines().filter_map(|row|{let mut s=row.splitn(3,'\t');let case=s.next()?;let name=s.next()?;let value=s.next()?;(case==c).then_some(Header{name:name.as_bytes(),value:value.as_bytes()})}).collect();
  let direct=rules.transaction(Request::new("GET").with_response_headers(&headers));
  dump(&direct,"direct");
  let mut t=rules.transaction(Request::with_uri(b"GET",b"/fruit"));
  dump(&t,"new");
  println!("P1 {:?}",t.process_request_headers());
  println!("P2 {:?}",t.process_request_body());
  if !matches!(c,"absent"|"fresh"){t.attach_response_headers(&headers)?;}
  t.attach_response_status(200)?; t.attach_response_protocol(b"HTTP/1.1")?;
  dump(&t,"attached");
  if !headers.is_empty(){println!("BORROWED {}",t.response_headers().unwrap().as_ptr()==headers.as_ptr());}
  println!("P3 {:?}",t.process_response_headers());dump(&t,"p3");
  println!("P4 {:?}",t.process_response_body());dump(&t,"p4");
  println!("P5 {:?}",t.process_logging());dump(&t,"p5");
  for m in t.messages(){println!("MESSAGE {}",m.message.as_deref().unwrap_or(""));}
 }
 Ok(())
}
