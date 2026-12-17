use modsec::{ConfigSource, Engine, Request};
fn hex(s: &[u8]) -> String { s.iter().map(|b| format!("{b:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
 let d=std::env::args().nth(1).ok_or("directory")?;
 for n in std::fs::read_to_string(format!("{d}/cases.txt"))?.lines() {
 for mode in ["text","file","include","ordered","memory_include"] {
 println!("CASE\t{n}\t{mode}");
 let ext=match mode {"include"|"memory_include"=>".root","after_good"=>".goodroot","after_bad"=>".badroot",_=>".conf"};
 let path=std::path::PathBuf::from(format!("{d}/{n}{ext}"));
 let s=std::fs::read_to_string(&path)?;
 let prefix=std::fs::read_to_string(format!("{d}/prefix.conf"))?;
 let loaded=match mode {
 "text"=>Engine.load(&s).map_err(|e|format!("kind={:?}; detail={e:?}",e.kind())),
 "ordered"=>Engine.load_sources(&[ConfigSource::new(format!("{d}/prefix.conf"),&prefix),ConfigSource::new(&path,&s)]).map_err(|e|format!("typed={e:?}")),
 "memory_include"=>Engine.load_with_source_and_includes(&s,&path).map_err(|e|format!("typed={e:?}")),
 _=>Engine.load_file(&path).map_err(|e|format!("typed={e:?}"))
 };
 let rules=match loaded {Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR\nERROR\t{}",hex(e.as_bytes()));continue}};
 for (i,(method,uri)) in [("OPTIONS","/pomelo"),("GET","/pomelo"),("OPTIONS","/elsewhere"),("OPTIONS","/pomelo"),("GET","/guava")].into_iter().enumerate(){
 println!("TX\t{i}\t{method}\t{uri}");
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"15292").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
 println!("CALL\tconnection\t{:?}",tx.process_connection());
 for stage in ["request_headers","request_body","response_headers","response_body","logging"]{
 let result=match stage {"request_headers"=>tx.process_request_headers(),"request_body"=>tx.process_request_body(),"response_headers"=>{tx.attach_response_headers(&[])?;tx.attach_response_status(200)?;tx.attach_response_protocol(b"HTTP/1.1")?;tx.process_response_headers()},"response_body"=>tx.process_response_body(),_=>tx.process_logging()};
 println!("CALL\t{stage}\t{result:?}");
 for(m,c)in tx.messages().iter().zip(tx.message_contexts()){
 let tags=m.tags.iter().map(|t|hex(t.as_bytes())).collect::<Vec<_>>().join(",");
 let (p,l)=c.origin.as_ref().map(|o|(hex(o.path.to_string_lossy().as_bytes()),o.line)).unwrap_or_default();
 println!("MSG\t{stage}\t{}\t{}\t{}\t{}\t{tags}\t{p}\t{l}",m.rule_id,c.phase,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()));
 }
 }
 }
 }
 }
 Ok(())
}
