//! Candidate-side runner for the explicitly supported regression subset.
//! Unsupported official fields remain in the source record and are not asserted.
use modsec::{
    Engine,
    compile::ir::Phase,
    input::{Header, RequestInput, ResponseInput, TransactionInput},
};
use serde_json::{Value, json};
use std::io::{self, BufRead};

fn run(row: &Value) -> Value {
    let id = row
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("missing-id");
    let rules = row.get("rules").and_then(Value::as_str).unwrap_or("");
    let result = (|| -> Result<Value, String> {
        let engine = Engine::compile_source(1, rules.as_bytes()).map_err(|e| e.to_string())?;
        let txs = row
            .get("transactions")
            .and_then(Value::as_array)
            .ok_or("missing transactions")?;
        let tx = txs.first().ok_or("empty transactions")?;
        let bytes = |key: &str, fallback: &str| -> Vec<u8> {
            tx.get(key)
                .and_then(Value::as_str)
                .unwrap_or(fallback)
                .as_bytes()
                .to_vec()
        };
        let method = bytes("method", "GET");
        let uri = bytes("uri", "/");
        let version = bytes("version", "1.1");
        let request_body = bytes("request_body", "");
        let response_body = bytes("response_body", "");
        // These names match the transaction schema emitted by main.rs::case.
        // Reject malformed values rather than silently running a different
        // response transaction with the defaults.
        let response_status = tx
            .get("status")
            .and_then(Value::as_u64)
            .and_then(|value| u16::try_from(value).ok())
            .filter(|value| (100..=999).contains(value))
            .ok_or("transaction status must be an HTTP status integer")?;
        let response_version = bytes("protocol", "HTTP/1.1");
        let client_ip = bytes("client_ip", "127.0.0.1");
        let client_port = tx
            .get("client_port")
            .and_then(Value::as_u64)
            .and_then(|value| u16::try_from(value).ok())
            .ok_or("client_port must be a u16")?;
        let server_ip = bytes("server_ip", "127.0.0.1");
        let server_port = tx
            .get("server_port")
            .and_then(Value::as_u64)
            .and_then(|value| u16::try_from(value).ok())
            .ok_or("server_port must be a u16")?;
        let headers = tx
            .get("request_headers")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut owned = Vec::new();
        for h in headers {
            if let Some(pair) = h.as_array() {
                let name = pair
                    .first()
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .as_bytes()
                    .to_vec();
                let value = pair
                    .get(1)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .as_bytes()
                    .to_vec();
                owned.push((name, value));
            }
        }
        let req_headers: Vec<_> = owned.iter().map(|(n, v)| Header::borrowed(n, v)).collect();
        let response_headers: Vec<_> = tx
            .get("response_headers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|h| {
                let p = h.as_array()?;
                let n = p.first()?.as_str()?.as_bytes();
                let v = p.get(1)?.as_str()?.as_bytes();
                Some(Header::borrowed(n, v))
            })
            .collect();
        let mut request = RequestInput {
            method: std::borrow::Cow::Owned(method),
            uri: std::borrow::Cow::Owned(uri),
            protocol: std::borrow::Cow::Owned(version),
            headers: req_headers,
            body: std::borrow::Cow::Owned(request_body),
            ..Default::default()
        };
        request.set_endpoints(&client_ip, client_port, &server_ip, server_port);
        let input = TransactionInput {
            request,
            response: ResponseInput {
                status: Some(response_status),
                protocol: std::borrow::Cow::Owned(response_version),
                headers: response_headers,
                body: std::borrow::Cow::Owned(response_body),
            },
        };
        let mut transaction = engine.transaction_with_id(&input, id.as_bytes());
        let mut phases = Vec::new();
        let mut interventions = Vec::new();
        for phase in [
            Phase::RequestHeaders,
            Phase::RequestBody,
            Phase::ResponseHeaders,
            Phase::ResponseBody,
        ] {
            transaction
                .process_phase(phase)
                .map_err(|e| e.to_string())?;
            phases.push(format!("{phase:?}"));
            if transaction.take_intervention().is_some() {
                interventions.push(json!({"present":true,"phase":format!("{phase:?}")}));
                break;
            }
        }
        let logs:Vec<Value>=transaction.state().server_logs().map(|log| json!({
            "message": String::from_utf8_lossy(&log.message), "rule_id": log.id, "disruptive": log.disruptive
        })).collect();
        Ok(
            json!({"status":"observed","provenance":{"executor":"candidate-regression-runner","transport":"jsonl-stdin-stdout","phases":phases},"interventions":interventions,"server_logs":logs,
            "phases":phases,"unsupported":["audit_expected","debug_log","error_log","other expected fields"]}),
        )
    })();
    match result {
        Ok(observation) => {
            json!({"id":id,"observation":observation,"original":row.get("original")})
        }
        Err(e) => {
            json!({"id":id,"observation":{"status":"execution_error","errors":[{"display":e}]},"original":row.get("original")})
        }
    }
}
fn main() {
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let out=std::panic::catch_unwind(|| run(&serde_json::from_str::<Value>(&line).unwrap_or(Value::Null)))
            .unwrap_or_else(|_| json!({"observation":{"status":"execution_error","errors":[{"display":"runner panic"}]}}));
        println!("{}", out);
    }
}
