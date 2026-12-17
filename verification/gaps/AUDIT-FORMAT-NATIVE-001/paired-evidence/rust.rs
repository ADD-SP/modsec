use modsec::{AuditSerialContext,AuditTimeProvenance,Engine,Header,Request};
fn main(){
 let args:Vec<_>=std::env::args().collect();let text=std::fs::read_to_string(&args[1]).unwrap();
 let rules=match Engine.load(&text){Ok(r)=>{println!("load=accepted");r},Err(e)=>{println!("load=rejected {e:?}");return}};
 let inputs=std::fs::read_to_string(&args[2]).unwrap();
 for row in inputs.lines(){let (id,fruit)=row.split_once('\t').unwrap();println!("tx={id} fruit={fruit}");
 let headers=[Header{name:b"Host",value:b"basket.invalid"},Header{name:b"X-Harvest",value:fruit.as_bytes()}];
 let response=[Header{name:b"Content-Type",value:b"text/plain"}];
 let request=Request::with_uri(b"OPTIONS",b"/basket/apricot?slot=9").with_protocol(b"HTTP/1.1").with_headers(&headers).with_remote_addr(b"198.51.100.41").with_remote_port(b"7241").with_server_addr(b"198.51.100.42").with_server_port(b"8087").with_unique_id(id.as_bytes());
 let mut tx=rules.transaction(request);
 macro_rules! phase {($label:expr,$call:expr)=>{{let ret=$call;println!("{} return={ret:?} messages={:?}",$label,tx.messages());}}}
 phase!("connection",tx.process_connection());phase!("p1",tx.process_request_headers());phase!("p2",tx.process_request_body());
 tx.attach_response_headers(&response).unwrap();tx.attach_response_status(202).unwrap();tx.attach_response_protocol(b"HTTP/1.1").unwrap();
 phase!("p3",tx.process_response_headers());phase!("p4",tx.process_response_body());phase!("p5",tx.process_logging());
 let ctx=AuditSerialContext{boundary:"fruitbnd",timestamp:"17/Dec/2026:12:00:00",utc_offset_minutes:0,time_provenance:AuditTimeProvenance::Synthetic};
 match tx.serialize_audit_serial(ctx){Ok(Some(bytes))=>{std::fs::write(format!("{}/{}.serial",args[3],id),bytes).unwrap();println!("serial=some")},other=>println!("serial={other:?}")}
 }
}
