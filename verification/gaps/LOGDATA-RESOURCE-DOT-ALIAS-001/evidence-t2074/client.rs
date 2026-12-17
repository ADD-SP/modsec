use modsec::{Engine,Request,Header};
fn main(){
 let path=std::env::args().nth(1).unwrap();
 let source=std::fs::read_to_string(path).unwrap();
 let rules=match Engine.load(&source){Ok(r)=>{println!("LOAD OK");r},Err(e)=>{println!("LOAD ERR {e:?}");return}};
 for n in 0..3 {
  let headers=[Header{name:b"X-Bucket",value:if n==1 {b"fig".as_slice()}else{b"quince".as_slice()}},Header{name:b"X-Empty",value:b""}];
  let request=Request::with_uri(b"GET",b"/orchard/check").with_headers(&headers).with_protocol(b"HTTP/1.1").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&[]).with_response_body(b"");
  let mut tx=rules.transaction(request);
  println!("TX {n}");
  println!("CONNECTION {:?}",tx.process_connection());
  for p in 1..=5 {
   let r=match p{1=>tx.process_request_headers(),2=>tx.process_request_body(),3=>tx.process_response_headers(),4=>tx.process_response_body(),_=>tx.process_logging()};
   println!("PHASE {p} RETURN {r:?}");
   for m in tx.messages(){println!("MSG {}|{}|{}|{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""),m.tags.join(","));}
  }
 }
}
