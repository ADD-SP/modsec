use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

fn worker(path: &std::path::Path, side: &str) {
    let script = format!(
        r#"#!/usr/bin/env python3
import json,sys
side={side:?}
for line in sys.stdin:
 c=json.loads(line); rules=c['rules']; rules=bytes(rules).decode('latin1') if isinstance(rules,list) else rules; tx=c['transactions']
 active='TRIGGER' in rules and any(t.get('marker')=='keep' for t in tx)
 rule=('actual' if side=='actual' else 'reference') if active else 'same'
 print(json.dumps({{'load':'accept','reason':'','transactions':[{{'logs':[{{'rule':rule,'message':'stable'}}] if t.get('marker')=='keep' else [],'phases':[{{'phase':'RequestHeaders','result':'ok','probes':[]}}]}} for t in tx]}}),flush=True)
"#
    );
    fs::write(path, script).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run_cli(input: &Value, fail_worker: bool) -> (Value, Value) {
    let dir = std::env::temp_dir().join(format!(
        "slate-ddmin-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let a = dir.join("actual.py");
    let r = dir.join("reference.py");
    worker(&a, "actual");
    worker(&r, "reference");
    if fail_worker {
        fs::write(&a, "#!/usr/bin/env python3\nimport sys\nfor line in sys.stdin: print('{\\\"error\\\":\\\"worker failed\\\"}', flush=True)\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&a, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let evidence = dir.join("evidence");
    let mut child = Command::new(std::env::var("CARGO_BIN_EXE_slate-diff").unwrap())
        .arg(&a)
        .arg(&r)
        .arg(&evidence)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{input}").unwrap();
    let output = child.wait_with_output().unwrap();
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    let evidence = fs::read_dir(evidence)
        .unwrap()
        .next()
        .map(|entry| {
            let bytes = fs::read(entry.unwrap().path()).unwrap();
            serde_json::from_slice(&bytes).unwrap()
        })
        .unwrap_or(Value::Null);
    let _ = fs::remove_dir_all(dir);
    (status, evidence)
}

#[test]
fn executable_ddmin_removes_noise_and_replays_same_rule_discrepancy() {
    let input = json!({"v":1,"id":"opaque","rules":"UNRELATED-TRIGGER-NOISE","transactions":[
        {"marker":"keep"},{"marker":"noise"},{"marker":"unrelated"}]});
    let (status, evidence) = run_cli(&input, false);
    assert_eq!(status["status"], "difference", "{status}");
    assert!(evidence["signature"].as_str().unwrap().contains("actual"));
    assert!(
        evidence["signature"]
            .as_str()
            .unwrap()
            .contains("reference")
    );
    let reduced = &evidence["minimized_case"];
    assert_eq!(reduced["transactions"], json!([{"marker":"keep"}]));
    let bytes: Vec<u8> = reduced["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap() as u8)
        .collect();
    assert_eq!(bytes, b"TRIGGER");
    assert_eq!(
        evidence["minimized_actual_raw"]["transactions"][0]["logs"][0]["rule"],
        "actual"
    );
    assert_eq!(
        evidence["minimized_reference_raw"]["transactions"][0]["logs"][0]["rule"],
        "reference"
    );
    assert!(evidence["actual_normalized"].is_object());
    assert!(evidence["reference_normalized"].is_object());
}

#[test]
fn executable_ddmin_rejects_worker_errors_and_changed_rejection_signature() {
    let input = json!({"v":1,"id":"error","rules":"TRIGGER","transactions":[{"marker":"keep"}]});
    let (status, _) = run_cli(&input, true);
    assert_eq!(status["status"], "adapter_error");
}
