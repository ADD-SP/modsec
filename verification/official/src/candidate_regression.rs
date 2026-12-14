//! Candidate-side runner for the explicitly supported regression subset.
//! Unsupported official fields remain in the source record and are not asserted.
use modsec::{Engine, compile::ir::Phase};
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
        let mut transaction = engine.begin_with_id(id.as_bytes());
        transaction.set_request(&method, &uri, &version);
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
        for (n, v) in &owned {
            transaction.add_request_header(n, v);
        }
        transaction
            .process_phase(Phase::RequestHeaders)
            .map_err(|e| e.to_string())?;
        let intervention = transaction
            .take_intervention()
            .map(|_| json!({"present":true}));
        let logs:Vec<Value>=transaction.state().server_logs().map(|log| json!({
            "message": String::from_utf8_lossy(&log.message), "rule_id": log.id, "disruptive": log.disruptive
        })).collect();
        Ok(
            json!({"status":"observed","provenance":{"executor":"candidate-regression-runner","transport":"jsonl-stdin-stdout","phase":"request_headers"},"intervention":intervention,"server_logs":logs,
            "phase":"request_headers","unsupported":["request_body","response","audit_expected","debug_log","error_log","other expected fields"]}),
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
