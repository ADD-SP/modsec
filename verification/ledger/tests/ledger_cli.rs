use std::io::Write;
use std::process::{Command, Stdio};

fn run_ledger(lines: &[serde_json::Value]) -> std::process::Output {
    let binary = std::env::var("CARGO_BIN_EXE_case-ledger").unwrap();
    let mut child = Command::new(binary)
        .arg("ledger")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    child.wait_with_output().unwrap()
}

fn run_raw(input: &str, ledger: bool) -> std::process::Output {
    let binary = std::env::var("CARGO_BIN_EXE_case-ledger").unwrap();
    let mut command = Command::new(binary);
    if ledger {
        command.arg("ledger");
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn duplicate_keys_are_rejected_at_every_json_depth_in_both_modes() {
    let case = run_raw(
        r#"{"v":1,"id":"a","rules":"x","rules":"y","transactions":[]}"#,
        false,
    );
    assert!(!case.status.success());

    let top_level = run_raw(
        r#"{"v":1,"rules":"{}","transactions":[],"probes":[],"probes":[]}"#,
        false,
    );
    assert!(!top_level.status.success());

    let envelope = run_raw(
        r#"{"case":{"v":1,"rules":"{}","transactions":[]},"generator":"g","generator_params":{"nested":{"x":1,"x":2}},"seed":1,"input_ref":"in","verdicts":[]}"#,
        true,
    );
    assert!(!envelope.status.success());

    let verdict = run_raw(
        r#"{"case":{"v":1,"rules":"{}","transactions":[]},"generator":"g","generator_params":{},"seed":1,"input_ref":"in","verdicts":[{"tool":"t","applicable":true,"compared":true,"complete":true,"outcome":"accept","input_ref":"in","output_ref":"out","tool":"u"}]}"#,
        true,
    );
    assert!(!verdict.status.success());
    assert!(!String::from_utf8_lossy(&verdict.stdout).contains("\"type\":\"summary\""));
}

fn record(
    id: &str,
    generator: &str,
    tool: &str,
    outcome: &str,
    complete: bool,
) -> serde_json::Value {
    serde_json::json!({
        "case": {"v":1,"id":id,"rules":"{}","transactions":[{}]},
        "generator":generator,"generator_params":{"mode":"fixture"},"seed":9,"shard":"0/2","input_ref":format!("artifact://{id}"),
        "verdicts":[{"tool":tool,"applicable":true,"compared":true,"complete":complete,
            "outcome":outcome,"input_ref":format!("artifact://input/{id}/{tool}"),
            "output_ref":format!("artifact://output/{id}/{tool}")}]
    })
}

#[test]
fn ledger_joins_split_tools_deduplicates_retries_and_reports_disagreement() {
    let mut retry = record("retry-id", "gen-a/1", "candidate/1", "accept", false);
    retry["case"].as_object_mut().unwrap().remove("id");
    let output = run_ledger(&[
        record("left-id", "gen-a/1", "reference/1", "accept", true),
        record("right-id", "gen-b/1", "candidate/1", "reject", true),
        retry,
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<serde_json::Value> = lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        rows.iter()
            .filter(|row| row["type"] == "provenance")
            .count(),
        3
    );
    assert_eq!(
        rows.iter().filter(|row| row["type"] == "mismatch").count(),
        1
    );
    assert_eq!(rows.last().unwrap()["distinct_inputs"], 1);
    assert_eq!(rows.last().unwrap()["eligible_distinct_inputs"], 1);
    assert_eq!(rows.last().unwrap()["mismatch_count"], 1);
}

#[test]
fn asymmetric_complete_comparison_is_not_eligible() {
    let output = run_ledger(&[record("same", "gen/1", "reference/1", "accept", true), {
        let mut candidate = record("same", "gen/1", "candidate/1", "accept", true);
        candidate["verdicts"][0]["applicable"] = serde_json::Value::Bool(false);
        candidate
    }]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(rows.last().unwrap()["distinct_inputs"], 1);
    assert_eq!(rows.last().unwrap()["eligible_distinct_inputs"], 0);
    assert_eq!(rows.last().unwrap()["mismatch_count"], 0);
}

#[test]
fn duplicate_ids_do_not_collapse_distinct_inputs() {
    let mut other = record("shared", "gen/1", "reference/1", "accept", true);
    other["case"]["rules"] = serde_json::Value::String("different rules".into());
    let output = run_ledger(&[
        record("shared", "gen/1", "reference/1", "accept", true),
        other,
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(rows.last().unwrap()["distinct_inputs"], 2);
    assert_eq!(rows.last().unwrap()["eligible_distinct_inputs"], 0);
}

#[test]
fn malformed_verdict_is_rejected_without_completion_summary() {
    let mut malformed = record("x", "gen/1", "tool/1", "accept", true);
    malformed["verdicts"][0]
        .as_object_mut()
        .unwrap()
        .remove("output_ref");
    let output = run_ledger(&[malformed]);
    assert!(!output.status.success());
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("\"type\":\"summary\"")
    );
}

#[test]
fn missing_generator_parameters_and_duplicate_tool_verdicts_fail_closed() {
    let mut missing_params = record("x", "gen/1", "tool/1", "accept", true);
    missing_params
        .as_object_mut()
        .unwrap()
        .remove("generator_params");
    let output = run_ledger(&[missing_params]);
    assert!(!output.status.success());
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("\"type\":\"summary\"")
    );

    let mut duplicate = record("y", "gen/1", "tool/1", "accept", true);
    let verdict = duplicate["verdicts"][0].clone();
    duplicate["verdicts"].as_array_mut().unwrap().push(verdict);
    let output = run_ledger(&[duplicate]);
    assert!(!output.status.success());
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("\"type\":\"summary\"")
    );
}

#[test]
fn invalid_verdict_flags_and_empty_outcome_are_rejected() {
    let mut invalid_flag = record("flags", "gen/1", "tool/1", "accept", true);
    invalid_flag["verdicts"][0]["compared"] = serde_json::Value::String("yes".into());
    let output = run_ledger(&[invalid_flag]);
    assert!(!output.status.success());

    let empty_outcome = record("outcome", "gen/1", "tool/1", "", true);
    let output = run_ledger(&[empty_outcome]);
    assert!(!output.status.success());
}
