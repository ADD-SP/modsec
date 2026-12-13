use serde_json::{Map, Value};
use std::io::{self, BufRead, Write};

fn canonical(v: &Value, top_level: bool) -> Value {
    match v {
        Value::Object(m) => {
            let mut sorted = Map::new();
            let mut keys: Vec<_> = m.keys().collect();
            keys.sort();
            for key in keys {
                let value = &m[key];
                if !(top_level && key == "id") {
                    sorted.insert(key.clone(), canonical(value, false));
                }
            }
            Value::Object(sorted)
        }
        Value::Array(a) => Value::Array(a.iter().map(|v| canonical(v, false)).collect()),
        other => other.clone(),
    }
}

fn run() -> Result<(), String> {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (line_no, line) in stdin.lock().lines().enumerate() {
        let line = line.map_err(|e| format!("stdin line {}: {e}", line_no + 1))?;
        if line.trim().is_empty() { continue; }
        let value: Value = serde_json::from_str(&line).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        if value.get("v") != Some(&Value::from(1)) || value.get("rules").is_none() || !value.get("transactions").is_some_and(Value::is_array) {
            return Err(format!("line {}: expected v1 case with rules and transactions[]", line_no + 1));
        }
        let bytes = serde_json::to_vec(&canonical(&value, true)).map_err(|e| e.to_string())?;
        writeln!(out, "{}", String::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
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
    fn removes_only_top_level_case_id_and_sorts_keys() {
        let v: Value = serde_json::from_str(r#"{"id":"x","transactions":[],"rules":"{}","v":1}"#).unwrap();
        assert_eq!(canonical(&v, true).to_string(), r#"{"rules":"{}","transactions":[],"v":1}"#);
    }

    #[test]
    fn retains_nested_ids_and_array_order() {
        let v: Value = serde_json::from_str(r#"{"v":1,"nested":{"id":"keep"},"a":[2,1]}"#).unwrap();
        assert_eq!(canonical(&v, true).to_string(), r#"{"a":[2,1],"nested":{"id":"keep"},"v":1}"#);
    }
}
