use modsec::{Engine, Header, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let path=std::env::args().nth(1).ok_or("fixture path missing")?;
 let text=std::fs::read_to_string(path)?;
 let rules=Engine.load(&text)?; println!("load=accepted");
 for location in ["body", "query"] { for payload in ["fruit=pear:color=green", "fruit=plum:color=blue"] {
  let uri=if location=="query" {format!("/labels?{payload}")} else {"/labels".to_string()};
  let body=if location=="body" {payload.as_bytes()} else {b""};
  let length=body.len().to_string();
  let headers=[Header{name:b"Host",value:b"labels.invalid"}, Header{name:b"Content-Type",value:b"application/x-www-form-urlencoded"},Header{name:b"Content-Length",value:length.as_bytes()}];
  let mut tx=rules.transaction(Request::with_uri(b"POST",uri.as_bytes()).with_headers(&headers).with_request_body(body));
  let headers=tx.process_request_headers()?; let body=tx.process_request_body()?;
  print!("location={location} payload={payload} headers={headers:?} body={body:?} labels=");
  for m in tx.messages() {print!("[{}]",m.message.as_deref().unwrap_or("<none>"));} println!();
 }} Ok(())
}
