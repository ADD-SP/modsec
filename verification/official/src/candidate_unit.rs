//! Scratch-side adapter for invoking the candidate's public unit primitives.
//! Build against the separately supplied candidate checkout; this file is not
//! linked into or distributed with the candidate engine.
use modsec::builtins::{operator::predicate, transformation::Transform};
use serde_json::{json, Value};
use std::io::{self, BufRead};

fn run(row: &Value) -> Value {
    let input = row.get("input").unwrap_or(&Value::Null);
    let Some(array) = input.get("bytes").and_then(Value::as_array) else {
        return execution_error("input.bytes must be an array of byte values");
    };
    let mut bytes = Vec::with_capacity(array.len());
    for byte in array {
        let Some(value) = byte.as_u64().and_then(|n| u8::try_from(n).ok()) else {
            return execution_error("input.bytes contains a value outside 0..=255");
        };
        bytes.push(value);
    }
    if row.get("invoke").and_then(Value::as_bool) == Some(false) {
        return json!({"status":"not_invoked","errors":[],"provenance":{"adapter":"candidate_unit","api":"public builtins"}});
    }
    let name = row.get("name").and_then(Value::as_str).unwrap_or("").as_bytes();
    let param = row.get("param").and_then(Value::as_str).unwrap_or("").as_bytes();
    let (ret, output, errors) = match row.get("mode").and_then(Value::as_str) {
        Some("transformation") => match Transform::parse(name) {
            Some(transform) => {
                let mut output = bytes;
                let ret = transform.apply(&mut output, None);
                (Some(ret), Some(output), Vec::<String>::new())
            }
            None => (None, None, vec!["unknown transformation".into()]),
        },
        Some("operator") => match predicate::parse(name, param) {
            Ok(Some(predicate)) => {
                let result = predicate::evaluate(&predicate, &bytes);
                (Some(result.matched), None, Vec::<String>::new())
            }
            Ok(None) => (None, None, vec!["operator not implemented by candidate unit API".into()]),
            Err(error) => (None, None, vec![error.to_string()]),
        },
        _ => (None, None, vec!["unsupported unit mode".into()]),
    };
    let mut observation = json!({"status":if errors.is_empty(){"observed"}else{"execution_error"},"errors":errors,"provenance":{"adapter":"candidate_unit","api":"public builtins","resources_supported":false,"flags_supported":false,"capture_supported":false}});
    if let Some(value) = ret { observation["ret"] = json!(value); }
    if let Some(value) = output { observation["output"] = json!(value); }
    observation
}

fn execution_error(message: &str) -> Value {
    json!({"status":"execution_error","errors":[{"display":message}],"provenance":{"adapter":"candidate_unit"}})
}

fn main() {
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let result = std::panic::catch_unwind(|| serde_json::from_str::<Value>(&line).map(|row| run(&row)));
        match result {
            Ok(Ok(observation)) => println!("{}", json!({"side":"implementation","observation":observation})),
            Ok(Err(error)) => println!("{}", json!({"side":"implementation","observation":execution_error(&error.to_string())})),
            Err(_) => println!("{}", json!({"side":"implementation","observation":execution_error("candidate invocation panicked")})),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::run;
    use serde_json::json;

    #[test]
    fn invokes_transformation_on_exact_byte_array() {
        let result = run(&json!({"mode":"transformation","name":"lowercase","param":"",
            "input":{"bytes":[65,0,66]},"invoke":true}));
        assert_eq!(result["ret"], true);
        assert_eq!(result["output"], json!([97, 0, 98]));
        assert_eq!(result["status"], "observed");
    }

    #[test]
    fn invokes_predicate_without_inventing_output() {
        let result = run(&json!({"mode":"operator","name":"contains","param":"needle",
            "input":{"bytes":b"a needle".to_vec()},"invoke":true}));
        assert_eq!(result["ret"], true);
        assert!(result.get("output").is_none());
    }

    #[test]
    fn rejects_malformed_bytes_and_honors_invoke_flag() {
        let malformed = run(&json!({"mode":"transformation","name":"lowercase",
            "input":{"bytes":[256]},"invoke":true}));
        assert_eq!(malformed["status"], "execution_error");
        let skipped = run(&json!({"mode":"transformation","name":"lowercase",
            "input":{"bytes":[]},"invoke":false}));
        assert_eq!(skipped["status"], "not_invoked");
    }
}
