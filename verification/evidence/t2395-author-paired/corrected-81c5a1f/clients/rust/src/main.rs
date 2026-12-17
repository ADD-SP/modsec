use modsec::{Engine,Request,Header,AuditSerialContext,AuditTimeProvenance};
use std::{fs,error::Error};
fn main()->Result<(),Box<dyn Error>>{
 let root=std::env::args().nth(1).ok_or("root missing")?; let out=std::env::args().nth(2).ok_or("output missing")?;
 for row in fs::read_to_string(format!("{root}/inputs/cases.tsv"))?.lines(){let f:Vec<_>=row.split('\t').collect();let name=f[0];let config=fs::read_to_string(f[1])?;
 let rules=match Engine.load(&config){Ok(r)=>{println!("{name} load accepted");r},Err(e)=>{println!("{name} load rejected {e:?}");continue}};
 for i in 0..if name=="both"{2}else{1}{let id=format!("{name}-{i}");let c=fs::read(format!("{root}/inputs/{}",if f[2]=="empty"||i==1{"empty.txt"}else{"request.txt"}))?;let e=fs::read(format!("{root}/inputs/{}",if f[2]=="empty"||i==1{"empty.txt"}else{"response.txt"}))?;
 let headers=[Header{name:b"Content-Type",value:b"text/plain"}];let mut req=Request::with_uri(b"POST",b"/fruit").with_protocol(b"HTTP/1.1").with_headers(&headers).with_response_headers(&headers).with_response_status(200).with_response_protocol(b"HTTP/1.1").with_unique_id(id.as_bytes()).with_remote_addr(b"192.0.2.1").with_remote_port(b"1234").with_server_addr(b"192.0.2.2").with_server_port(b"80");if f[2]!="absent"{req=req.with_request_body(&c).with_response_body(&e);}
 let mut tx=rules.transaction(req);
 println!("{id} phase1 {:?}",tx.process_request_headers());println!("{id} phase2 {:?}",tx.process_request_body());println!("{id} phase3 {:?}",tx.process_response_headers());println!("{id} phase4 {:?}",tx.process_response_body());println!("{id} logging {:?}",tx.process_logging());
 for m in tx.messages(){println!("{id} message {:?} {:?}",m.rule_id,m.message);}
 let receipt=tx.serialize_audit_serial(AuditSerialContext{boundary:"fruitbnd",timestamp:"17/Dec/2026:12:00:00",utc_offset_minutes:0,time_provenance:AuditTimeProvenance::Synthetic});
 match receipt{Ok(Some(b))=>{println!("{id} serial bytes {}",b.len());fs::write(format!("{out}/{id}.serial"),b)?;},other=>println!("{id} serial {other:?}")};
 }
 }Ok(())
}
