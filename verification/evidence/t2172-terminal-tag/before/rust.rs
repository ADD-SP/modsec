use modsec::{ConfigSource,Engine,Request};
fn hex(s:&str)->String{s.bytes().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn std::error::Error>>{
 for d in std::fs::read_to_string(std::env::args().nth(1).unwrap())?.lines(){
 let p=std::path::Path::new(d);let a=std::fs::read_to_string(p.join("apple.conf"))?;let b=std::fs::read_to_string(p.join("pear.conf"))?;
 for mode in ["direct","include","memory-include","ordered"]{
 println!("CASE\t{d}\t{mode}");
 let a_ordered=a.replace("Include pear.conf","");
 let units=[ConfigSource::new(p.join("apple.conf"),&a_ordered),ConfigSource::new(p.join("pear.conf"),&b)];
 let result=match mode{
 "direct"=>Engine.load_file(p.join("pear.conf")),
 "include"=>Engine.load_file(p.join("apple.conf")),
 "memory-include"=>Engine.load_with_source_and_includes(&a,p.join("apple.conf")),
 _=>Engine.load_sources(&units)};
 let rules=match result{Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR\nERROR\t{}",hex(&e.to_string()));continue}};
 let mut tx=rules.transaction(Request::with_uri(b"GET",b"/fruit").with_protocol(b"HTTP/1.1"));
 println!("HEADERS_RETURN\t{:?}",tx.process_request_headers());println!("COUNT\t{}",tx.messages().len());
 for(j,m)in tx.messages().iter().enumerate(){println!("MSG\t{j}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("")),hex(m.logdata.as_deref().unwrap_or("")));for(k,t)in m.tags.iter().enumerate(){println!("TAG\t{j}\t{k}\t{}",hex(t));}}
 }
 }Ok(())
}
