use modsec::{Engine, Header, Request};
use std::{env, fs};
fn snap(t:&modsec::Transaction<'_, '_>,label:&str,call:usize){
 println!("snapshot={label}:{call} tx={} messages={}",t.observer_transaction_id(),t.messages().len());
 for(i,(m,c))in t.messages().iter().zip(t.message_contexts()).enumerate(){
 println!("record={label}:{call}:{i} associated={} phase={} id={} message={m:?} context={c:?} reason={:?}",c.transaction_id==t.observer_transaction_id(),c.phase,m.rule_id,t.message_match_reason(i));
 }
 println!("out_of_range_reason={:?}",t.message_match_reason(t.messages().len()));
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a:Vec<_>=env::args().collect();
 let rules=match Engine.load_file(&a[1]){Ok(r)=>{println!("load=accepted");r},Err(e)=>{println!("load=rejected error={e:?} display={e}");return Ok(())}};
 for line in fs::read_to_string(&a[2])?.lines(){
 let f:Vec<_>=line.split('\t').collect();let n:usize=f[1].parse()?;
 let h:Vec<_>=f[2..].iter().map(|s|{let(k,v)=s.split_once('=').unwrap();Header{name:k.as_bytes(),value:v.as_bytes()}}).collect();
 let mut t=rules.transaction(Request::with_uri(b"GET",b"/label").with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"1971").with_server_addr(b"127.0.0.1").with_server_port(b"80").with_headers(&h).with_response_status(200).with_response_protocol(b"HTTP/1.1"));
 println!("case={} input={line:?}",f[0]);snap(&t,f[0],0);
 println!("connection={:?}",t.process_connection());
 println!("p1={:?}",t.process_request_headers());snap(&t,f[0],1);
 println!("p2={:?}",t.process_request_body());snap(&t,f[0],2);
 println!("p3={:?}",t.process_response_headers());snap(&t,f[0],3);
 println!("p4={:?}",t.process_response_body());snap(&t,f[0],4);
 for k in 0..=n {let r=if k<n{t.evaluate_logging()}else{t.process_logging()};println!("p5={r:?}");snap(&t,f[0],5+k);}
 }Ok(())
}
