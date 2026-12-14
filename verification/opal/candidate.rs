//! Candidate adapter source; build against an authorized engine checkout with `build-candidate.sh`.
use modsec::{
    Engine,
    compile::ir::Phase,
    input::{Header, RequestInput, ResponseInput, TransactionInput},
    source::SourceId,
};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

#[derive(Debug)]
enum InputError {
    InvalidBytes(String),
    InvalidHeaders(String),
    InvalidField(String),
}
impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBytes(path) => write!(f, "invalid byte value at {path}"),
            Self::InvalidHeaders(path) => write!(f, "invalid header pair at {path}"),
            Self::InvalidField(path) => write!(f, "invalid field at {path}"),
        }
    }
}
fn body(v: Option<&Value>, path: &str) -> Result<Vec<u8>, InputError> {
    let Some(value) = v else {
        return Ok(Vec::new());
    };
    let Some(chunks) = value.as_array() else {
        return Err(InputError::InvalidField(path.to_owned()));
    };
    chunks
        .iter()
        .enumerate()
        .map(|(i, chunk)| bytes(Some(chunk), b"", &format!("{path}[{i}]")))
        .collect::<Result<Vec<_>, _>>()
        .map(|chunks| chunks.into_iter().flatten().collect())
}
fn optional_u16(v: Option<&Value>, path: &str) -> Result<Option<u16>, InputError> {
    let Some(value) = v else {
        return Ok(None);
    };
    value
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .map(Some)
        .ok_or_else(|| InputError::InvalidField(path.to_owned()))
}
fn bytes(v: Option<&Value>, default: &[u8], path: &str) -> Result<Vec<u8>, InputError> {
    match v {
        None => Ok(default.to_vec()),
        Some(Value::String(s)) => Ok(s.as_bytes().to_vec()),
        Some(Value::Array(a)) => a
            .iter()
            .enumerate()
            .map(|(i, x)| {
                x.as_u64()
                    .filter(|n| *n <= 255)
                    .map(|n| n as u8)
                    .ok_or_else(|| InputError::InvalidBytes(format!("{path}[{i}]")))
            })
            .collect(),
        _ => Err(InputError::InvalidBytes(path.to_owned())),
    }
}
fn bytes_value(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(s) => json!(s),
        Err(_) => {
            let mut hex = String::with_capacity(bytes.len() * 2);
            for byte in bytes {
                use std::fmt::Write as _;
                let _ = write!(hex, "{byte:02x}");
            }
            json!({"byte_hex": hex})
        }
    }
}
fn headers(v: Option<&Value>, path: &str) -> Result<Vec<Header<'static>>, InputError> {
    let Some(v) = v else {
        return Ok(Vec::new());
    };
    let Some(pairs) = v.as_array() else {
        return Err(InputError::InvalidHeaders(path.to_owned()));
    };
    pairs
        .iter()
        .enumerate()
        .map(|(i, pair)| {
            let p = format!("{path}[{i}]");
            let Some(a) = pair.as_array().filter(|a| a.len() == 2) else {
                return Err(InputError::InvalidHeaders(p));
            };
            Ok(Header::owned(
                bytes(a.first(), b"", &format!("{p}[0]"))?,
                bytes(a.get(1), b"", &format!("{p}[1]"))?,
            ))
        })
        .collect()
}
fn run(v: &Value) -> Result<Value, InputError> {
    let Some(object) = v.as_object() else {
        return Err(InputError::InvalidField("case".to_owned()));
    };
    const TOP_KEYS: &[&str] = &["v", "id", "rules", "transactions", "probes"];
    if let Some(key) = object.keys().find(|key| !TOP_KEYS.contains(&key.as_str())) {
        return Err(InputError::InvalidField(format!("case.{key}")));
    }
    match object.get("v") {
        Some(Value::Number(n)) if n.as_u64() == Some(1) => {}
        _ => return Err(InputError::InvalidField("v".to_owned())),
    }
    if let Some(id) = object.get("id") {
        if !id.is_string() {
            return Err(InputError::InvalidField("id".to_owned()));
        }
    }
    let rules_value = object
        .get("rules")
        .ok_or_else(|| InputError::InvalidField("rules".to_owned()))?;
    bytes(Some(rules_value), b"", "rules")?;
    let txs = match object.get("transactions") {
        None => return Err(InputError::InvalidField("transactions".to_owned())),
        Some(Value::Array(txs)) => txs.as_slice(),
        Some(_) => return Err(InputError::InvalidField("transactions".to_owned())),
    };
    if let Some(probes) = object.get("probes") {
        let Some(items) = probes.as_array() else {
            return Err(InputError::InvalidField("probes".to_owned()));
        };
        if let Some((i, _)) = items.iter().enumerate().find(|(_, item)| !item.is_string()) {
            return Err(InputError::InvalidField(format!("probes[{i}]")));
        }
    }
    // The public runtime uses wall-clock seconds for persistent collection expiry.
    for (i, tx) in txs.iter().enumerate() {
        let Some(tx) = tx.as_object() else {
            return Err(InputError::InvalidField(format!("transactions[{i}]")));
        };
        const TX_KEYS: &[&str] = &[
            "client_ip",
            "client_port",
            "server_ip",
            "server_port",
            "method",
            "uri",
            "version",
            "request_headers",
            "request_body",
            "status",
            "protocol",
            "response_headers",
            "response_body",
            "wait_ms",
        ];
        if tx.keys().any(|key| !TX_KEYS.contains(&key.as_str())) {
            return Err(InputError::InvalidField(format!(
                "transactions[{i}].unknown_key"
            )));
        }
        for (key, default) in [
            ("client_ip", b"127.0.0.1".as_slice()),
            ("server_ip", b"127.0.0.1"),
            ("method", b"GET"),
            ("uri", b"/"),
            ("version", b"1.1"),
            ("protocol", b"HTTP/1.1"),
        ] {
            bytes(tx.get(key), default, &format!("transactions[{i}].{key}"))?;
        }
        for key in ["request_body", "response_body"] {
            body(tx.get(key), &format!("transactions[{i}].{key}"))?;
        }
        for key in ["request_headers", "response_headers"] {
            headers(tx.get(key), &format!("transactions[{i}].{key}"))?;
        }
        for key in ["client_port", "server_port", "status"] {
            optional_u16(tx.get(key), &format!("transactions[{i}].{key}"))?;
        }
        if let Some(wait) = tx.get("wait_ms") {
            if wait.as_u64().is_none() {
                return Err(InputError::InvalidField(format!(
                    "transactions[{i}].wait_ms"
                )));
            }
        }
    }
    let rules = bytes(Some(rules_value), b"", "rules")?;
    let engine = match Engine::compile_source(1 as SourceId, &rules) {
        Ok(e) => e,
        Err(e) => {
            return Ok(
                json!({"engine":"modsec-candidate","version":"unknown","accepted":false,"load_result":-1,"rejection_reason":e.to_string(),"transactions":[]}),
            );
        }
    };
    let mut outcomes = Vec::new();
    for (i, tx) in txs.iter().enumerate() {
        let wait_ms = tx.get("wait_ms").and_then(Value::as_u64).unwrap_or(0);
        if wait_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(wait_ms));
        }
        let method = bytes(
            tx.get("method"),
            b"GET",
            &format!("transactions[{i}].method"),
        )?;
        let uri = bytes(tx.get("uri"), b"/", &format!("transactions[{i}].uri"))?;
        let reqbody = body(
            tx.get("request_body"),
            &format!("transactions[{i}].request_body"),
        )?;
        let resbody = body(
            tx.get("response_body"),
            &format!("transactions[{i}].response_body"),
        )?;
        let input = TransactionInput {
            request: RequestInput {
                method: method.into(),
                uri: uri.into(),
                protocol: bytes(
                    tx.get("version"),
                    b"1.1",
                    &format!("transactions[{i}].version"),
                )?
                .into(),
                headers: headers(
                    tx.get("request_headers"),
                    &format!("transactions[{i}].request_headers"),
                )?,
                body: reqbody.into(),
                remote_addr: bytes(
                    tx.get("client_ip"),
                    b"127.0.0.1",
                    &format!("transactions[{i}].client_ip"),
                )?
                .into(),
                remote_port: optional_u16(
                    tx.get("client_port"),
                    &format!("transactions[{i}].client_port"),
                )?,
                server_addr: bytes(
                    tx.get("server_ip"),
                    b"127.0.0.1",
                    &format!("transactions[{i}].server_ip"),
                )?
                .into(),
                server_port: optional_u16(
                    tx.get("server_port"),
                    &format!("transactions[{i}].server_port"),
                )?,
            },
            response: ResponseInput {
                status: optional_u16(tx.get("status"), &format!("transactions[{i}].status"))?,
                protocol: bytes(
                    tx.get("protocol"),
                    b"HTTP/1.1",
                    &format!("transactions[{i}].protocol"),
                )?
                .into(),
                headers: headers(
                    tx.get("response_headers"),
                    &format!("transactions[{i}].response_headers"),
                )?,
                body: resbody.into(),
            },
        };
        let mut t = engine.transaction(&input);
        let mut returns = Vec::new();
        let mut error = None;
        let probes: Vec<String> = v
            .get("probes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let mut samples = Vec::new();
        let mut probe_phase_ids = Vec::new();
        let mut phase_ids = Vec::new();
        let mut interrupted = false;
        let mut server_logs: Vec<Value> = Vec::new();
        let mut server_log_cursor = 0usize;
        let mut audit_logs: Vec<Value> = Vec::new();
        let mut audit_log_cursor = 0usize;
        // Keep host-delivered interventions: take_intervention clears the pending
        // slot but records delivery for the audit's is_interrupted field.
        let mut delivered_intervention: Option<modsec::runtime::Intervention> = None;
        for (index, phase) in [
            Phase::Connection,
            Phase::Uri,
            Phase::RequestHeaders,
            Phase::RequestBody,
            Phase::ResponseHeaders,
            Phase::ResponseBody,
            Phase::Logging,
        ]
        .into_iter()
        .enumerate()
        {
            // Logging is the host's final lifecycle callback even after a
            // disruptive result; no other later phase is invoked.
            if interrupted && phase != Phase::Logging {
                continue;
            }
            match t.process_phase(phase) {
                Ok(()) => returns.push(1),
                Err(e) => {
                    error = Some(e.to_string());
                    returns.push(-1);
                    break;
                }
            }
            phase_ids.push(index + 1);
            // Model the host callback: disruptive messages remain in State.logs
            // for audit construction, but are not delivered as server logs.
            let observed: Vec<_> = t.state().server_logs().collect();
            server_logs.extend(observed.iter().skip(server_log_cursor).map(|l| {
                json!({
                    "rule":l.id.as_deref().map(bytes_value),
                    "message":bytes_value(&l.message),
                    "data":l.data.as_deref().map(bytes_value),
                    "tags":l.tags.iter().map(|x|bytes_value(x)).collect::<Vec<_>>(),
                    "phase":index+1
                })
            }));
            server_log_cursor = observed.len();
            let all_logs = &t.state().logs;
            audit_logs.extend(all_logs.iter().skip(audit_log_cursor).map(|l| {
                json!({
                    "rule":l.id.as_deref().map(bytes_value),
                    "message":bytes_value(&l.message), "disruptive":l.disruptive,
                    "data":l.data.as_deref().map(bytes_value),
                    "tags":l.tags.iter().map(|x|bytes_value(x)).collect::<Vec<_>>(),
                    "phase":index+1
                })
            }));
            audit_log_cursor = all_logs.len();
            if [0, 1, 2, 3, 4, 5].contains(&index) {
                let state = t.state();
                let mut sample = serde_json::Map::new();
                for probe in &probes {
                    let key = probe.strip_prefix("TX:").unwrap_or("").as_bytes();
                    let value = state
                        .tx
                        .get(key)
                        .map(|x| json!([bytes_value(x)]))
                        .unwrap_or_else(|| json!([]));
                    sample.insert(probe.clone(), value);
                }
                samples.push(Value::Object(sample));
                probe_phase_ids.push(index + 1);
            }
            // A connector observes the intervention after each phase and must not
            // invoke later phases once the host has been told to stop.
            if let Some(proposal) = t.take_intervention() {
                delivered_intervention = Some(proposal);
                interrupted = true;
            }
        }
        let state = t.state();
        let logs = server_logs;
        let raw_intervention = match delivered_intervention.as_ref().or_else(|| t.intervention()) {
            Some(modsec::runtime::Intervention::Deny(s)) => json!({"kind":"deny","status":s}),
            Some(modsec::runtime::Intervention::Redirect(u)) => {
                json!({"kind":"redirect","url":bytes_value(u)})
            }
            None => Value::Null,
        };
        // `status` is configuration-derived engine state, not proof of a
        // delivered intervention. Preserve absent raw fields and expose the
        // effective status only when an intervention was actually consumed.
        let intervention = if !raw_intervention.is_null() {
            match state.status {
                Some(status) => {
                    json!({"kind":raw_intervention["kind"],"status":status,"raw":raw_intervention})
                }
                None => raw_intervention,
            }
        } else {
            Value::Null
        };
        let mut outcome = json!({"index":i,"returns":returns,"phase_ids":phase_ids,"probe_phase_ids":probe_phase_ids,"intervention":intervention,"logs":logs,"audit_logs":audit_logs,"probes":samples});
        // Preserve the engine's raw audit rendering separately from errors in
        // the audit API, so a missing/failed audit is observable independently.
        match t.render_audit(Default::default()) {
            Some(raw) => outcome["audit_raw"] = bytes_value(&raw),
            None => outcome["audit_error"] = json!("audit unavailable"),
        }
        if let Some(message) = error {
            outcome["error"] = json!(message);
        }
        outcomes.push(outcome);
    }
    Ok(
        json!({"engine":"modsec-candidate","version":"0.1","accepted":true,"load_result":0,"rejection_reason":"","transactions":outcomes}),
    )
}
fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let v = match line {
            Ok(s) => serde_json::from_str::<Value>(&s).unwrap_or(Value::Null),
            Err(_) => Value::Null,
        };
        let r = match std::panic::catch_unwind(|| run(&v)) {
            Ok(Ok(result)) => result,
            Ok(Err(error)) => json!({"status":"invalid_input","error":error.to_string()}),
            Err(_) => json!({"error":"candidate adapter panic"}),
        };
        let _ = serde_json::to_writer(&mut out, &r);
        let _ = writeln!(out);
        let _ = out.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::{InputError, body, bytes, bytes_value, headers, optional_u16, run};
    use serde_json::{Value, json};

    #[test]
    fn byte_values_preserve_unicode_and_tag_invalid_utf8() {
        assert_eq!(bytes_value("雪é".as_bytes()), json!("雪é"));
        assert_eq!(
            bytes_value(&[0x61, 0xff, 0x00, 0xc3]),
            json!({"byte_hex":"61ff00c3"})
        );
        assert_eq!(
            bytes_value(&[0x61, 0xfe, 0x00, 0xc3]),
            json!({"byte_hex":"61fe00c3"})
        );
        assert_eq!(bytes_value(&[]), json!(""));
    }

    #[test]
    fn byte_decoder_rejects_malformed_values_and_preserves_edges() {
        assert_eq!(bytes(Some(&json!([0, 255])), b"", "x").unwrap(), [0, 255]);
        for bad in [
            json!([65, -1]),
            json!([256]),
            json!(["x"]),
            json!({"byte_hex":"ff"}),
            Value::Null,
        ] {
            assert!(matches!(
                bytes(Some(&bad), b"", "x"),
                Err(InputError::InvalidBytes(_))
            ));
        }
    }

    #[test]
    fn header_decoder_rejects_wrong_shapes_and_bad_bytes() {
        for bad in [
            json!(["name", "value"]),
            json!([["name"]]),
            json!([["name", "value", "extra"]]),
            json!([["name", [256]]]),
            Value::Null,
        ] {
            assert!(headers(Some(&bad), "headers").is_err());
        }
        assert_eq!(
            headers(Some(&json!([[[0, 255], [255, 0]]])), "headers").unwrap()[0]
                .name
                .as_ref(),
            [0, 255]
        );
    }

    #[test]
    fn body_container_distinguishes_absent_from_malformed() {
        assert_eq!(body(None, "body").unwrap(), b"");
        assert_eq!(body(Some(&json!([])), "body").unwrap(), b"");
        assert_eq!(
            body(Some(&json!(["a", [0, 255]])), "body").unwrap(),
            [b'a', 0, 255]
        );
        for bad in [Value::Null, json!("body"), json!(17), json!({})] {
            assert!(matches!(
                body(Some(&bad), "body"),
                Err(InputError::InvalidField(_))
            ));
        }
    }

    #[test]
    fn malformed_present_scalar_fields_are_not_treated_as_absent() {
        for bad in [Value::Null, json!("80"), json!(-1), json!(65536)] {
            assert!(optional_u16(Some(&bad), "port").is_err());
        }
        for malformed in [
            json!({"v":1,"rules":"", "transactions":"not-an-array"}),
            json!({"v":1,"rules":"", "transactions":[17]}),
            json!({"v":1,"rules":"", "transactions":[{"request_body":"not-an-array"}]}),
            json!({"v":1,"rules":"", "transactions":[{"response_body":17}]}),
            json!({"v":1,"rules":"", "transactions":[{"client_port":"80"}]}),
            json!({"v":1,"rules":"", "probes":"REQUEST_URI"}),
            json!({"v":1,"rules":"","transactions":[{}],"extra":null}),
            json!({"v":1,"rules":"","transactions":[{"extra":null}]}),
            json!({"v":1,"rules":"","transactions":[{"wait_ms":null}]}),
        ] {
            assert!(
                matches!(run(&malformed), Err(InputError::InvalidField(_))),
                "{malformed}: {:?}",
                run(&malformed)
            );
        }
        assert!(matches!(
            run(&json!({"v":1,"rules":null,"transactions":[]})),
            Err(InputError::InvalidBytes(path)) if path == "rules"
        ));
        assert!(matches!(
            run(&json!({"v":1,"rules":"","transactions":[{"method":null}]})),
            Err(InputError::InvalidBytes(path)) if path == "transactions[0].method"
        ));
        assert!(run(&json!({"v":1,"rules":"", "transactions":[]})).is_ok());
        assert!(run(&json!({"v":1,"rules":"", "transactions":[{}]})).is_ok());
    }
}
