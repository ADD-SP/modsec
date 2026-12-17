use modsec::{Engine,Request,Severity};
fn level(s:Option<&Severity>)->String {
 match s {None=>"absent".into(),Some(s)=>match s {
 Severity::Emergency=>0,Severity::Alert=>1,Severity::Critical=>2,Severity::Error=>3,
 Severity::Warning=>4,Severity::Notice=>5,Severity::Info=>6,Severity::Debug=>7,
 Severity::Numeric(n)=>*n}.to_string()}
}
fn main()->Result<(),Box<dyn std::error::Error>> {
 let s=std::fs::read_to_string(std::env::args().nth(1).ok_or("path")?)?;
 let rules=match Engine.load(&s) {Ok(r)=>r,Err(e)=>{println!("load|error\ndiagnostic|{e}");return Ok(())}};
 println!("load|ok");
 for method in ["PATCH","GET","PATCH"] {
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),b"/quince"));
 let h=tx.process_request_headers(); let b=tx.process_request_body();
 println!("tx|{method}|headers={h:?}|body={b:?}");
 for (i,(m,c)) in tx.messages().iter().zip(tx.message_contexts()).enumerate() {
 println!("action_severity|{i}|{}",level(m.severity.as_ref()));
 println!("message|{i}|{}|{}|{}|{}|{}",m.rule_id,c.phase,level(Some(&m.message_severity())),m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));
 }
 } Ok(())
}
