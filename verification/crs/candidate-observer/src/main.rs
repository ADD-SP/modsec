//! Validate v1 scenario records and bind them to one trusted rules source.
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead, Write},
    process::ExitCode,
};

fn validate(v: &Value, trusted: &str) -> Result<(), String> {
    let obj = v.as_object().ok_or("record must be an object")?;
    if obj.get("v").and_then(Value::as_u64) != Some(1) {
        return Err("unsupported or missing version".into());
    }
    if !obj
        .get("id")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.is_empty())
    {
        return Err("id must be a nonempty string".into());
    }
    if obj.get("rules").and_then(Value::as_str) != Some(trusted) {
        return Err("case rules differ from trusted source".into());
    }
    if !obj
        .get("probes")
        .and_then(Value::as_array)
        .is_some_and(Vec::is_empty)
    {
        return Err("probes must be an empty array".into());
    }
    let txs = obj
        .get("transactions")
        .and_then(Value::as_array)
        .ok_or("transactions must be an array")?;
    if txs.is_empty() {
        return Err("transactions must not be empty".into());
    }
    for (i, tx) in txs.iter().enumerate() {
        let t = tx
            .as_object()
            .ok_or_else(|| format!("transaction {i} must be an object"))?;
        for key in [
            "client_ip",
            "server_ip",
            "method",
            "uri",
            "version",
            "protocol",
        ] {
            if !t.get(key).and_then(Value::as_str).is_some() {
                return Err(format!("transaction {i}: {key} must be a string"));
            }
        }
        for key in ["request_body", "response_body"] {
            if !octets(t.get(key)) {
                return Err(format!("transaction {i}: {key} must be an octet array"));
            }
        }
        for key in ["request_headers", "response_headers"] {
            let valid = t.get(key).and_then(Value::as_array).is_some_and(|hs| {
                hs.iter().all(|h| {
                    h.as_array()
                        .is_some_and(|p| p.len() == 2 && octets(p.first()) && octets(p.get(1)))
                })
            });
            if !valid {
                return Err(format!(
                    "transaction {i}: {key} must be ordered octet pairs"
                ));
            }
        }
        for key in ["client_port", "server_port", "status", "wait_ms"] {
            if !t.get(key).and_then(Value::as_u64).is_some() {
                return Err(format!(
                    "transaction {i}: {key} must be a nonnegative integer"
                ));
            }
        }
    }
    Ok(())
}
fn octets(v: Option<&Value>) -> bool {
    v.and_then(Value::as_array)
        .is_some_and(|a| a.iter().all(|x| x.as_u64().is_some_and(|n| n <= 255)))
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: crs-candidate-observer TRUSTED_RULE_FILE");
        return ExitCode::FAILURE;
    };
    if args.next().is_some() {
        eprintln!("exactly one trusted rules file is required");
        return ExitCode::FAILURE;
    }
    let rules = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("cannot read trusted rules file: {e}");
            return ExitCode::FAILURE;
        }
    };
    for line in io::stdin().lock().lines() {
        let result = line
            .map_err(|e| e.to_string())
            .and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()))
            .and_then(|v| validate(&v, &rules).map(|()| v));
        let out = match result {
            Ok(v) => {
                json!({"id":v["id"],"load":{"status":"pending","reason":"engine execution not yet implemented"},"transactions":[],"observer_status":"transport_validated_only"})
            }
            Err(e) => json!({"load":{"status":"unsupported","reason":e},"transactions":[]}),
        };
        if writeln!(io::stdout().lock(), "{out}").is_err() {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> Value {
        json!({"v":1,"id":"sample","rules":"fixed\n","probes":[],"transactions":[{"client_ip":"127.0.0.1","server_ip":"127.0.0.1","method":"POST","uri":"/","version":"1.1","protocol":"http","request_body":[120],"response_body":[],"request_headers":[[[88],[49]],[[88],[50]]],"response_headers":[],"client_port":1,"server_port":80,"status":200,"wait_ms":0},{"client_ip":"127.0.0.1","server_ip":"127.0.0.1","method":"GET","uri":"/","version":"1.1","protocol":"http","request_body":[],"response_body":[],"request_headers":[],"response_headers":[],"client_port":1,"server_port":80,"status":200,"wait_ms":0}]})
    }
    #[test]
    fn accepts_ordered_duplicate_headers_and_multiple_transactions() {
        assert!(validate(&input(), "fixed\n").is_ok());
    }
    #[test]
    fn rejects_rule_mismatch_and_bad_octet() {
        let mut v = input();
        assert!(validate(&v, "other").is_err());
        v["transactions"][0]["request_body"] = json!([256]);
        assert!(validate(&v, "fixed\n").is_err());
    }
}
