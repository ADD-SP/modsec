//! Scratch-side adapter for invoking the candidate's public unit primitives.
//! Build against the separately supplied candidate checkout; this file is not
//! linked into or distributed with the candidate engine.
use modsec::builtins::{operator::predicate, transformation::Transform};
use serde_json::{json, Value};
use std::io::{self, BufRead};

fn run(row: &Value) -> Value {
    let unit = &row["unit"];
    let bytes: Vec<u8> = unit["input"]["bytes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .filter_map(|n| u8::try_from(n).ok())
        .collect();
    let name = unit["name"].as_str().unwrap_or("").as_bytes();
    let param = unit["param"].as_str().unwrap_or("").as_bytes();
    let (ret, output, errors) = match unit["mode"].as_str() {
        Some("transformation") => match Transform::parse(name) {
            Some(transform) => {
                let mut output = bytes;
                transform.apply(&mut output, None);
                (Some(true), Some(output), Vec::<String>::new())
            }
            None => (None, None, vec!["unknown transformation".into()]),
        },
        Some("operator") => match predicate::parse(name, param) {
            Ok(Some(predicate)) => {
                let result = predicate::evaluate(&predicate, &bytes);
                (Some(result.matched), Some(Vec::new()), Vec::<String>::new())
            }
            Ok(None) => (None, None, vec!["operator not implemented by candidate unit API".into()]),
            Err(error) => (None, None, vec![error.to_string()]),
        },
        _ => (None, None, vec!["unsupported unit mode".into()]),
    };
    let mut observation = json!({"errors":errors,"provenance":{"adapter":"candidate_unit","api":"public builtins"}});
    if let Some(value) = ret { observation["ret"] = json!(value); }
    if let Some(value) = output { observation["output"] = json!(value); }
    observation
}

fn main() {
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let result = std::panic::catch_unwind(|| serde_json::from_str::<Value>(&line).map(|row| run(&row)));
        match result {
            Ok(Ok(observation)) => println!("{}", json!({"side":"implementation","observation":observation})),
            Ok(Err(error)) => println!("{}", json!({"side":"implementation","observation":{"status":"execution_error","errors":[{"display":error.to_string()}],"provenance":{"adapter":"candidate_unit"}}})),
            Err(_) => println!("{}", json!({"side":"implementation","observation":{"status":"execution_error","errors":[{"display":"candidate invocation panicked"}],"provenance":{"adapter":"candidate_unit"}}})),
        }
    }
}
