//! Candidate adapter source; build against an authorized engine checkout with `build-candidate.sh`.
use modsec::{Engine, compile::ir::Phase, input::{Header, RequestInput, ResponseInput, TransactionInput}, source::SourceId};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn bytes(v: Option<&Value>, default: &[u8]) -> Vec<u8> {
    match v {
        None | Some(Value::Null) => default.to_vec(),
        Some(Value::String(s)) => s.as_bytes().to_vec(),
        Some(Value::Array(a)) => a.iter().map(|x| x.as_u64().filter(|n| *n <= 255).unwrap_or(0) as u8).collect(),
        _ => default.to_vec(),
    }
}
fn headers(v: Option<&Value>) -> Vec<Header<'static>> {
    v.and_then(Value::as_array).into_iter().flatten().filter_map(|p| {
        let a=p.as_array()?; Some(Header::owned(bytes(a.first(), b""), bytes(a.get(1), b"")))
    }).collect()
}
fn run(v: &Value) -> Value {
    // The current public API has no host-address or clock inputs.
    // Refuse such cases instead of silently comparing a different scenario.
    if let Some(txs) = v.get("transactions").and_then(Value::as_array) {
        for (i, tx) in txs.iter().enumerate() {
            for (key, default) in [("client_ip", "127.0.0.1"), ("server_ip", "127.0.0.1")] {
                if tx.get(key).is_some_and(|x| bytes(Some(x), default.as_bytes()) != default.as_bytes()) {
                    return json!({"error":format!("candidate API cannot represent transaction {i}.{key}")});
                }
            }
            for key in ["client_port", "server_port"] {
                if tx.get(key).and_then(Value::as_u64).is_some_and(|n| n != if key == "client_port" {12345} else {80}) {
                    return json!({"error":format!("candidate API cannot represent transaction {i}.{key}")});
                }
            }
            if tx.get("wait_ms").and_then(Value::as_u64).is_some_and(|n| n != 0) {
                return json!({"error":format!("candidate API cannot represent transaction {i}.wait_ms")});
            }
            if tx.get("status").and_then(Value::as_u64).is_some_and(|n| n > u16::MAX as u64) {
                return json!({"error":format!("transaction {i}.status exceeds candidate API range")});
            }
        }
    }
    let rules = bytes(v.get("rules"), b"");
    let engine = match Engine::compile_source(1 as SourceId, &rules) {
        Ok(e) => e,
        Err(e) => return json!({"engine":"modsec-candidate","version":"unknown","accepted":false,"load_result":-1,"rejection_reason":e.to_string(),"transactions":[]}),
    };
    let mut outcomes=Vec::new();
    for (i,tx) in v["transactions"].as_array().into_iter().flatten().enumerate() {
        let method=bytes(tx.get("method"),b"GET"); let uri=bytes(tx.get("uri"),b"/");
        let reqbody:Vec<u8>=tx.get("request_body").and_then(Value::as_array).into_iter().flatten().flat_map(|x|bytes(Some(x),b"")).collect();
        let resbody:Vec<u8>=tx.get("response_body").and_then(Value::as_array).into_iter().flatten().flat_map(|x|bytes(Some(x),b"")).collect();
        let input=TransactionInput {
            request: RequestInput { method:method.into(), uri:uri.into(), protocol:bytes(tx.get("version"),b"1.1").into(), headers:headers(tx.get("request_headers")), body:reqbody.into() },
            response: ResponseInput { status:tx.get("status").and_then(Value::as_u64).and_then(|n|u16::try_from(n).ok()), protocol:bytes(tx.get("protocol"),b"HTTP/1.1").into(), headers:headers(tx.get("response_headers")), body:resbody.into() },
        };
        let mut t=engine.transaction(&input); let mut returns=Vec::new(); let mut error=None;
        let probes: Vec<String> = v.get("probes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let mut samples=Vec::new();
        for (index,phase) in [Phase::Connection,Phase::Uri,Phase::RequestHeaders,Phase::RequestBody,Phase::ResponseHeaders,Phase::ResponseBody,Phase::Logging].into_iter().enumerate() {
            match t.process_phase(phase) { Ok(())=>returns.push(1), Err(e)=>{error=Some(e.to_string());returns.push(-1);break;} }
            if [0,1,2,3,4,5].contains(&index) {
                let state=t.state();
                let mut sample=serde_json::Map::new();
                for probe in &probes {
                    let key=probe.strip_prefix("TX:").unwrap_or("").as_bytes();
                    let value=state.tx.get(key).map(|x|json!([String::from_utf8_lossy(x)])).unwrap_or_else(||json!([]));
                    sample.insert(probe.clone(),value);
                }
                samples.push(Value::Object(sample));
            }
        }
        let state=t.state();
        let logs:Vec<_>=state.logs.iter().map(|l|json!({"rule":l.rule,"message":String::from_utf8_lossy(&l.message)})).collect();
        let intervention=match t.intervention() {Some(modsec::runtime::Intervention::Deny(s))=>json!({"kind":"deny","status":s}),Some(modsec::runtime::Intervention::Redirect(u))=>json!({"kind":"redirect","url":String::from_utf8_lossy(u)}),None=>Value::Null};
        let mut outcome=json!({"index":i,"returns":returns,"intervention":intervention,"logs":logs,"probes":samples});
        if let Some(message)=error { outcome["error"]=json!(message); }
        outcomes.push(outcome);
    }
    json!({"engine":"modsec-candidate","version":"0.1","accepted":true,"load_result":0,"rejection_reason":"","transactions":outcomes})
}
fn main(){let stdin=io::stdin();let mut out=io::BufWriter::new(io::stdout().lock());for line in stdin.lock().lines(){let v=match line {Ok(s)=>serde_json::from_str::<Value>(&s).unwrap_or(Value::Null),Err(_)=>Value::Null};let r=std::panic::catch_unwind(||run(&v)).unwrap_or_else(|_|json!({"error":"candidate adapter panic"}));let _=serde_json::to_writer(&mut out,&r);let _=writeln!(out);let _=out.flush();}}
