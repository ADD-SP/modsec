use modsec::{Request, Header};
fn main() {
 let (rules,_) = enrollment_readback::load_fixed_crs().unwrap();
 let headers = [Header{name:b"User-Agent",value:b"OWASP CRS test agent"},Header{name:b"Host",value:b"localhost"},Header{name:b"Content-Type",value:b"application/x-www-form-urlencoded"},Header{name:b"Accept",value:b"text/xml,application/xml,application/xhtml+xml,text/html;q=0.9,text/plain;q=0.8,image/png,*/*;q=0.5"}];
 let req = Request::with_uri(b"POST",b"/").with_protocol(b"HTTP/1.1").with_headers(&headers).with_request_body(b"test=value").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80");
 let mut tx=rules.transaction(req);
 println!("connection={:?}",tx.process_connection());
 println!("request_headers={:?}",tx.process_request_headers());
 println!("request_body={:?}",tx.process_request_body());
 println!("form={:?} processor={} error={}",tx.request_body_arguments(),tx.request_body_processor(),tx.request_body_error());
 println!("logging={:?}",tx.process_logging());
 for (m,c) in tx.messages().iter().zip(tx.message_contexts()) { println!("message id={} tx={} phase={} text={:?}",m.rule_id,c.transaction_id,c.phase,m.message); }
 println!("expected_no_920420={}", !tx.messages().iter().any(|m|m.rule_id==920420));
 println!("retained_ids={:?}",tx.retained_messages().iter().map(|m|m.rule_id).collect::<Vec<_>>());
}
