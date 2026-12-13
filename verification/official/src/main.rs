//! Converts official regression JSON records to the v1 batch transport.
use serde_json::{Value, json};
use std::io::{self, BufRead};

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn headers(value: Option<&Value>) -> Vec<[String; 2]> {
    if let Some(object) = value.and_then(Value::as_object) {
        return object
            .iter()
            .map(|(key, val)| [key.clone(), val.as_str().unwrap_or("").to_owned()])
            .collect();
    }
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let pair = item.as_array()?;
            Some([
                pair.first()?.as_str()?.to_owned(),
                pair.get(1)?.as_str()?.to_owned(),
            ])
        })
        .collect()
}

fn as_bytes(value: Option<&Value>) -> Vec<Vec<u8>> {
    strings(value).into_iter().map(String::into_bytes).collect()
}

fn convert(file: &str, ordinal: usize, test: &Value, source_line: &str) -> Value {
    let request = test.get("request").unwrap_or(&Value::Null);
    let response = test.get("response").unwrap_or(&Value::Null);
    let client = test.get("client").unwrap_or(&Value::Null);
    let server = test.get("server").unwrap_or(&Value::Null);
    let config = strings(test.get("rules")).join("\n");
    let mut rules = config;
    if !rules.ends_with('\n') {
        rules.push('\n');
    }
    let assertions = test
        .get("expected")
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .map(|(key, expected)| {
                    let internal = matches!(
                        key.as_str(),
                        "parser_error" | "debug_log" | "error_log" | "audit_log"
                    );
                    json!({
                        "path": format!("expected.{key}"), "expected": expected,
                        "reference": {"observed":null,"assertion":"pending"},
                        "implementation":{"observed":null,"assertion":"pending"},
                        "scope": if internal {"internal_only_or_unmapped"} else {"observable"},
                        "compatibility": "pending"
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let tx = json!({
        "client_ip": client.get("ip").cloned().unwrap_or(json!("127.0.0.1")),
        "client_port": client.get("port").cloned().unwrap_or(json!(12345)),
        "server_ip": server.get("ip").cloned().unwrap_or(json!("127.0.0.1")),
        "server_port": server.get("port").cloned().unwrap_or(json!(80)),
        "method": request.get("method").cloned().unwrap_or(json!("GET")),
        "uri": request.get("uri").cloned().unwrap_or(json!("/")),
        "version": request.get("http_version").map(|v| match v { Value::String(_) => v.clone(), _ => json!(v.to_string()) }).unwrap_or(json!("1.1")),
        "request_headers": headers(request.get("headers")),
        "request_body": as_bytes(request.get("body")),
        "status": response.get("status").cloned().unwrap_or(json!(200)),
        "protocol": response.get("protocol").cloned().unwrap_or(json!("HTTP/1.1")),
        "response_headers": headers(response.get("headers")),
        "response_body": as_bytes(response.get("body")),
        "wait_ms": 0
    });
    json!({"v":1,"id":format!("{file}#{ordinal}"),"rules":rules,"transactions":[tx],
        "original":{"test":test,"source_line":source_line,"assertions":assertions},
        "adapter_status":{"reference":"pending","implementation":"pending",
        "unsupported_or_unobserved":"All assertions require execution; this adapter does not execute either engine."}})
}

fn main() {
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let result = serde_json::from_str::<Value>(&line).map(|doc| {
            let file = doc.get("file").and_then(Value::as_str).unwrap_or("stdin");
            let tests = doc.get("tests").and_then(Value::as_array);
            tests
                .map(|xs| {
                    xs.iter()
                        .enumerate()
                        .map(|(i, t)| convert(file, i, t, &line))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_else(|| {
                    vec![json!({"error":"expected object with file and tests array"})]
                })
        });
        match result {
            Ok(cases) => {
                for case in cases {
                    println!("{case}");
                }
            }
            Err(error) => println!(
                "{}",
                json!({"error":"invalid_json","detail":error.to_string()})
            ),
        }
    }
}
