use modsec::{Engine,Request,Header,AuditTextContext,AuditSerialContext,AuditTimeProvenance};
fn main() {
 let a:Vec<String>=std::env::args().collect(); let text=std::fs::read_to_string(&a[1]).unwrap(); let rules=Engine.load(&text).unwrap(); println!("LOAD accepted");
 let input=std::fs::read_to_string(&a[2]).unwrap();
 for line in input.lines() {let f:Vec<_>=line.split('\t').collect();
 let ordered=[Header{name:b"X-Fruit",value:b"apple"},Header{name:b"X-Fruit",value:b"pear"},Header{name:b"X-Fruit-Order",value:b"plum"}];
 let ordered_res=[Header{name:b"X-Fruit",value:b"peach"},Header{name:b"X-Fruit",value:b"apricot"},Header{name:b"X-Fruit-Order",value:b"cherry"}];
 let changed=[Header{name:b"X-Fruit",value:b"mango"}];let changed_res=[Header{name:b"X-Fruit",value:b"melon"}];let empty=[];
 let proto=format!("HTTP/{}",f[3]);
 let mut req=Request::with_uri(f[1].as_bytes(),f[2].as_bytes()).with_protocol(proto.as_bytes()).with_response_protocol(f[5].as_bytes()).with_response_status(f[4].parse().unwrap()).with_unique_id(f[0].as_bytes()).with_remote_addr(b"192.0.2.1").with_remote_port(b"1234").with_server_addr(b"192.0.2.2").with_server_port(b"80");
 req=match f[6]{"ordered"=>req.with_headers(&ordered).with_response_headers(&ordered_res),"changed"=>req.with_headers(&changed).with_response_headers(&changed_res),"empty"=>req.with_headers(&empty).with_response_headers(&empty),_=>req};
 let mut tx=rules.transaction(req);
 println!("TX {} request={:?} response={:?} logging={:?}",f[0],tx.process_request_headers(),tx.process_response_headers(),tx.process_logging());
 for m in tx.messages(){println!("MESSAGE {:?}",m.message);}
 let ser=tx.serialize_audit_serial(AuditSerialContext{boundary:"fruitbnd",timestamp:"17/Dec/2026:12:00:00",utc_offset_minutes:0,time_provenance:AuditTimeProvenance::Synthetic});
 match ser{Ok(Some(v))=>{std::fs::write(format!("{}/{}-serial.audit",a[3],f[0]),v).unwrap();println!("SERIAL bytes")},v=>println!("SERIAL {v:?}")}
 let txt=tx.serialize_audit_text(AuditTextContext{transaction_id:f[0],boundary:"fruitbnd",timestamp:"20261217-120000"});
 match txt{Ok(Some(v))=>{std::fs::write(format!("{}/{}-text.audit",a[3],f[0]),v).unwrap();println!("TEXT bytes")},v=>println!("TEXT {v:?}")}
 }
}
