use modsec::{Engine, Request, ConfigSource};
fn hex(s: &[u8]) -> String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let root=std::env::args().nth(1).unwrap();
 for name in std::fs::read_to_string(format!("{root}/cases.txt"))?.lines() {
 for mode in ["text","file","include","memory_include","ordered","ordered_pair"] {
 println!("CASE\t{name}\t{mode}");
 let path=std::path::PathBuf::from(format!("{root}/{name}{}",if mode=="include" || mode=="memory_include"{".root"}else{".conf"}));
 let source=std::fs::read_to_string(&path)?;
 let loaded= match mode {
 "text"=> Engine.load(&source).map_err(|e|format!("{e:?}")),
 "file" | "include"=> Engine.load_file(&path).map_err(|e|format!("{e:?}")),
 "memory_include"=>Engine.load_with_source_and_includes(&source,&path).map_err(|e|format!("{e:?}")),
 "ordered_pair"=>{let prefix=std::fs::read_to_string(format!("{root}/prefix.conf"))?;Engine.load_sources(&[ConfigSource::new(format!("{root}/prefix.conf"),&prefix),ConfigSource::new(&path,&source)]).map_err(|e|format!("{e:?}"))},
 _=>Engine.load_sources(&[ConfigSource::new(&path,&source)]).map_err(|e|format!("{e:?}"))
 };
 let rules=match loaded { Ok(r)=>{println!("LOAD\tOK");r},Err(e)=>{println!("LOAD\tERR");println!("ERROR\t{}",hex(e.as_bytes()));continue;}};
 for (i,(method,uri)) in [("PUT","/apricot"),("GET","/apricot"),("PUT","/date"),("PUT","/apricot")].iter().enumerate() {
 println!("TX\t{i}\t{method}\t{uri}");
 let mut t=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80"));
 println!("STAGE\tconnection\t{:?}",t.process_connection());
 for stage in ["request_headers","request_body","response_headers","response_body","logging"] {
 let result=match stage { "request_headers"=>t.process_request_headers(), "request_body"=>t.process_request_body(),"response_headers"=>{t.attach_response_headers(&[])?;t.attach_response_status(200)?;t.attach_response_protocol(b"HTTP/1.1")?;t.process_response_headers()},"response_body"=>t.process_response_body(),_=>t.process_logging()};
 println!("STAGE\t{stage}\t{result:?}");
 for (m,c) in t.messages().iter().zip(t.message_contexts()) {
 let tags=m.tags.iter().map(|s|hex(s.as_bytes())).collect::<Vec<_>>().join(",");
 let (path,line)=c.origin.as_ref().map(|o|(hex(o.path.to_string_lossy().as_bytes()),o.line)).unwrap_or_default();
 println!("MSG\t{stage}\t{}\t{}\t{}\t{tags}\t{}\t{path}\t{line}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()),c.phase);
 }
 }
 }
 }
 }

 Ok(())
}
