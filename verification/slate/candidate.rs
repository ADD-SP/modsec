//! Candidate adapter source compiled against an independently supplied engine checkout.
use modsec::{
    Engine,
    audit::Identity,
    compile::ir::Phase,
    input::{Header, RequestInput, ResponseInput},
    runtime::Intervention,
};
use serde_json::{Value, json};
use std::io::{self, BufRead};

fn bytes(v: Option<&Value>, default: &[u8]) -> Result<Vec<u8>, String> {
    match v {
        None => Ok(default.to_vec()),
        Some(Value::String(s)) => Ok(s.as_bytes().to_vec()),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| {
                x.as_u64()
                    .filter(|n| *n <= 255)
                    .map(|n| n as u8)
                    .ok_or("invalid byte array".to_owned())
            })
            .collect(),
        _ => Err("expected string or byte array".into()),
    }
}
fn headers(t: &Value, key: &str) -> Result<Vec<Header<'static>>, String> {
    t.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|h| {
            let p = h.as_array().ok_or("header must be pair")?;
            if p.len() != 2 {
                return Err("header must have two values".to_owned());
            }
            Ok(Header::owned(bytes(p.first(), b"")?, bytes(p.get(1), b"")?))
        })
        .collect()
}
fn run(envelope: &Value) -> Result<Value, String> {
    let dispatch_id = envelope
        .get("dispatch_id")
        .and_then(Value::as_str)
        .ok_or("missing dispatch_id")?;
    let c = envelope.get("case").ok_or("missing case")?;
    let rules = bytes(c.get("rules"), b"")?;
    let audit_enabled = String::from_utf8_lossy(&rules).lines().any(|line| {
        let mut words = line.split_whitespace();
        words
            .next()
            .is_some_and(|directive| directive.eq_ignore_ascii_case("SecAuditEngine"))
            && words.next().is_some_and(|mode| {
                mode.eq_ignore_ascii_case("On") || mode.eq_ignore_ascii_case("RelevantOnly")
            })
    });
    let engine = match Engine::compile_source(1, &rules) {
        Ok(e) => e,
        Err(e) => {
            let reason = e.to_string();
            let transactions=c.get("transactions").and_then(Value::as_array).ok_or("transactions must be array")?
                .iter().enumerate().map(|(i,_)| json!({"transaction_id":format!("slate-tx-{i}"),"error":"SLATE_UNEXECUTED_AFTER_REJECTION"})).collect::<Vec<_>>();
            return Ok(
                json!({"dispatch_id":dispatch_id,"load":"reject","reason":reason,"phase_schema":2,"audit_enabled":audit_enabled,"transactions":transactions}),
            );
        }
    };
    let probes: Vec<String> = c
        .get("probes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| {
            p.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "probe names must be strings".to_owned())
        })
        .collect::<Result<_, _>>()?;
    let mut outcomes = Vec::new();
    for (ordinal, t) in c
        .get("transactions")
        .and_then(Value::as_array)
        .ok_or("transactions must be array")?
        .iter()
        .enumerate()
    {
        let transaction_id = format!("slate-tx-{ordinal}");
        // Match the transport's explicit elapsed-time input before this
        // transaction. This is essential for persistent collection expiry;
        // it is not a wall-clock normalization or an implicit delay.
        let wait_ms = t.get("wait_ms").and_then(Value::as_u64).unwrap_or(0);
        std::thread::sleep(std::time::Duration::from_millis(wait_ms));
        let method = bytes(t.get("method"), b"GET")?;
        let uri = bytes(t.get("uri"), b"/")?;
        // The transport distinguishes request `version` from response `protocol`.
        // This host API has a single request protocol field, so only version maps here.
        let req = RequestInput {
            method: method.into(),
            uri: uri.into(),
            protocol: bytes(t.get("version"), b"1.1")?.into(),
            headers: headers(t, "request_headers")?,
            body: t
                .get("request_body")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .try_fold(Vec::new(), |mut a, x| {
                    a.extend(bytes(Some(x), b"")?);
                    Ok::<_, String>(a)
                })?
                .into(),
            remote_addr: bytes(t.get("client_ip"), b"127.0.0.1")?.into(),
            remote_port: Some(
                t.get("client_port")
                    .and_then(Value::as_u64)
                    .unwrap_or(12345)
                    .try_into()
                    .map_err(|_| "client_port out of range")?,
            ),
            server_addr: bytes(t.get("server_ip"), b"127.0.0.1")?.into(),
            server_port: Some(
                t.get("server_port")
                    .and_then(Value::as_u64)
                    .unwrap_or(80)
                    .try_into()
                    .map_err(|_| "server_port out of range")?,
            ),
        };
        let status = t
            .get("status")
            .and_then(Value::as_u64)
            .unwrap_or(200)
            .try_into()
            .map_err(|_| "status out of range")?;
        let response = ResponseInput {
            status: Some(status),
            protocol: bytes(t.get("protocol"), b"HTTP/1.1")?.into(),
            headers: headers(t, "response_headers")?,
            body: t
                .get("response_body")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .try_fold(Vec::new(), |mut a, x| {
                    a.extend(bytes(Some(x), b"")?);
                    Ok::<_, String>(a)
                })?
                .into(),
        };
        let mut tx = engine.begin_with_id(transaction_id.as_bytes());
        let mut phases = Vec::new();
        let mut intervention = None;
        let mut intervention_status = None;
        for phase in [
            Phase::Connection,
            Phase::Uri,
            Phase::RequestHeaders,
            Phase::RequestBody,
            Phase::ResponseHeaders,
            Phase::ResponseBody,
            Phase::Logging,
        ] {
            match phase {
                Phase::Connection => tx.set_endpoints(
                    &req.remote_addr,
                    req.remote_port.ok_or("missing port")?,
                    &req.server_addr,
                    req.server_port.ok_or("missing port")?,
                ),
                Phase::Uri => tx.set_request(&req.method, &req.uri, &req.protocol),
                Phase::RequestHeaders => {
                    for h in &req.headers {
                        tx.add_request_header(&h.name, &h.value);
                    }
                }
                Phase::RequestBody => {
                    tx.append_configured_request_body(&req.body);
                    tx.finish_request_body();
                }
                Phase::ResponseHeaders => {
                    tx.set_response(status, &response.protocol);
                    for h in &response.headers {
                        tx.add_response_header(&h.name, &h.value);
                    }
                }
                Phase::ResponseBody => {
                    tx.append_configured_response_body(&response.body);
                    tx.finish_response_body();
                }
                Phase::Logging => {}
            }
            match tx.process_phase(phase) {
                Ok(()) => {
                    let observed: Vec<Value> = probes.iter().map(|name| {
                        let key = name.strip_prefix("TX.").or_else(|| name.strip_prefix("TX:")).unwrap_or(name);
                        let value = tx.state().tx.iter().find(|(k, _)| k.eq_ignore_ascii_case(key.as_bytes())).map(|(_,v)| v);
                        json!({"name":name,"available":value.is_some(),"value":value.map(|v| json!(v))})
                    }).collect();
                    phases.push(
                        json!({"phase":format!("{phase:?}"),"result":"ok","probes":observed}),
                    );
                }
                Err(e) => {
                    phases.push(
                        json!({"phase":format!("{phase:?}"),"error":e.to_string(),"probes":[]}),
                    );
                    break;
                }
            }
                    if tx.state().pending.is_some() {
                // Capture the status while the proposal is pending. The HTTP
                // response input is independent and must not supply redirect status.
                intervention_status = tx.state().status;
                intervention = tx.take_intervention();
                // Delivery may update transaction state in future adapters; the
                // explicitly observed pending status remains authoritative.
                break;
            }
        }
        let s = tx.state();
        let interrupted = intervention.is_some();
        let intervention = match intervention.as_ref() {
            None => Value::Null,
            Some(Intervention::Deny(status)) => json!({"type":"deny","status":status.or(s.status)}),
            Some(Intervention::Redirect(url)) => {
                json!({"type":"redirect","url":url,"status":intervention_status})
            }
        };
        // Fixed identity makes audit output reproducible; timestamp fields are
        // still preserved in raw observations and only normalized by comparator.
        let audit_result = tx.render_audit(Identity {
            // Match host-supplied endpoint metadata rather than silently
            // hard-coding the default fixture into the candidate audit.
            transaction_id: transaction_id.as_bytes(),
            client_ip: t
                .get("client_ip")
                .and_then(Value::as_str)
                .unwrap_or("127.0.0.1")
                .as_bytes(),
            client_port: t
                .get("client_port")
                .and_then(Value::as_u64)
                .unwrap_or(12345) as u16,
            server_ip: t
                .get("server_ip")
                .and_then(Value::as_str)
                .unwrap_or("127.0.0.1")
                .as_bytes(),
            server_port: t.get("server_port").and_then(Value::as_u64).unwrap_or(80) as u16,
            server_id: b"slate",
            timestamp_native: b"[01/Jan/2000:00:00:00 +0000]",
            timestamp_json: b"2000-01-01T00:00:00Z",
            interrupted,
        });
        let (audit, audit_error) = match audit_result {
            Some(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(value) => (Some(value), None),
                Err(error) => (
                    Some(json!({"raw_bytes":bytes.to_vec()})),
                    Some(format!("invalid audit JSON: {error}")),
                ),
            },
            None => (
                None,
                Some("render_audit returned no audit record".to_owned()),
            ),
        };
        // `server_logs` is the host callback projection. Disruptive events
        // remain separately available in State::logs for audit provenance.
        let server_logs: Vec<Value> = s
            .server_logs()
            .map(|l| {
                json!({
                    "rule":l.id.as_ref().map(|v|String::from_utf8_lossy(v)),
                    "message":String::from_utf8_lossy(&l.message),
                    "disruptive":l.disruptive,
                })
            })
            .collect();
        let audit_logs: Vec<Value> = s
            .logs
            .iter()
            .map(|l| {
                json!({
                    "rule":l.id.as_ref().map(|v|String::from_utf8_lossy(v)),
                    "message":String::from_utf8_lossy(&l.message),
                    "disruptive":l.disruptive,
                })
            })
            .collect();
        // STATUS is an engine state variable; keep it distinct from the
        // response status supplied by the host and from a pending intervention.
        let response_status = t.get("status").and_then(Value::as_u64);
        outcomes.push(json!({"transaction_id":transaction_id,"phases":phases,"logs":server_logs,"audit_logs":audit_logs,"tx":s.tx.iter().map(|(k,v)|json!([k,v])).collect::<Vec<_>>(),"status":{"available":s.status.is_some(),"value":s.status},"http_response":{"status":{"available":response_status.is_some(),"value":response_status}},"intervention":intervention,"audit":audit,"audit_error":audit_error}));
    }
    let mut result = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":audit_enabled,"transactions":outcomes});
    result["dispatch_id"] = json!(dispatch_id);
    Ok(result)
}
fn main() {
    for line in io::stdin().lock().lines() {
        let result = line
            .map_err(|e| e.to_string())
            .and_then(|l| serde_json::from_str::<Value>(&l).map_err(|e| e.to_string()))
            .and_then(|v| run(&v));
        println!(
            "{}",
            match result {
                Ok(v) => v,
                Err(e) => json!({"error":e}),
            }
        );
    }
}
