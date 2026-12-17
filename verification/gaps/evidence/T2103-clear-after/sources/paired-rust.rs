use modsec::{Engine,Header,Request,Transaction};
fn hex(s:&str)->String {s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn snap(tx:&Transaction<'_, '_>,n:usize,p:u8,rc:String) {
 println!("SNAP {n} {p} {rc}");
 for m in tx.messages() {
  println!("MSG {} {} {} {}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")),m.tags.iter().map(|s|format!("{},",hex(s))).collect::<String>());
 }
 println!("END");
}
fn main(){
 let path=std::env::args().nth(1).unwrap();
 let rules=match Engine.load_file(path){Ok(r)=>{println!("LOAD OK");r},Err(e)=>{println!("LOAD ERROR {e:?}");return}};
 if std::env::args().nth(2).as_deref()==Some("--seed-empty") {
 let seed=rules.transaction(Request::new("GET"));
 println!("SEED public-bind empty label in quince result={:?}",seed.bind_resource("quince").unwrap().set("label", b"".as_slice()));
 }
 for(n,fruit) in [b"quince".as_slice(),b"fig",b"quince",b"fig",b"pear"].iter().enumerate(){
  let headers=[Header{name:b"Host",value:b"localhost"},Header{name:b"X-Fruit",value:fruit}];
  let response=[Header{name:b"Content-Type",value:b"text/plain"}];
  let request=Request::with_uri(b"GET",b"/orchard/check").with_protocol(b"HTTP/1.1").with_headers(&headers)
   .with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80")
   .with_response_headers(&response).with_response_status(200).with_response_protocol(b"HTTP/1.1");
  let mut tx=rules.transaction(request);
  println!("INPUT {n} GET /orchard/check {}",String::from_utf8_lossy(fruit));
  for p in 0..=5 {
   let rc=match p {0=>tx.process_connection(),1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
   snap(&tx,n,p,format!("{rc:?}"));
  }
 }
}
