use modsec::{AuditTextContext, Engine, Header, Request};
use std::{collections::BTreeMap, fs};
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let mut rules = BTreeMap::new();
    for parts in ["AZ"] {
        let text = fs::read_to_string(format!("{p}/fixtures/{parts}.conf")).unwrap();
        match Engine.load(&text) {
            Ok(r) => { eprintln!("load {parts} accepted"); rules.insert(parts, r); }
            Err(e) => eprintln!("load {parts} rejected {e:?}"),
        }
    }
    for line in fs::read_to_string(format!("{p}/fixtures/cases.tsv")).unwrap().lines() {
        let f: Vec<_> = line.split('\t').collect();
        let (id, parts) = (f[0], f[1]);
        if parts != "AZ" { continue; }
        let Some(rules) = rules.get(parts) else { eprintln!("tx={id} no_rules"); continue; };
        let uri = format!("/fruit/{id}");
        let headers = [Header {name: b"Host", value: b"basket.invalid"}, Header {name: b"Content-Type", value: b"text/plain"}];
        let response_headers = [Header {name: b"Content-Type", value: b"text/plain"}];
        let req = (f[2] != "-").then(|| fs::read(format!("{p}/fixtures/{}", f[2])).unwrap());
        let res = (f[3] != "-").then(|| fs::read(format!("{p}/fixtures/{}", f[3])).unwrap());
        let request = Request::with_uri(b"POST", uri.as_bytes()).with_protocol(b"1.1")
            .with_headers(&headers).with_remote_addr(b"192.0.2.31").with_remote_port(b"6131")
            .with_server_addr(b"192.0.2.32").with_server_port(b"8081");
        let mut tx = rules.transaction(request);
        eprintln!("tx={id} before={:?}", tx.serialize_audit_json(AuditTextContext {transaction_id:id,boundary:"unused",timestamp:"20261217-120000"}));
        eprintln!("tx={id} p1={:?}",tx.process_request_headers().unwrap());
        if let Some(body) = &req { eprintln!("tx={id} append_request={:?}",tx.set_request_body(body).unwrap()); }
        eprintln!("tx={id} p2={:?}",tx.process_request_body().unwrap());
        tx.attach_response_headers(&response_headers).unwrap();
        tx.attach_response_status(202).unwrap();
        tx.attach_response_protocol(b"HTTP/1.1").unwrap();
        eprintln!("tx={id} p3={:?}",tx.process_response_headers().unwrap());
        if let Some(body) = &res { eprintln!("tx={id} append_response={:?}",tx.attach_response_body(body).unwrap()); }
        eprintln!("tx={id} p4={:?}",tx.process_response_body().unwrap());
        eprintln!("tx={id} p5={:?}",tx.process_logging().unwrap());
        match tx.serialize_audit_json(AuditTextContext {transaction_id:id,boundary:"unused",timestamp:"20261217-120000"}) {
            Ok(Some(bytes)) => {print!("{}",String::from_utf8(bytes).unwrap());eprintln!("tx={id} serialized");}
            result => eprintln!("tx={id} serialize={result:?}"),
        }
    }
}
