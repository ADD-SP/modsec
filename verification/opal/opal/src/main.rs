use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::process::{Command, Stdio};

fn run(exe: &str, input: &Value) -> Result<Value, String> {
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {exe}: {e}"))?;
    serde_json::to_writer(child.stdin.as_mut().ok_or("missing child stdin")?, input)
        .map_err(|e| e.to_string())?;
    drop(child.stdin.take());
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "{exe} exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("{exe} returned invalid JSON: {e}"))
}

fn normalize(v: &Value) -> Value {
    // Preserve every observation; timestamps/IDs are deliberately not erased without a declared mapping.
    v.clone()
}

fn process(line: &str, actual: &str, reference: &str) -> Value {
    let parsed: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return json!({"status":"invalid_input","error":e.to_string()}),
    };
    if parsed.get("v") != Some(&json!(1))
        || !parsed
            .get("rules")
            .is_some_and(|x| x.is_string() || x.is_array())
        || !parsed.get("transactions").is_some_and(Value::is_array)
    {
        return json!({"id":parsed.get("id"),"status":"unsupported","error":"requires v1, byte-encoded rules, and transaction array"});
    }
    let (a, r) = match (run(actual, &parsed), run(reference, &parsed)) {
        (Ok(a), Ok(r)) => (a, r),
        (a, r) => {
            return json!({"id":parsed.get("id"),"status":"execution_error","actual":a.err(),"reference":r.err(),"input":parsed});
        }
    };
    let na = normalize(&a);
    let nr = normalize(&r);
    json!({"id":parsed.get("id"),"status":if na==nr {"equal"} else {"different"},"actual_raw":a,"reference_raw":r,"actual_normalized":na,"reference_normalized":nr,"input":parsed})
}

fn main() {
    let mut args = std::env::args().skip(1);
    let actual = args.next().unwrap_or_else(|| "opal-candidate".into());
    let reference = args.next().unwrap_or_else(|| "opal-reference".into());
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let result = match line {
            Ok(s) => process(&s, &actual, &reference),
            Err(e) => json!({"status":"input_error","error":e.to_string()}),
        };
        if serde_json::to_writer(&mut stdout, &result).is_err() || writeln!(stdout).is_err() {
            break;
        }
        let _ = stdout.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_missing_protocol_fields_closed() {
        let out = process(
            r#"{"v":1,"id":"x","rules":"","transactions":[]}"#,
            "/not-installed",
            "/also-missing",
        );
        assert_eq!(out["status"], "execution_error");
        assert!(out["input"].is_object());
    }
    #[test]
    fn rejects_unsupported_version() {
        let out = process(r#"{"v":2,"rules":"","transactions":[]}"#, "x", "y");
        assert_eq!(out["status"], "unsupported");
    }
}
