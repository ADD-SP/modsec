//! Candidate-side runner for the explicitly supported regression subset.
//! Unsupported official fields remain in the source record and are not asserted.
use modsec::{
    Engine,
    compile::ir::Phase,
    input::{Header, RequestInput, ResponseInput, TransactionInput},
    runtime::Intervention,
};
use serde_json::{Value, json};
use std::io::{self, BufRead};

fn required_bytes<'a>(value: &'a Value, key: &str) -> Result<&'a [u8], String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::as_bytes)
        .ok_or_else(|| format!("transaction field {key:?} must be a string"))
}

fn required_port(value: &Value, key: &str) -> Result<u16, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| format!("transaction field {key:?} must be a u16"))
}

fn required_headers<'a>(value: &'a Value, key: &str) -> Result<Vec<Header<'a>>, String> {
    let headers = value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("transaction field {key:?} must be an array"))?;
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let pair = header
                .as_array()
                .filter(|pair| pair.len() == 2)
                .ok_or_else(|| format!("transaction field {key:?}[{index}] must be a pair"))?;
            let name = pair[0]
                .as_str()
                .ok_or_else(|| format!("transaction field {key:?}[{index}][0] must be a string"))?;
            let value = pair[1]
                .as_str()
                .ok_or_else(|| format!("transaction field {key:?}[{index}][1] must be a string"))?;
            Ok(Header::borrowed(name.as_bytes(), value.as_bytes()))
        })
        .collect()
}

fn run_transaction(
    engine: &Engine,
    case_id: &str,
    index: usize,
    tx: &Value,
) -> Result<Value, String> {
    let (transaction_id, transaction_id_source) = match tx.get("id").and_then(Value::as_str) {
        Some(transaction_id) => (transaction_id.to_owned(), "input"),
        None => (format!("{case_id}#transaction-{index}"), "case_index"),
    };
    let method = required_bytes(tx, "method")?;
    let uri = required_bytes(tx, "uri")?;
    let version = required_bytes(tx, "version")?;
    let request_body = required_bytes(tx, "request_body")?;
    let response_body = required_bytes(tx, "response_body")?;
    let client_ip = required_bytes(tx, "client_ip")?;
    let server_ip = required_bytes(tx, "server_ip")?;
    let protocol = required_bytes(tx, "protocol")?;
    let response_status = tx
        .get("status")
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .filter(|value| (100..=999).contains(value))
        .ok_or_else(|| "transaction field \"status\" must be an HTTP status integer".to_owned())?;
    let client_port = required_port(tx, "client_port")?;
    let server_port = required_port(tx, "server_port")?;
    let request_headers = required_headers(tx, "request_headers")?;
    let response_headers = required_headers(tx, "response_headers")?;
    let mut request = RequestInput {
        method: std::borrow::Cow::Borrowed(method),
        uri: std::borrow::Cow::Borrowed(uri),
        protocol: std::borrow::Cow::Borrowed(version),
        headers: request_headers,
        body: std::borrow::Cow::Borrowed(request_body),
        ..Default::default()
    };
    request.set_endpoints(client_ip, client_port, server_ip, server_port);
    let input = TransactionInput {
        request,
        response: ResponseInput {
            status: Some(response_status),
            protocol: std::borrow::Cow::Borrowed(protocol),
            headers: response_headers,
            body: std::borrow::Cow::Borrowed(response_body),
        },
    };

    let mut transaction = engine.transaction_with_id(&input, transaction_id.as_bytes());
    let mut stages = Vec::new();
    let mut logged_count = 0;
    for phase in [
        Phase::RequestHeaders,
        Phase::RequestBody,
        Phase::ResponseHeaders,
        Phase::ResponseBody,
    ] {
        transaction
            .process_phase(phase)
            .map_err(|error| error.to_string())?;
        let intervention = transaction
            .take_intervention()
            .map(|intervention| match intervention {
                Intervention::Deny(status) => json!({"type":"deny","status":status}),
                Intervention::Redirect(target) => json!({
                    "type":"redirect",
                    "target_bytes":target,
                    "target_display":String::from_utf8_lossy(&target)
                }),
            });
        let all_logs: Vec<Value> = transaction
            .state()
            .server_logs()
            .map(|log| {
                json!({
                    "message": String::from_utf8_lossy(&log.message),
                    "rule_id": log.id,
                    "disruptive": log.disruptive
                })
            })
            .collect();
        let server_logs = all_logs.into_iter().skip(logged_count).collect::<Vec<_>>();
        logged_count += server_logs.len();
        stages.push(json!({
            "stage": format!("{phase:?}"),
            "intervention": intervention,
            "status": transaction.state().status,
            "server_logs": server_logs
        }));
        if intervention.is_some() {
            break;
        }
    }
    Ok(json!({
        "id": transaction_id,
        "id_source": transaction_id_source,
        "status": "observed",
        "stages": stages,
        "unsupported": ["audit_expected", "debug_log", "error_log", "other expected fields"]
    }))
}

fn run(row: &Value) -> Value {
    let id = row.get("id").and_then(Value::as_str);
    let result = (|| -> Result<Value, String> {
        let id = id.ok_or("case field \"id\" must be a string")?;
        let rules = row
            .get("rules")
            .and_then(Value::as_str)
            .ok_or("case field \"rules\" must be a string")?;
        let txs = row
            .get("transactions")
            .and_then(Value::as_array)
            .ok_or("missing transactions")?;
        if txs.is_empty() {
            return Err("empty transactions".to_owned());
        }
        // One immutable engine/configuration is shared by every ordered transaction.
        let engine =
            Engine::compile_source(1, rules.as_bytes()).map_err(|error| error.to_string())?;
        let observations = txs
            .iter()
            .enumerate()
            .map(|(index, tx)| {
                run_transaction(&engine, id, index, tx)
                    .map_err(|error| format!("transaction[{index}]: {error}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({
            "status": "observed",
            "provenance": {
                "executor": "candidate-regression-runner",
                "transport": "jsonl-stdin-stdout",
                "transaction_count": observations.len()
            },
            "transactions": observations,
            "unsupported": ["audit_expected", "debug_log", "error_log", "other expected fields"]
        }))
    })();
    match result {
        Ok(observation) => {
            json!({"id":id,"observation":observation,"original":row.get("original")})
        }
        Err(error) => {
            json!({"id":id,"observation":{"status":"execution_error","errors":[{"display":error}]},"original":row.get("original")})
        }
    }
}

fn main() {
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let out = std::panic::catch_unwind(|| run(&serde_json::from_str::<Value>(&line).unwrap_or(Value::Null)))
            .unwrap_or_else(|_| json!({"observation":{"status":"execution_error","errors":[{"display":"runner panic"}]}}));
        println!("{}", out);
    }
}
