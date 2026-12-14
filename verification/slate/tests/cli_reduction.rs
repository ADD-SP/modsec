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
 envelope=json.loads(line); dispatch_id=envelope['dispatch_id']; c=envelope['case']; rules=c['rules']; rules=bytes(rules).decode('latin1') if isinstance(rules,list) else rules; tx=c['transactions']
 active='TRIGGER' in rules and any(t.get('marker')=='keep' for t in tx)
 rule=('actual' if side=='actual' else 'reference') if active else 'same'
 print(json.dumps({{'dispatch_id':dispatch_id,'load':'accept','reason':'','phase_schema':2,'audit_enabled':False,'transactions':[{{'transaction_id':f'slate-tx-{{i}}','audit':None,'audit_error':'disabled','logs':[{{'rule':rule,'message':'stable','disruptive':False}}] if t.get('marker')=='keep' else [],'intervention':None,'phases':[{{'phase':p,'result':'ok','probes':[]}} for p in ['Connection','Uri','RequestHeaders']]}} for i,t in enumerate(tx)]}}),flush=True)
"#
    );
    fs::write(path, script).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn run_cli(input: &Value, fail_worker: bool) -> (Value, Value) {
    let dir = std::env::temp_dir().join(format!(
        "slate ddmin-{}-{}",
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
        fs::write(
            &a,
            "#!/usr/bin/env python3
import json,sys
for line in sys.stdin:
            envelope=json.loads(line); print(json.dumps({'dispatch_id':envelope['dispatch_id'],'error':'worker failed'}),flush=True)
",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&a, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let evidence = dir.join("evidence");
    let mut child = Command::new(std::env::var("CARGO_BIN_EXE_slate-diff").unwrap())
        .arg(serde_json::to_string(&[a.to_string_lossy().into_owned()]).unwrap())
        .arg(serde_json::to_string(&[r.to_string_lossy().into_owned()]).unwrap())
        .arg(&evidence)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{input}").unwrap();
    let output = child.wait_with_output().unwrap();
    let status: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "slate-diff emitted invalid/empty JSON ({error}); exit: {}; stdout: {}; stderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    assert_eq!(
        output.status.success(),
        status["status"] != "adapter_error",
        "exit status and reported outcome disagree; exit: {}; stdout: {}; stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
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

#[test]
fn executable_ddmin_preserves_rejection_reason_and_rejects_replacement_reason() {
    let dir = std::env::temp_dir().join(format!(
        "slate-reject-ddmin-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let make = |path: &std::path::Path, side: &str| {
        let script = format!(
            r#"#!/usr/bin/env python3
import json,sys
side={side:?}
for line in sys.stdin:
 envelope=json.loads(line); c=envelope['case']; b=c['rules']; b=bytes(b).decode('latin1') if isinstance(b,list) else b
 if 'KEEP' in b: result={{'load':'reject','reason':('alpha' if side=='actual' else 'beta'),'phase_schema':2,'audit_enabled':False,'transactions':[]}}
 else: result={{'load':'accept','reason':'','phase_schema':2,'audit_enabled':False,'transactions':[]}}
 result['dispatch_id']=envelope['dispatch_id']
 print(json.dumps(result),flush=True)
"#
        );
        fs::write(path, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    };
    let a = dir.join("actual.py");
    let r = dir.join("reference.py");
    make(&a, "actual");
    make(&r, "reference");
    let evidence_dir = dir.join("evidence");
    let input = json!({"v":1,"id":"reject","rules":"NOISE-KEEP-TAIL","transactions":[]});
    let mut child = Command::new(std::env::var("CARGO_BIN_EXE_slate-diff").unwrap())
        .arg(serde_json::to_string(&[a.to_string_lossy().into_owned()]).unwrap())
        .arg(serde_json::to_string(&[r.to_string_lossy().into_owned()]).unwrap())
        .arg(&evidence_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{input}").unwrap();
    let output = child.wait_with_output().unwrap();
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["status"], "difference", "{status}");
    let evidence_path = fs::read_dir(&evidence_dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let evidence: Value = serde_json::from_slice(&fs::read(evidence_path).unwrap()).unwrap();
    assert_eq!(evidence["minimized_rules_bytes"], json!(b"KEEP"));
    assert_eq!(evidence["minimized_actual_raw"]["reason"], "alpha");
    assert_eq!(evidence["minimized_reference_raw"]["reason"], "beta");
    assert!(evidence["signature"].as_str().unwrap().contains("alpha"));
    assert!(evidence["signature"].as_str().unwrap().contains("beta"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn evidence_directory_collision_is_rejected_without_overwrite() {
    let dir = std::env::temp_dir().join(format!(
        "slate-collision-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let a = dir.join("actual adapter.py");
    let r = dir.join("reference adapter.py");
    worker(&a, "actual");
    worker(&r, "reference");
    let evidence = dir.join("reserved evidence");
    fs::create_dir(&evidence).unwrap();
    let sentinel = evidence.join("sentinel");
    fs::write(&sentinel, b"keep").unwrap();
    let output = Command::new(std::env::var("CARGO_BIN_EXE_slate-diff").unwrap())
        .arg(serde_json::to_string(&[a.to_string_lossy().into_owned()]).unwrap())
        .arg(serde_json::to_string(&[r.to_string_lossy().into_owned()]).unwrap())
        .arg(&evidence)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(fs::read(sentinel).unwrap(), b"keep");
    fs::remove_dir_all(dir).unwrap();
}
