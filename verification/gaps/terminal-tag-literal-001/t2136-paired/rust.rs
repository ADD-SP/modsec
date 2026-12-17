use modsec::{Engine,Header,Request};
fn hx(s:&str)->String{s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main(){
 for path in std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap().lines(){
  println!("FILE\t{path}");
  let s=std::fs::read_to_string(path).unwrap();
  let r=match if std::env::args().nth(2).as_deref()==Some("file") { Engine.load_file(path).map_err(|e|e.to_string()) } else { Engine.load(&s).map_err(|e|e.to_string()) }{Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR\nERROR\t{}",hx(&e.to_string()));continue;}};
  for (n,method) in ["OPTIONS","GET","OPTIONS","POST"].iter().enumerate(){
   println!("TX\t{n}\t{method}");
   let h=[Header{name:b"Host",value:b"pear.invalid"}];let rh=[Header{name:b"Content-Type",value:b"text/plain"}];
   let mut t=r.transaction(Request::with_uri(method.as_bytes(),b"/pear").with_protocol(b"HTTP/1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"2083").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&rh));
   for stage in 0..6{
    let v=match stage{0=>t.process_connection(),1=>t.process_request_headers(),2=>t.process_request_body(),3=>t.process_response_headers(),4=>t.process_response_body(),_=>t.process_logging()};
    println!("RETURN\t{stage}\t{v:?}");
    println!("COUNT\t{stage}\t{}",t.messages().len());
    for (j,m) in t.messages().iter().enumerate(){println!("MSG\t{stage}\t{j}\t{}\t{}\t{}",m.rule_id,hx(m.message.as_deref().unwrap_or("")),hx(m.logdata.as_deref().unwrap_or("")));if let Some(o)=r.rule_origin(m.rule_id){println!("ORIGIN\t{stage}\t{j}\t{}\t{}",hx(&o.path().display().to_string()),o.line());}for (k,tag) in m.tags.iter().enumerate(){println!("TAG\t{stage}\t{j}\t{k}\t{}",hx(tag));}}
   }
  }
 }
}

