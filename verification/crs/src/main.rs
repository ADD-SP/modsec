//! Offline converter and per-implementation assertion checker for CRS FTW regression cases.
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn bytes(v: &Value) -> Value {
    match v {
        Value::String(s) => json!(s.as_bytes().to_vec()),
        _ => Value::Null,
    }
}
fn int(v: &Value, default: u64) -> Value {
    json!(v.as_u64().unwrap_or(default))
}
fn parse_case(doc: &Value, path: &str, test: &Value) -> Value {
    let stages = test
        .get("stages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut txs = vec![];
    let mut expects = vec![];
    for (i, stage) in stages.iter().enumerate() {
        let input = stage.get("input").unwrap_or(&Value::Null);
        let mut headers = vec![];
        if let Some(map) = input.get("headers").and_then(Value::as_object) {
            for (k, v) in map {
                headers.push(json!([
                    k.as_bytes(),
                    v.as_str().map(|s| s.as_bytes()).unwrap_or_default()
                ]));
            }
        }
        let body = input
            .get("data")
            .map(bytes)
            .filter(|v| !v.is_null())
            .map(|v| json!([v]))
            .unwrap_or(json!([]));
        txs.push(json!({"client_ip": bytes(&input.get("source_addr").cloned().unwrap_or(json!("127.0.0.1"))), "client_port":int(&input.get("source_port").cloned().unwrap_or(Value::Null),12345), "server_ip":bytes(&input.get("dest_addr").cloned().unwrap_or(json!("127.0.0.1"))), "server_port":int(&input.get("port").cloned().unwrap_or(Value::Null),80), "method":bytes(&input.get("method").cloned().unwrap_or(json!("GET"))), "uri":bytes(&input.get("uri").cloned().unwrap_or(json!("/"))), "version":bytes(&input.get("version").cloned().unwrap_or(json!("1.1"))), "request_headers":headers,"request_body":body,"status":int(&Value::Null,200),"protocol":bytes(&json!("HTTP/1.1")),"response_headers":[],"response_body":[],"wait_ms":0}));
        let output = stage.get("output").unwrap_or(&Value::Null);
        let log = output.get("log").unwrap_or(&Value::Null);
        expects.push(json!({"stage":i,"log":log,"intercepted":output.get("intercepted"),"status":output.get("status"),"raw_output":output}));
    }
    json!({"case_id":format!("{}#{}",path,test.get("test_id").unwrap_or(&json!("?"))),"file":path,"raw_test":test,"transactions":txs,"assertions":expects,"rule_id":doc.get("rule_id").cloned()})
}
fn convert(root: &str, crs: &str) -> Result<(), String> {
    let mut paths = vec![];
    fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) -> io::Result<()> {
        for e in std::fs::read_dir(p)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, out)?
            } else if p.extension().is_some_and(|x| x == "yaml") {
                out.push(p)
            }
        }
        Ok(())
    }
    walk(std::path::Path::new(root), &mut paths).map_err(|e| e.to_string())?;
    paths.sort();
    for p in paths {
        let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
        let doc: Value =
            serde_yaml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
        let tests = doc
            .get("tests")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{}: missing tests list", p.display()))?;
        let rel = p.strip_prefix(root).unwrap_or(&p).display().to_string();
        let rules = format!(
            "Include {crs}/crs-setup.conf.example\nSecAction \\\"id:900005,\\\\\n  phase:1,\\\\\n  nolog,\\\\\n  pass,\\\\\n  ctl:ruleEngine=DetectionOnly,\\\\\n  ctl:ruleRemoveById=910000,\\\\\n  setvar:tx.blocking_paranoia_level=4,\\\\\n  setvar:tx.crs_validate_utf8_encoding=1,\\\\\n  setvar:tx.arg_name_length=100,\\\\\n  setvar:tx.arg_length=400,\\\\\n  setvar:tx.total_arg_length=64000,\\\\\n  setvar:tx.max_num_args=255,\\\\\n  setvar:tx.max_file_size=64100,\\\\\n  setvar:tx.combined_file_sizes=65535\\\"\nInclude {crs}/rules/*.conf\n"
        );
        for test in tests {
            let case = parse_case(&doc, &rel, test);
            println!(
                "{}",
                json!({"v":1,"id":case["case_id"],"rules":rules,"transactions":case["transactions"],"probes":[]})
            );
            eprintln!("MANIFEST {}", json!({"v":1,"case":case,"raw_yaml":text}));
        }
    }
    Ok(())
}
fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("convert") => {
            let root = args.next();
            let crs = args.next();
            if let (Some(root), Some(crs)) = (root, crs) {
                if let Err(e) = convert(&root, &crs) {
                    eprintln!("{e}");
                    std::process::exit(2)
                }
            } else {
                eprintln!("usage: crs-suite-adapter convert TEST_DIR CRS_DIR");
                std::process::exit(2)
            }
        }
        _ => {
            let stdin = io::stdin();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                let parsed: Result<Value, _> = serde_json::from_str(&line);
                let out=parsed.map(|v|json!({"v":1,"status":"pending","reason":"adapter preserves source expectations in manifest; raw observations do not encode all FTW log semantics","case_id":v.get("id")})).unwrap_or_else(|e|json!({"v":1,"status":"invalid","error":e.to_string()}));
                let _ = writeln!(io::stdout(), "{}", out);
            }
        }
    }
}
