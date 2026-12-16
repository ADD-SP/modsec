use modsec::{Engine,Header,Request};
fn hex(b:&[u8])->String{b.iter().map(|x|format!("{x:02x}")).collect()}
fn main()->Result<(),Box<dyn std::error::Error>>{
for line in std::fs::read_to_string(std::env::args().nth(1).ok_or("manifest")?)?.lines(){
 let (path,hit)=line.split_once('|').ok_or("manifest line")?;
 let r=match Engine.load_file(path){Ok(r)=>{println!("LOAD\t{path}\tOK");r},Err(e)=>{println!("LOAD\t{path}\tERR\nERROR\t{}",hex(e.to_string().as_bytes()));continue;}};
 for id in [98103,97603,99999]{
 println!("LABEL\t{path}\t{id}\t{:?}",r.rule_label(id));
 if let modsec::RuleLabelLookup::Rule(label)=r.rule_label(id){
  println!("STATIC\t{path}\t{id}\t{}\t{}",hex(label.message.unwrap_or("").as_bytes()),hex(label.logdata.unwrap_or("").as_bytes()));
  for(k,tag)in label.tags.iter().enumerate(){println!("STATIC_TAG\t{path}\t{id}\t{k}\t{}",hex(tag.as_bytes()));}
 }
}
 let h=[Header{name:b"Host",value:b"orchard.invalid"}];let rh=[Header{name:b"Content-Type",value:b"text/plain"}];
 for(n,method)in [hit,"POST",hit,"GET"].iter().enumerate(){
 let req=Request::with_uri(method.as_bytes(),b"/orchard-check").with_protocol(b"HTTP/1.1").with_headers(&h).with_remote_addr(b"127.0.0.1").with_remote_port(b"1234").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_request_body(b"").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&rh).with_response_body(b"");
 let mut t=r.transaction(req);
 for stage in ["connection","headers","body","response_headers","response_body","logging"]{
 let out=match stage{"connection"=>t.process_connection(),"headers"=>t.process_request_headers(),"body"=>t.process_request_body(),"response_headers"=>t.process_response_headers(),"response_body"=>t.process_response_body(),_=>t.process_logging()};
 println!("PHASE\t{path}\t{n}\t{stage}\t{out:?}");
 for(j,m)in t.messages().iter().enumerate(){
 if stage=="headers" && [97603,98103].contains(&m.rule_id) {
  if let modsec::RuleLabelLookup::Rule(label)=r.rule_label(m.rule_id){
   println!("READBACK\t{path}\t{n}\t{}\t{}\t{}",m.rule_id,label.message==m.message.as_deref(),label.tags==m.tags.as_slice());
  }
 }
 println!("MSG\t{path}\t{n}\t{stage}\t{j}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));
 for(k,tag)in m.tags.iter().enumerate(){println!("TAG\t{path}\t{n}\t{stage}\t{j}\t{k}\t{}",hex(tag.as_bytes()));}
 }
 }
 }
}Ok(())}

