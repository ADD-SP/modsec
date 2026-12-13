//! Canonicalize v1 case records for downstream, independent verdict accounting.
use serde_json::{Map, Value};
use std::io::{self, BufRead, Write};

fn bytes(value: &Value, label: &str) -> Result<Vec<u8>, String> {
    match value {
        Value::String(s) => Ok(s.as_bytes().to_vec()),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, x)| {
                x.as_u64()
                    .filter(|n| *n <= 255)
                    .map(|n| n as u8)
                    .ok_or_else(|| format!("{label}[{i}] must be a u8"))
            })
            .collect(),
        _ => Err(format!("{label} must be a UTF-8 string or byte array")),
    }
}

fn canonical_bytes(value: &Value) -> Result<Value, String> {
    let b = bytes(value, "byte field")?;
    Ok(Value::Array(b.into_iter().map(Value::from).collect()))
}

fn canonical(v: &Value, top_level: bool) -> Value {
    match v {
        Value::Object(m) => {
            let mut sorted = Map::new();
            for (key, value) in m {
                if top_level && key == "id" {
                    continue;
                }
                sorted.insert(key.clone(), canonical(value, false));
            }
            Value::Object(sorted)
        }
        Value::Array(a) => Value::Array(a.iter().map(|v| canonical(v, false)).collect()),
        other => other.clone(),
    }
}

fn canonical_case(v: &Value) -> Result<Value, String> {
    let obj = v.as_object().ok_or("case must be an object")?;
    if obj.get("v") != Some(&Value::from(1)) {
        return Err("v must be integer 1".into());
    }
    if obj.get("id").is_some_and(|x| !x.is_string()) {
        return Err("id must be a string".into());
    }
    let rules = obj.get("rules").ok_or("rules is required")?;
    let rules = canonical_bytes(rules).map_err(|e| format!("rules: {e}"))?;
    let txs = obj
        .get("transactions")
        .and_then(Value::as_array)
        .ok_or("transactions must be an array")?;
    let mut out = Map::new();
    for (key, value) in obj {
        if key == "id" || key == "rules" {
            continue;
        }
        out.insert(key.clone(), canonical(value, false));
    }
    out.insert("rules".into(), rules);
    out.insert(
        "transactions".into(),
        Value::Array(txs.iter().map(canonical_tx).collect::<Result<_, _>>()?),
    );
    Ok(Value::Object(out))
}

fn canonical_tx(tx: &Value) -> Result<Value, String> {
    let obj = tx.as_object().ok_or("transaction must be an object")?;
    let mut out = Map::new();
    let defaults = [
        ("client_ip", "127.0.0.1"),
        ("server_ip", "127.0.0.1"),
        ("method", "GET"),
        ("uri", "/"),
        ("version", "1.1"),
        ("protocol", "HTTP/1.1"),
    ];
    for (key, val) in defaults {
        out.insert(
            key.into(),
            Value::Array(val.bytes().map(Value::from).collect()),
        );
    }
    for (key, val) in [
        ("client_port", 12345),
        ("server_port", 80),
        ("status", 200),
        ("wait_ms", 0),
    ] {
        out.insert(key.into(), Value::from(val));
    }
    out.insert("request_headers".into(), Value::Array(vec![]));
    out.insert("response_headers".into(), Value::Array(vec![]));
    out.insert("request_body".into(), Value::Array(vec![]));
    out.insert("response_body".into(), Value::Array(vec![]));
    for (key, value) in obj {
        match key.as_str() {
            "client_ip" | "server_ip" | "method" | "uri" | "version" | "protocol" => {
                out.insert(
                    key.clone(),
                    canonical_bytes(value).map_err(|e| format!("{key}: {e}"))?,
                );
            }
            "request_body" | "response_body" => {
                let a = value
                    .as_array()
                    .ok_or_else(|| format!("{key} must be an array of byte chunks"))?;
                let converted = a
                    .iter()
                    .map(canonical_bytes)
                    .collect::<Result<Vec<_>, _>>()?;
                out.insert(key.clone(), Value::Array(converted));
            }
            "request_headers" | "response_headers" => {
                let a = value
                    .as_array()
                    .ok_or_else(|| format!("{key} must be an array"))?;
                let mut headers = Vec::new();
                for (i, pair) in a.iter().enumerate() {
                    let p = pair
                        .as_array()
                        .filter(|p| p.len() == 2)
                        .ok_or_else(|| format!("{key}[{i}] must be a two-element pair"))?;
                    headers.push(Value::Array(vec![
                        canonical_bytes(&p[0])?,
                        canonical_bytes(&p[1])?,
                    ]));
                }
                out.insert(key.clone(), Value::Array(headers));
            }
            "client_port" | "server_port" | "status" | "wait_ms" => {
                if value.as_u64().is_none() {
                    return Err(format!("{key} must be a nonnegative integer"));
                }
                out.insert(key.clone(), value.clone());
            }
            _ => return Err(format!("unknown transaction field {key}")),
        }
    }
    Ok(Value::Object(out))
}

fn run() -> Result<(), String> {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (line_no, line) in stdin.lock().lines().enumerate() {
        let line = line.map_err(|e| format!("stdin line {}: {e}", line_no + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        let value: Value =
            serde_json::from_str(&line).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        let value = canonical_case(&value).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        writeln!(out, "{value}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        let _ = writeln!(io::stderr().lock(), "case-ledger: {error}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_and_byte_encodings_do_not_change_case_identity() {
        let a: Value =
            serde_json::from_str(r#"{"v":1,"id":"a","rules":"{}","transactions":[{}]}"#).unwrap();
        let b: Value = serde_json::from_str(
            r#"{"v":1,"id":"b","rules":[123,125],"transactions":[{"method":[71,69,84]}]}"#,
        )
        .unwrap();
        assert_eq!(canonical_case(&a).unwrap(), canonical_case(&b).unwrap());
    }
    #[test]
    fn preserves_transaction_and_header_order_and_chunk_boundaries() {
        let v: Value = serde_json::from_str(r#"{"v":1,"rules":"x","transactions":[{"request_body":["a","b"],"request_headers":[["X","1"],["X","2"]]}]}"#).unwrap();
        let c = canonical_case(&v).unwrap();
        assert_eq!(
            c["transactions"][0]["request_body"],
            serde_json::json!([[97], [98]])
        );
        assert_eq!(
            c["transactions"][0]["request_headers"][1][1],
            serde_json::json!([50])
        );
    }
    #[test]
    fn rejects_bad_bytes_unknown_fields_and_invalid_numbers() {
        assert!(canonical_bytes(&serde_json::json!([256])).is_err());
        assert!(canonical_tx(&serde_json::json!({"surprise":1})).is_err());
        assert!(canonical_tx(&serde_json::json!({"wait_ms":-1})).is_err());
    }
}
