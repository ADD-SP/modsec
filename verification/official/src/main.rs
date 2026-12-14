//! Converts official regression JSON files into the v1 batch transport.
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, BufWriter, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

const MAX_REFERENCE_RESTARTS: usize = 3;

fn is_transport_failure(status: &str) -> bool {
    matches!(
        status,
        "write_error" | "read_error" | "child_died" | "protocol_error" | "timeout"
    )
}

fn reference_failure_observation(failure: &TransportFailure) -> Value {
    let transport = is_transport_failure(&failure.status);
    json!({
        "errors": [{"display": failure.reason}],
        "provenance": {"executor": "unit_reference", "transport_error": transport,
            "transport_status": if transport { Some(failure.status.as_str()) } else { None }},
        "status": if transport { "execution_error" } else { failure.status.as_str() }
    })
}

#[derive(Debug)]
enum Ordered {
    Null,
    Bool(bool),
    Number(serde_json::Number),
    String(String),
    Seq(Vec<Ordered>),
    Obj(Vec<(String, Ordered)>),
}
impl<'de> Deserialize<'de> for Ordered {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Ordered;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a JSON value")
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Ordered, E> {
                Ok(Ordered::Null)
            }
            fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Ordered, E> {
                Ok(Ordered::Bool(v))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Ordered, E> {
                Ok(Ordered::Number(v.into()))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Ordered, E> {
                Ok(Ordered::Number(v.into()))
            }
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Ordered, E> {
                serde_json::Number::from_f64(v)
                    .map(Ordered::Number)
                    .ok_or_else(|| E::custom("invalid number"))
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Ordered, E> {
                Ok(Ordered::String(v.into()))
            }
            fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Ordered, E> {
                Ok(Ordered::String(v))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Ordered, A::Error> {
                let mut v = Vec::new();
                while let Some(x) = a.next_element()? {
                    v.push(x)
                }
                Ok(Ordered::Seq(v))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Ordered, A::Error> {
                let mut v = Vec::new();
                while let Some((k, x)) = a.next_entry()? {
                    v.push((k, x))
                }
                Ok(Ordered::Obj(v))
            }
        }
        d.deserialize_any(V)
    }
}
impl Ordered {
    fn get(&self, key: &str) -> Option<&Ordered> {
        match self {
            Self::Obj(v) => v.iter().rev().find(|(k, _)| k == key).map(|x| &x.1),
            _ => None,
        }
    }
    fn str(&self) -> Option<&str> {
        if let Self::String(s) = self {
            Some(s)
        } else {
            None
        }
    }
    fn arr(&self) -> Option<&[Ordered]> {
        if let Self::Seq(v) = self {
            Some(v)
        } else {
            None
        }
    }
    fn validate_regression(&self, path: &str, case_index: usize) -> Result<(), String> {
        let context = |field: &str| format!("{path} case {case_index} field {field}");
        for key in ["request", "response", "client", "server", "expected"] {
            if let Some(value) = self.get(key)
                && !matches!(value, Self::Obj(_))
            {
                return Err(format!("{} must be an object", context(key)));
            }
        }
        if let Some(rules) = self.get("rules") {
            let values = rules
                .arr()
                .ok_or_else(|| format!("{} must be an array", context("rules")))?;
            if values.iter().any(|v| v.str().is_none()) {
                return Err(format!("{} entries must be strings", context("rules")));
            }
        }
        for parent in ["request", "response"] {
            let Some(object) = self.get(parent) else {
                continue;
            };
            {
                let key = "body";
                if let Some(value) = object.get(key) {
                    let values = value.arr().ok_or_else(|| {
                        format!("{} must be an array", context(&format!("{parent}.{key}")))
                    })?;
                    if values.iter().any(|v| v.str().is_none()) {
                        return Err(format!(
                            "{} entries must be strings",
                            context(&format!("{parent}.{key}"))
                        ));
                    }
                }
            }
            if let Some(headers) = object.get("headers") {
                match headers {
                    Self::Obj(values) if values.iter().all(|(_, v)| v.str().is_some()) => {},
                    Self::Seq(values) if values.iter().all(|v| matches!(v, Self::Seq(pair) if pair.len() == 2 && pair.iter().all(|x| x.str().is_some()))) => {},
                    _ => return Err(format!("{} must contain string header names and values", context(&format!("{parent}.headers")))),
                }
            }
            for (key, kind) in [
                ("method", "string"),
                ("uri", "string"),
                ("http_version", "string"),
                ("protocol", "string"),
                ("status", "number"),
            ] {
                if let Some(value) = object.get(key) {
                    let valid = match kind {
                        "string" => value.str().is_some(),
                        _ => matches!(value, Self::Number(_)),
                    };
                    if !valid {
                        return Err(format!(
                            "{} must be a {kind}",
                            context(&format!("{parent}.{key}"))
                        ));
                    }
                }
            }
        }
        for parent in ["client", "server"] {
            if let Some(object) = self.get(parent) {
                for (key, kind) in [("ip", "string"), ("port", "number")] {
                    if let Some(value) = object.get(key) {
                        let valid = if kind == "string" {
                            value.str().is_some()
                        } else {
                            matches!(value, Self::Number(_))
                        };
                        if !valid {
                            return Err(format!(
                                "{} must be a {kind}",
                                context(&format!("{parent}.{key}"))
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }
    fn json(&self) -> Value {
        match self {
            Self::Null => Value::Null,
            Self::Bool(x) => json!(x),
            Self::Number(x) => json!(x),
            Self::String(x) => json!(x),
            Self::Seq(xs) => Value::Array(xs.iter().map(Self::json).collect()),
            Self::Obj(xs) => Value::Array(xs.iter().map(|(k, v)| json!([k, v.json()])).collect()),
        }
    }
    fn strings(&self) -> Vec<String> {
        self.arr()
            .unwrap_or(&[])
            .iter()
            .filter_map(|x| x.str().map(str::to_owned))
            .collect()
    }
    fn headers(&self) -> Vec<[String; 2]> {
        match self {
            Self::Obj(v) => v
                .iter()
                .map(|(k, x)| [k.clone(), x.str().unwrap_or("").to_owned()])
                .collect(),
            Self::Seq(v) => v
                .iter()
                .filter_map(|x| {
                    let p = x.arr()?;
                    Some([p.first()?.str()?.to_owned(), p.get(1)?.str()?.to_owned()])
                })
                .collect(),
            _ => vec![],
        }
    }
}
fn field(x: &Ordered, k: &str, default: Value) -> Value {
    x.get(k).map(Ordered::json).unwrap_or(default)
}
fn case(file: &str, n: usize, t: &Ordered, raw: &str) -> Result<Value, String> {
    t.validate_regression(file, n)?;
    let req = t.get("request").unwrap_or(&Ordered::Null);
    let resp = t.get("response").unwrap_or(&Ordered::Null);
    let client = t.get("client").unwrap_or(&Ordered::Null);
    let server = t.get("server").unwrap_or(&Ordered::Null);
    let rules = t
        .get("rules")
        .map(Ordered::strings)
        .unwrap_or_default()
        .join("\n");
    let mut cfg = rules;
    if !cfg.ends_with('\n') {
        cfg.push('\n')
    }
    let expected = t.get("expected").unwrap_or(&Ordered::Null);
    let supported = [
        "audit_log",
        "debug_log",
        "error_log",
        "http_code",
        "redirect_url",
        "parser_error",
    ];
    let assertions=match expected {Ordered::Obj(xs)=>xs.iter().map(|(key,v)|json!({"path":format!("expected.{key}"),"expected":v.json(),"reference":{"observed":null,"assertion":"pending"},"implementation":{"observed":null,"assertion":"pending"},"scope":if supported.contains(&key.as_str()){"observable"}else{"pending_unsupported_expected_member"},"compatibility":"pending"})).collect::<Vec<_>>(),_=>vec![]};
    let req_body = req.get("body").map(Ordered::strings).unwrap_or_default();
    let resp_body = resp.get("body").map(Ordered::strings).unwrap_or_default();
    // The official regression harness rewrites every Content-Length to the
    // joined body length, or appends one when absent (unless chunked).
    let req_headers = harness_headers(req.get("headers"), &req_body);
    let resp_headers = harness_headers(resp.get("headers"), &resp_body);
    let tx = json!({"client_ip":field(client,"ip",json!("127.0.0.1")),"client_port":field(client,"port",json!(12345)),"server_ip":field(server,"ip",json!("127.0.0.1")),"server_port":field(server,"port",json!(80)),"method":field(req,"method",json!("GET")),"uri":field(req,"uri",json!("/")),"version":field(req,"http_version",json!("1.1")),"request_headers":req_headers,"request_body":req_body,"status":field(resp,"status",json!(200)),"protocol":field(resp,"protocol",json!("HTTP/1.1")),"response_headers":resp_headers,"response_body":resp_body,"wait_ms":0});
    Ok(
        json!({"v":1,"id":format!("{file}#{n}"),"rules":cfg,"transactions":[tx],"original":{"test":t.json(),"source_file":file,"source_ref":file,"source_utf8":raw,"source_byte_len":raw.len(),"applicability":{"enabled":field(t,"enabled",json!(1)),"version_min":field(t,"version_min",json!(0)),"version_max":field(t,"version_max",json!(u64::MAX))},"assertions":assertions},"ledger":{"reference":{"status":"pending","errors":[],"provenance":null},"implementation":{"status":"pending","errors":[],"provenance":null},"assertions":assertions,"compatibility":"pending","note":"Adapter imports assertions only; per-side observations remain pending until executed."}}),
    )
}
fn harness_headers(headers: Option<&Ordered>, body: &[String]) -> Vec<[String; 2]> {
    let mut headers = headers.map(Ordered::headers).unwrap_or_default();
    let chunked = headers.iter().any(|[k, v]| {
        k.eq_ignore_ascii_case("transfer-encoding") && v.eq_ignore_ascii_case("chunked")
    });
    if !chunked {
        let length = body.iter().map(String::len).sum::<usize>().to_string();
        let mut found = false;
        for [key, value] in &mut headers {
            if key.eq_ignore_ascii_case("content-length") {
                *value = length.clone();
                found = true;
            }
        }
        if !found {
            headers.push(["Content-Length".into(), length]);
        }
    }
    headers
}
// The upstream unit harness invokes Operator::evaluate or Transformation::transform
// directly; putting either behind a SecRule would change the tested contract.
fn decode_unit_bytes(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if i + 2 < b.len() && b[i] == b'\\' && (b[i + 1] == b'x' || b[i + 1] == b'u') {
            let n = if b[i + 1] == b'x' { 2 } else { 4 };
            if i + 2 + n <= b.len()
                && b[i + 2..i + 2 + n].iter().all(u8::is_ascii_hexdigit)
                && let Ok(v) = u32::from_str_radix(&s[i + 2..i + 2 + n], 16)
            {
                // The upstream C++ implementation replaces \xHH/\uHHHH with one char,
                // retaining only its low byte; mirror this rather than Unicode decoding.
                out.push((v & 255) as u8);
                i += 2 + n;
                continue;
            }
        }
        let c = s[i..].chars().next().unwrap_or('\0');
        let mut buf = [0; 4];
        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        i += c.len_utf8();
    }
    out
}
fn unit_case(file: &str, n: usize, t: &Ordered, raw: &str) -> Value {
    let get = |k: &str| t.get(k);
    let typ = get("type").and_then(Ordered::str).unwrap_or("");
    let name = get("name").and_then(Ordered::str).unwrap_or("");
    let input = get("input").and_then(Ordered::str).unwrap_or("");
    let expected_output = get("output").and_then(Ordered::str).unwrap_or("");
    let decoded_input = decode_unit_bytes(input);
    let decoded_output = decode_unit_bytes(expected_output);
    let expected_ret = get("ret")
        .map(Ordered::json)
        .or_else(|| (typ == "op").then_some(json!(0)));
    let mut assertions = vec![
        json!({"path":"ret","expected":expected_ret,"reference":{"observed":null,"assertion":"pending"},"implementation":{"observed":null,"assertion":"pending"},"scope":if typ == "tfn" {"pending_unasserted_transformation_return"} else {"observable"},"compatibility":"pending"}),
    ];
    // Upstream checks operator output only when capture is enabled or an
    // expected output is non-empty. Transformations always compare output.
    if typ == "tfn"
        || get("capture")
            .and_then(|v| match v {
                Ordered::Number(n) => n.as_i64(),
                _ => None,
            })
            .unwrap_or(0)
            != 0
        || !decoded_output.is_empty()
    {
        assertions.push(json!({"path":"output","expected_bytes":decoded_output,"reference":{"observed":null,"assertion":"pending"},"implementation":{"observed":null,"assertion":"pending"},"scope":"observable","compatibility":"pending"}));
    }
    let mode = if typ == "op" {
        "operator"
    } else if typ == "tfn" {
        "transformation"
    } else {
        "unsupported"
    };
    json!({"v":1,"id":format!("{file}#{n}"),"rules":"","transactions":[],"unit":{"mode":mode,"name":name,"param":get("param").and_then(Ordered::str).unwrap_or(""),"input":{"bytes":decoded_input},"resources":get("resource").map(Ordered::json),"flags":{"libinjection_override":get("libinjection_override").map(Ordered::json)},"capture":get("capture").map(Ordered::json),"invoke":true,"original_type":typ},"original":{"test":t.json(),"source_file":file,"source_ref":file,"source_byte_len":raw.len(),"decoded_expected_output":decoded_output,"decoded_input":decoded_input},"ledger":{"reference":{"status":"pending","ret":null,"output":null,"errors":[],"provenance":null},"implementation":{"status":"pending","ret":null,"output":null,"errors":[],"provenance":null},"assertions":assertions,"compatibility":"pending","note":if mode=="unsupported"{"Unsupported official unit type; retained, requires adapter support."}else{"Direct operator/transformation invocation required; observations pending until each side executes."}}})
}
fn convert(path: &str, raw: &str) -> Result<Vec<Value>, String> {
    let roots: Vec<Ordered> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    roots
        .iter()
        .enumerate()
        .map(|(i, t)| case(path, i, t, raw))
        .collect::<Result<Vec<_>, _>>()
}
fn convert_unit(path: &str, raw: &str) -> Result<Vec<Value>, String> {
    let roots: Vec<Ordered> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    Ok(roots
        .iter()
        .enumerate()
        .map(|(i, t)| unit_case(path, i, t, raw))
        .collect())
}
fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|x| x == "--join-report") {
        args.remove(0);
        if args.len() != 3 {
            eprintln!(
                "usage: official-adapter --join-report REFERENCE.jsonl IMPLEMENTATION.jsonl OUTPUT.jsonl"
            );
            std::process::exit(2);
        }
        if let Err(e) = join_report(&args[0], &args[1], &args[2]) {
            eprintln!("join-report: {e}");
            std::process::exit(1);
        }
        return;
    }
    if args.first().is_some_and(|x| x == "--reference-unit") {
        args.remove(0);
        let Some(executable) = args.first() else {
            eprintln!("--reference-unit requires the compiled unit_reference executable");
            return;
        };
        let working_directory = args.get(1).map(String::as_str);
        let mut executor = match ReferenceExecutor::spawn(executable, working_directory) {
            Ok(executor) => executor,
            Err(error) => {
                eprintln!("reference unit: {error}");
                return;
            }
        };
        let mut restarts = 0usize;
        for (line_index, line_result) in io::stdin().lock().lines().enumerate() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    eprintln!("stdin line {}: read error: {error}", line_index + 1);
                    break;
                }
            };
            let result = executor.run(&line);
            match result {
                Ok(record) => println!("{record}"),
                Err(failure) => {
                    eprintln!("reference unit: {}", failure.reason);
                    if let Ok(mut record) = serde_json::from_str::<Value>(&line) {
                        let observation = reference_failure_observation(&failure);
                        if ingest(&mut record, "reference", &observation).is_ok() {
                            if let Some(slot) = record
                                .get_mut("ledger")
                                .and_then(|x| x.get_mut("reference"))
                            {
                                slot["status"] = observation["status"].clone();
                                if is_transport_failure(&failure.status) {
                                    slot["transport_status"] = json!(failure.status);
                                }
                            }
                            println!("{record}");
                        }
                    } else {
                        println!(
                            "{}",
                            json!({"v":1,"id":format!("reference-unit-line-{}", line_index + 1),"original":{"source_utf8":line,"source_byte_len":line.len(),"source_line":line_index + 1},"ledger":{"reference":{"status":"invalid_case","errors":[{"display":failure.reason}],"provenance":{"executor":"unit_reference","input_parse_error":true}},"compatibility":"pending"}})
                        );
                    }
                    // Bad input and unsupported modes do not damage a live process.
                    // Restart only when the exchange indicates transport/child failure.
                    if is_transport_failure(&failure.status) && restarts < MAX_REFERENCE_RESTARTS {
                        restarts += 1;
                        executor.stop();
                        match ReferenceExecutor::spawn(executable, working_directory) {
                            Ok(next) => executor = next,
                            Err(error) => {
                                eprintln!("reference unit: restart failed: {error}");
                                // Keep consuming input: each remaining row must
                                // receive its own transport-failure ledger entry.
                                // The next exchange detects the unavailable child
                                // and retries without discarding later cases.
                            }
                        }
                    }
                }
            }
        }
        executor.stop();
        return;
    }
    if args.first().is_some_and(|x| x == "--reference-regression") {
        args.remove(0);
        let Some(executable) = args.first() else {
            eprintln!("--reference-regression requires the compiled header_reference executable");
            std::process::exit(2);
        };
        let mut child = match ReferenceExecutor::spawn(executable, None) {
            Ok(child) => child,
            Err(error) => {
                eprintln!("reference regression: {error}");
                std::process::exit(1);
            }
        };
        for (line_index, line_result) in io::stdin().lock().lines().enumerate() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    eprintln!("stdin line {}: read error: {error}", line_index + 1);
                    break;
                }
            };
            let result = regression_reference_record(&mut child, &line);
            match result {
                Ok(record) => println!("{record}"),
                Err((record, error)) => {
                    eprintln!("reference regression: {error}");
                    println!("{record}");
                }
            }
        }
        child.stop();
        return;
    }
    if args.first().is_some_and(|x| x == "--candidate-regression") {
        args.remove(0);
        let Some(_executable) = args.first() else {
            eprintln!("--candidate-regression requires the candidate header executable path");
            std::process::exit(2);
        };
        // The candidate runner consumes JSONL, while ReferenceExecutor speaks
        // the reference header runner's TSV protocol. Never cross these wires.
        for (line_index, line_result) in io::stdin().lock().lines().enumerate() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    eprintln!("stdin line {}: read error: {error}", line_index + 1);
                    break;
                }
            };
            let raw: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
            println!(
                "{}",
                json!({"id":raw.get("id"),"record":raw,"raw_jsonl":line,"status":"unsupported_transport","error":"candidate regression requires a JSONL candidate runner; TSV reference transport is not valid"})
            );
        }
        return;
    }
    if args.first().is_some_and(|x| x == "--ingest") {
        for (line_index, line_result) in io::stdin().lock().lines().enumerate() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    eprintln!("stdin line {}: read error: {error}", line_index + 1);
                    break;
                }
            };
            let result = (|| -> Result<Value, String> {
                let mut record: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
                let side = record
                    .get("side")
                    .and_then(Value::as_str)
                    .ok_or("missing side")?
                    .to_owned();
                let observation = record
                    .get("observation")
                    .cloned()
                    .ok_or("missing observation")?;
                let case = record.get_mut("case").ok_or("missing case")?;
                ingest(case, &side, &observation)?;
                Ok(case.clone())
            })();
            match result {
                Ok(case) => println!("{case}"),
                Err(e) => eprintln!("ingest: {e}"),
            }
        }
        return;
    }
    let unit = args.first().is_some_and(|x| x == "--unit");
    if unit {
        args.remove(0);
    }
    if !args.is_empty() {
        let mut files = Vec::new();
        for name in args {
            let path = Path::new(&name);
            if path.is_dir() {
                collect_json(path, &mut files);
            } else {
                files.push(path.to_path_buf());
            }
        }
        files.sort();
        let mut count = 0usize;
        for path in files {
            let name = path.to_string_lossy().into_owned();
            match fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|s| {
                    if unit {
                        convert_unit(&name, &s)
                    } else {
                        convert(&name, &s)
                    }
                }) {
                Ok(cases) => {
                    count += cases.len();
                    for c in cases {
                        println!("{c}")
                    }
                }
                Err(e) => eprintln!("{name}: {e}"),
            }
        }
        eprintln!("imported {count} cases");
    } else {
        for (line_index, line_result) in io::stdin().lock().lines().enumerate() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    eprintln!("stdin line {}: read error: {error}", line_index + 1);
                    break;
                }
            };
            let out = serde_json::from_str::<Value>(&line)
                .ok()
                .and_then(|v| v.get("file").and_then(Value::as_str).map(str::to_owned));
            if let Some(path) = out {
                match fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|s| convert(Path::new(&path).to_string_lossy().as_ref(), &s))
                {
                    Ok(xs) => {
                        for x in xs {
                            println!("{x}")
                        }
                    }
                    Err(e) => eprintln!("{path}: {e}"),
                }
            } else {
                eprintln!("input line must be {{\"file\": path}}")
            }
        }
    }
}

/// Strictly joins raw per-side JSONL ledgers. Inputs must have identical ordered ids and originals.
fn join_report(reference: &str, implementation: &str, output: &str) -> Result<(), String> {
    fn read(path: &str) -> Result<Vec<Value>, String> {
        let data = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        data.lines()
            .enumerate()
            .map(|(i, l)| serde_json::from_str(l).map_err(|e| format!("{path}:{}: {e}", i + 1)))
            .collect()
    }
    let refs = read(reference)?;
    let imps = read(implementation)?;
    if refs.len() != imps.len() {
        return Err(format!(
            "record count mismatch: reference {}, implementation {}",
            refs.len(),
            imps.len()
        ));
    }
    let mut out = Vec::with_capacity(refs.len());
    for (i, (mut r, imp)) in refs.into_iter().zip(imps).enumerate() {
        // The raw reference and candidate adapters intentionally retain their own
        // schemas: candidate records wrap the source case and observation.
        let derive = |v: &Value| {
            v.get("id")
                .or_else(|| v.get("source_id"))
                .and_then(Value::as_str)
                .or_else(|| {
                    v.get("case")
                        .and_then(|c| c.get("id"))
                        .and_then(Value::as_str)
                })
                .map(str::to_owned)
        };
        let ri = derive(&r);
        let ii = derive(&imp);
        let (Some(ri), Some(ii)) = (ri, ii) else {
            return Err(format!("record {} missing string id/source_file", i + 1));
        };
        if ri != ii {
            return Err(format!(
                "record {} reordered/mismatched: {ri:?} != {ii:?}",
                i + 1
            ));
        }
        let ro = r
            .get("original")
            .or_else(|| r.get("case").and_then(|c| c.get("original")));
        let io = imp
            .get("original")
            .or_else(|| imp.get("case").and_then(|c| c.get("original")));
        if ro != io {
            return Err(format!("record {ri}: original inputs differ"));
        }
        let im_case = imp.get("case").unwrap_or(&imp);
        let (Some(rl), Some(il)) = (
            r.get_mut("ledger").and_then(Value::as_object_mut),
            im_case.get("ledger").and_then(Value::as_object),
        ) else {
            return Err(format!("record {ri}: missing ledger"));
        };
        for side in ["reference", "implementation"] {
            if !rl.contains_key(side) || !il.contains_key(side) {
                return Err(format!("record {ri}: missing {side} side"));
            }
        }
        rl.insert("implementation".into(), il["implementation"].clone());
        let ra = rl
            .get("assertions")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("record {ri}: missing assertions"))?;
        let ia = il
            .get("assertions")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("record {ri}: missing assertions"))?;
        if ra.len() != ia.len() {
            return Err(format!("record {ri}: assertion count mismatch"));
        }
        for (n, (a, b)) in ra.iter().zip(ia).enumerate() {
            if a.get("path") != b.get("path")
                || a.get("expected") != b.get("expected")
                || a.get("expected_bytes") != b.get("expected_bytes")
            {
                return Err(format!("record {ri}: assertion {n} mismatch"));
            }
        }
        let mut discrepancies = Vec::new();
        rl.insert(
            "assertions".into(),
            Value::Array(
                ra.iter()
                    .zip(ia)
                    .map(|(a, b)| {
                        let mut a = a.clone();
                        if let (Some(dst), Some(src)) = (a.as_object_mut(), b.get("implementation")) {
                            dst.insert("implementation".into(), src.clone());
                        }
                        let reference = a.get("reference").cloned().unwrap_or(Value::Null);
                        let implementation = a.get("implementation").cloned().unwrap_or(Value::Null);
                        let reference_state = reference.get("assertion").and_then(Value::as_str).unwrap_or("pending");
                        let implementation_state = implementation.get("assertion").and_then(Value::as_str).unwrap_or("pending");
                        // Keep outcome differences as data only; this report does not assign compatibility.
                        if reference_state != implementation_state
                            || (reference.get("observed").is_some() && implementation.get("observed").is_some()
                                && reference.get("observed") != implementation.get("observed"))
                        {
                            discrepancies.push(json!({"id":ri,"path":a.get("path"),"reference":reference,"implementation":implementation}));
                        }
                        a
                    })
                    .collect(),
            ),
        );
        rl.insert("discrepancies".into(), Value::Array(discrepancies));
        out.push(r);
    }
    let mut writer =
        io::BufWriter::new(fs::File::create(output).map_err(|e| format!("{output}: {e}"))?);
    for v in out {
        serde_json::to_writer(&mut writer, &v).map_err(|e| e.to_string())?;
        writer.write_all(b"\n").map_err(|e| e.to_string())?;
    }
    writer.flush().map_err(|e| e.to_string())
}

struct ReferenceExecutor {
    child: Child,
    writer: BufWriter<ChildStdin>,
    reader: Receiver<io::Result<String>>,
}
struct TransportFailure {
    reason: String,
    status: String,
}

/// Runs a regression record only when its rules are a deliberately narrow,
/// self-contained in-memory subset. Unsupported cases are retained as raw
/// records with an explicit failure status rather than silently discarded.
fn header_runner_rules_supported(rules: &str) -> bool {
    rules.lines().all(|line| {
        if line == "SecRuleEngine On" {
            return true;
        }
        let Some(rest) = line.strip_prefix("SecRule REQUEST_METHOD \"@streq ") else {
            return false;
        };
        let Some((method, tail)) = rest.split_once("\" \"") else {
            return false;
        };
        if method.is_empty() || method.chars().any(|c| !c.is_ascii_alphabetic()) {
            return false;
        }
        let Some(actions) = tail.strip_suffix('\"') else {
            return false;
        };
        let mut parts = actions.split(',');
        let Some(id) = parts.next().and_then(|x| x.strip_prefix("id:")) else {
            return false;
        };
        if id.is_empty()
            || !id.bytes().all(|b| b.is_ascii_digit())
            || parts.next() != Some("phase:1")
        {
            return false;
        }
        let Some(disruptive) = parts.next() else {
            return false;
        };
        if !matches!(disruptive, "pass" | "deny") || parts.next() != Some("log") {
            return false;
        }
        for part in parts {
            if disruptive == "deny" && part == "status:403" {
                continue;
            }
            if part
                .strip_prefix("msg:'")
                .and_then(|x| x.strip_suffix('\''))
                .is_some_and(|msg| {
                    !msg.is_empty() && msg.bytes().all(|b| b.is_ascii_alphabetic() || b == b' ')
                })
            {
                continue;
            }
            return false;
        }
        true
    }) && !rules.as_bytes().contains(&0)
}

fn regression_reference_record(
    executor: &mut ReferenceExecutor,
    line: &str,
) -> Result<Value, (Value, String)> {
    let mut record: Value = serde_json::from_str(line).map_err(|e| {
        (
            json!({"raw_jsonl":line,"status":"invalid_json"}),
            e.to_string(),
        )
    })?;
    let id = record.get("id").cloned().unwrap_or(Value::Null);
    if !id
        .as_str()
        .is_some_and(|s| !s.is_empty() && !s.contains('\0'))
    {
        return Err((
            json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
            "id must be a non-empty string without NUL bytes".into(),
        ));
    }
    let rules = record.get("rules").and_then(Value::as_str).ok_or_else(|| {
        (
            json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
            "rules must be a string".to_string(),
        )
    })?;
    let txs = record
        .get("transactions")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            (
                json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
                "transactions must be an array".to_string(),
            )
        })?;
    if txs.len() != 1 {
        record["reference"] = json!({"status":"unsupported","errors":[{"display":"exactly one transaction is representable"}]});
        return Ok(json!({"id":id,"record":record,"raw_jsonl":line,"status":"unsupported"}));
    }
    // Reject malformed top-level/transaction members instead of silently dropping them.
    if record.as_object().is_none_or(|o| {
        o.keys().any(|k| {
            ![
                "v",
                "id",
                "rules",
                "transactions",
                "original",
                "ledger",
                "reference",
            ]
            .contains(&k.as_str())
        })
    }) {
        record["reference"] = json!({"status":"unsupported","errors":[{"display":"record contains unrepresentable fields"}]});
        return Ok(json!({"id":id,"record":record,"raw_jsonl":line,"status":"unsupported"}));
    }
    let tx = &txs[0];
    let Some(tx) = tx.as_object() else {
        return Err((
            json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
            "transaction must be an object".into(),
        ));
    };
    let allowed = ["uri", "method", "version", "request_headers"];
    if tx.keys().any(|k| !allowed.contains(&k.as_str())) {
        record["reference"] = json!({"status":"unsupported","errors":[{"display":"transaction contains unrepresentable fields"}]});
        return Ok(json!({"id":id,"record":record,"raw_jsonl":line,"status":"unsupported"}));
    }
    if !header_runner_rules_supported(rules) {
        record["reference"] = json!({"status":"unsupported","errors":[{"display":"rule grammar or execution phase is outside the header runner subset"}]});
        return Ok(json!({"id":id,"record":record,"raw_jsonl":line,"status":"unsupported"}));
    }
    for key in ["uri", "method", "version"] {
        if !tx
            .get(key)
            .is_some_and(|v| v.as_str().is_some_and(|s| !s.is_empty()))
        {
            return Err((
                json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
                format!("{key} must be a string"),
            ));
        }
    }
    if tx.get("request_headers").is_some_and(|v| {
        !v.as_array().is_some_and(|a| {
            a.iter().all(|p| {
                p.as_array()
                    .is_some_and(|p| p.len() == 2 && p.iter().all(Value::is_string))
            })
        })
    }) {
        return Err((
            json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
            "request_headers must be pairs of strings".into(),
        ));
    }
    if !tx.get("request_headers").is_some_and(Value::is_array) {
        return Err((
            json!({"id":id,"raw_jsonl":line,"status":"invalid_case"}),
            "request_headers must be explicitly specified as an array".into(),
        ));
    }
    let tx = record
        .get("transactions")
        .and_then(Value::as_array)
        .and_then(|x| x.first())
        .cloned()
        .unwrap_or(json!({}));
    let fields = std::iter::once(hex(rules.as_bytes()))
        .chain(
            ["uri", "method", "version"]
                .map(|k| {
                    tx.get(k)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                })
                .iter()
                .map(|s| hex(s.as_bytes())),
        )
        .chain(
            tx.get("request_headers")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|h| {
                    Some(format!(
                        "{}:{}",
                        hex(h.get(0)?.as_str()?.as_bytes()),
                        hex(h.get(1)?.as_str()?.as_bytes())
                    ))
                }),
        )
        .collect::<Vec<_>>();
    let row = format!("{}\n", fields.join("\t"));
    let output = executor.exchange(&row).map_err(|e| {
        (
            json!({"id":id,"record":record,"raw_jsonl":line,"status":e.status}),
            e.reason,
        )
    })?;
    record["reference"] = output.clone();
    Ok(
        json!({"id":id,"record":record,"raw_jsonl":line,"status":output.get("status").cloned().unwrap_or(json!("observed"))}),
    )
}

fn protocol_fields(response: &str) -> Vec<&str> {
    let line = response.strip_suffix('\n').unwrap_or(response);
    let line = line.strip_suffix('\r').unwrap_or(line);
    line.split('\t').collect()
}
impl ReferenceExecutor {
    fn spawn(executable: &str, working_directory: Option<&str>) -> Result<Self, String> {
        let mut command = Command::new(executable);
        if let Some(directory) = working_directory {
            command.current_dir(directory);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("executor spawn failed: {e}"))?;
        let stdin = child.stdin.take().ok_or("executor stdin unavailable")?;
        let stdout = child.stdout.take().ok_or("executor stdout unavailable")?;
        // A reader task lets the supervisor impose a finite response deadline.
        let (sender, reader) = mpsc::channel();
        thread::spawn(move || {
            let mut stream = BufReader::new(stdout);
            loop {
                let mut line = String::new();
                match stream.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if sender.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Err(error) => {
                        let _ = sender.send(Err(error));
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            writer: BufWriter::new(stdin),
            reader,
        })
    }
    fn run(&mut self, line: &str) -> Result<Value, TransportFailure> {
        let record: Value = serde_json::from_str(line).map_err(|e| TransportFailure {
            reason: e.to_string(),
            status: "invalid_case".into(),
        })?;

        let unit = record
            .get("unit")
            .and_then(Value::as_object)
            .ok_or_else(|| TransportFailure {
                reason: "missing unit invocation".into(),
                status: "invalid_case".into(),
            })?;
        let optional_string = |object: &serde_json::Map<String, Value>, key: &str| {
            object.get(key).map_or(Ok(String::new()), |value| {
                value
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| TransportFailure {
                        reason: format!("unit.{key} must be a string when present"),
                        status: "invalid_case".into(),
                    })
            })
        };
        let mode = unit
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| TransportFailure {
                reason: "unit.mode must be a string".into(),
                status: "invalid_case".into(),
            })?;
        if mode != "operator" && mode != "transformation" {
            return Err(TransportFailure {
                reason: format!("unsupported unit mode: {mode}"),
                status: "unsupported".into(),
            });
        }
        let name = optional_string(unit, "name")?;
        let param = optional_string(unit, "param")?;
        let input = unit
            .get("input")
            .and_then(|v| v.get("bytes"))
            .and_then(Value::as_array)
            .ok_or_else(|| TransportFailure {
                reason: "missing input bytes".into(),
                status: "invalid_case".into(),
            })?;
        let bytes = input
            .iter()
            .map(|b| {
                b.as_u64()
                    .and_then(|n| u8::try_from(n).ok())
                    .ok_or_else(|| TransportFailure {
                        reason: "invalid input byte".into(),
                        status: "invalid_case".into(),
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let capture = unit.get("capture").map_or(Ok(false), |value| {
            value
                .as_i64()
                .map(|n| n != 0)
                .ok_or_else(|| TransportFailure {
                    reason: "unit.capture must be an integer when present".into(),
                    status: "invalid_case".into(),
                })
        })?;
        let override_value = match unit.get("flags") {
            None => String::new(),
            Some(value) => {
                let flags = value.as_object().ok_or_else(|| TransportFailure {
                    reason: "unit.flags must be an object when present".into(),
                    status: "invalid_case".into(),
                })?;
                optional_string(flags, "libinjection_override")?
            }
        };
        let row = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            mode,
            name,
            if param.is_empty() {
                "-".into()
            } else {
                hex(param.as_bytes())
            },
            if bytes.is_empty() {
                "-".into()
            } else {
                hex(&bytes)
            },
            usize::from(capture),
            override_value
        );
        self.writer
            .write_all(row.as_bytes())
            .and_then(|_| self.writer.flush())
            .map_err(|e| TransportFailure {
                reason: format!("transport write/flush failed: {e}"),
                status: "write_error".into(),
            })?;
        let response = match self.reader.recv_timeout(Duration::from_secs(35)) {
            Ok(Ok(response)) => response,
            Ok(Err(error)) => return Err(TransportFailure { reason: format!("transport read failed: {error}"), status: "read_error".into() }),
            Err(mpsc::RecvTimeoutError::Timeout) => return Err(TransportFailure {
                reason: "reference child produced no response within 35 seconds (native invocation alarm is 30 seconds)".into(), status: "timeout".into()
            }),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(TransportFailure {
                reason: "executor closed stdout before responding".into(), status: "child_died".into()
            }),
        };
        // Remove only the line terminator: trailing TSV fields may be empty
        // (for example, upstream ipMatch rejects an oversized prefix with an
        // empty diagnostic), and trim_end would erase those protocol fields.
        let fields = protocol_fields(&response);
        if fields.len() != 3 {
            return Err(TransportFailure {
                reason: format!("malformed reference response: {response:?}"),
                status: "protocol_error".into(),
            });
        }
        let decode_field = |field: &str| decode_reference_hex(field);
        let observation = match fields[0] {
            "error" => {
                if !fields[1].is_empty() {
                    return Err(TransportFailure {
                        reason: format!("malformed reference response: {response:?}"),
                        status: "protocol_error".into(),
                    });
                }
                let diagnostic = decode_field(fields[2]).map_err(|_| TransportFailure {
                    reason: format!("malformed reference response: {response:?}"),
                    status: "protocol_error".into(),
                })?;
                let display = String::from_utf8_lossy(&diagnostic).to_string();
                json!({"errors":[{"bytes":diagnostic,"display":display}],"provenance":{"executor":"unit_reference","transport":"persistent-stdin-stdout"},"status":"execution_error"})
            }
            ret @ ("1" | "0") => {
                let output = decode_field(fields[1]).map_err(|_| TransportFailure {
                    reason: format!("malformed reference response: {response:?}"),
                    status: "protocol_error".into(),
                })?;
                if decode_field(fields[2]).is_err() {
                    return Err(TransportFailure {
                        reason: format!("malformed reference response: {response:?}"),
                        status: "protocol_error".into(),
                    });
                }
                json!({"status":"observed","ret":ret=="1","output":output,"errors":[],"provenance":{"executor":"unit_reference","transport":"persistent-stdin-stdout"}})
            }
            _ => {
                return Err(TransportFailure {
                    reason: format!("malformed reference response: {response:?}"),
                    status: "protocol_error".into(),
                });
            }
        };
        let mut record = record;
        ingest(&mut record, "reference", &observation).map_err(|e| TransportFailure {
            reason: e,
            status: "ingestion_error".into(),
        })?;
        if observation.get("status").and_then(Value::as_str) == Some("execution_error") {
            record["ledger"]["reference"]["status"] = json!("execution_error");
        }
        Ok(record)
    }
    fn exchange(&mut self, row: &str) -> Result<Value, TransportFailure> {
        self.writer
            .write_all(row.as_bytes())
            .and_then(|_| self.writer.flush())
            .map_err(|e| TransportFailure {
                reason: e.to_string(),
                status: "write_error".into(),
            })?;
        let response = self
            .reader
            .recv_timeout(Duration::from_secs(35))
            .map_err(|e| TransportFailure {
                reason: e.to_string(),
                status: "read_error".into(),
            })?
            .map_err(|e| TransportFailure {
                reason: e.to_string(),
                status: "read_error".into(),
            })?;
        let f = protocol_fields(&response);
        if f.first() == Some(&"error") {
            return Ok(
                json!({"status":"rule_load_failure","errors":[{"display":String::from_utf8_lossy(&unhex(f.get(1).copied().unwrap_or(""))).to_string()}]}),
            );
        }
        if f.len() < 4 {
            return Err(TransportFailure {
                reason: "malformed header response".into(),
                status: "protocol_error".into(),
            });
        }
        Ok(
            json!({"status":"observed","intervention":f[1]=="1","http_status":f[2],"redirect_url":String::from_utf8_lossy(&unhex(f[3])).to_string()}),
        )
    }
    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 15) as usize] as char);
    }
    out
}
fn unhex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks(2)
        .filter(|p| p.len() == 2)
        .filter_map(|p| {
            let digit = |c: u8| {
                Some(match c {
                    b'0'..=b'9' => c - b'0',
                    b'a'..=b'f' => c - b'a' + 10,
                    _ => return None,
                })
            };
            Some(digit(p[0])? * 16 + digit(p[1])?)
        })
        .collect()
}
fn decode_reference_hex(value: &str) -> Result<Vec<u8>, ()> {
    if value == "-" {
        return Ok(Vec::new());
    }
    if value.is_empty() || value.len() & 1 != 0 {
        return Err(());
    }
    value
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let digit = |c| match c {
                b'0'..=b'9' => Some(c - b'0'),
                b'a'..=b'f' => Some(c - b'a' + 10),
                b'A'..=b'F' => Some(c - b'A' + 10),
                _ => None,
            };
            Ok(digit(pair[0]).ok_or(())? * 16 + digit(pair[1]).ok_or(())?)
        })
        .collect()
}
fn collect_json(root: &Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_json(&p, out)
            } else if p.extension().is_some_and(|x| x == "json") {
                out.push(p)
            }
        }
    }
}

/// Apply one side's raw observations to an imported case without comparing sides.
/// Input format: {"case":<case object>,"side":"reference|implementation",
/// "observation":{"ret":bool,"output":[u8,...],"errors":[],"provenance":...}}.
fn ingest(case: &mut Value, side: &str, observation: &Value) -> Result<(), String> {
    if side != "reference" && side != "implementation" {
        return Err("invalid side".into());
    }
    let is_transformation = case
        .get("unit")
        .and_then(|u| u.get("mode"))
        .and_then(Value::as_str)
        == Some("transformation");
    let ledger = case
        .get_mut("ledger")
        .and_then(Value::as_object_mut)
        .ok_or("missing ledger")?;
    let slot = ledger
        .get_mut(side)
        .and_then(Value::as_object_mut)
        .ok_or("missing side ledger")?;
    let status_value = observation.get("status");
    let status = status_value.and_then(Value::as_str);
    let status = status.unwrap_or("missing_or_malformed");
    slot.insert("status".into(), json!(status));
    // A successful observation is explicit evidence (status="observed"); a
    // missing status must never be interpreted as successful ingestion. Keep
    // the complete observation, including raw logs and adapter metadata.
    if let Some(raw) = slot.get_mut("raw_observation") {
        *raw = observation.clone();
    } else {
        slot.insert("raw_observation".into(), observation.clone());
    }
    for key in ["ret", "output", "capture", "errors", "provenance", "logs"] {
        if let Some(value) = observation.get(key) {
            slot.insert(key.into(), value.clone());
        }
    }
    let assertions = ledger
        .get_mut("assertions")
        .and_then(Value::as_array_mut)
        .ok_or("missing assertions")?;
    for assertion in assertions {
        let path = assertion.get("path").and_then(Value::as_str).unwrap_or("");
        let expected = assertion.get("expected").cloned().unwrap_or(Value::Null);
        let observed = match path {
            "ret" => observation.get("ret").cloned(),
            "output" => observation.get("output").cloned(),
            "capture" => observation.get("capture").cloned(),
            _ => path.strip_prefix("expected.").and_then(|name| {
                observation
                    .get("assertions")
                    .and_then(|v| v.get(name))
                    .cloned()
            }),
        };
        let field_name = if path == "output" { "output" } else { path };
        let unsupported_field = observation
            .get("unsupported_fields")
            .and_then(Value::as_array)
            .is_some_and(|fields| {
                fields
                    .iter()
                    .any(|field| field.as_str() == Some(field_name))
            });
        let success_status =
            status_value.is_some_and(Value::is_string) && matches!(status, "observed" | "partial");
        let result = if status == "unsupported" || unsupported_field {
            let reason = observation
                .get("unsupported_reasons")
                .and_then(|reasons| reasons.get(field_name))
                .cloned()
                .or_else(|| {
                    observation
                        .get("errors")
                        .and_then(|errors| errors.get(0))
                        .map(|error| {
                            error
                                .get("display")
                                .cloned()
                                .unwrap_or_else(|| error.clone())
                        })
                })
                .unwrap_or(json!("capability not supported by this adapter"));
            json!({"observed":observed,"assertion":"unsupported","reason":reason})
        } else if !success_status {
            json!({"observed":observed,"assertion":"pending","reason":format!("observation_status_{status}")})
        } else if is_transformation && path == "ret" {
            json!({"observed":observed,"assertion":"not_applicable","reason":"upstream does not assert transformation return values"})
        } else if let Some(value) = observed {
            let matches = if assertion
                .get("scope")
                .and_then(Value::as_str)
                .is_some_and(|s| s.starts_with("internal_only"))
            {
                false
            } else if path == "output" {
                let exp = assertion.get("expected_bytes");
                match (value.as_array(), exp.and_then(Value::as_array)) {
                    (Some(actual), Some(expected)) => {
                        actual.iter().all(|b| b.as_u64().is_some_and(|n| n <= 255))
                            && expected
                                .iter()
                                .all(|b| b.as_u64().is_some_and(|n| n <= 255))
                            && exp == Some(&value)
                    }
                    _ => false,
                }
            } else if path == "ret" {
                match (value.as_bool(), expected.as_i64()) {
                    (Some(actual), Some(expected)) if expected == 0 || expected == 1 => {
                        actual == (expected == 1)
                    }
                    _ => false,
                }
            } else {
                value == expected
            };
            if (path == "output"
                && (assertion
                    .get("expected_bytes")
                    .and_then(Value::as_array)
                    .is_none()
                    || value
                        .as_array()
                        .is_none_or(|a| !a.iter().all(|b| b.as_u64().is_some_and(|n| n <= 255)))))
                || (path != "output" && expected.is_null())
                || (path == "ret"
                    && (value.as_bool().is_none()
                        || expected.as_i64().is_none_or(|n| n != 0 && n != 1)))
            {
                json!({"observed":value,"assertion":"pending","reason":"expected_missing_or_invalid"})
            } else if assertion
                .get("scope")
                .and_then(Value::as_str)
                .is_some_and(|s| s.starts_with("pending_"))
            {
                json!({"observed":value,"assertion":"pending","reason":"unsupported_assertion"})
            } else {
                json!({"observed":value,"assertion":if assertion.get("scope").and_then(Value::as_str).is_some_and(|s| s.starts_with("internal_only")){"not_applicable"}else if matches{"pass"}else{"fail"}})
            }
        } else {
            json!({"observed":null,"assertion":"pending","reason":"observation_missing"})
        };
        if let Some(obj) = assertion.as_object_mut() {
            obj.insert(side.into(), result);
        }
    }
    // Keep per-side assertion accounting derived from the vectors, never from
    // a cross-implementation comparison or from missing observations.
    let assertions = ledger
        .get("assertions")
        .and_then(Value::as_array)
        .ok_or("missing assertions")?;
    let mut counts = [0usize; 6]; // total, pass, fail, pending, not_applicable, unsupported
    for assertion in assertions {
        counts[0] += 1;
        let state = assertion
            .get(side)
            .and_then(|v| v.get("assertion"))
            .and_then(Value::as_str)
            .unwrap_or("pending");
        match state {
            "pass" => counts[1] += 1,
            "fail" => counts[2] += 1,
            "not_applicable" => counts[4] += 1,
            "unsupported" => counts[5] += 1,
            _ => counts[3] += 1,
        }
    }
    ledger.get_mut(side).ok_or("missing side ledger")?.as_object_mut().ok_or("invalid side ledger")?.insert(
        "assertion_counts".into(),
        json!({"total":counts[0],"pass":counts[1],"fail":counts[2],"pending":counts[3],"not_applicable":counts[4],"unsupported":counts[5]}),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_report_accepts_side_specific_raw_schemas() {
        let dir = std::env::temp_dir().join(format!("join-report-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("reference.jsonl");
        let candidate = dir.join("candidate.jsonl");
        let output = dir.join("joined.jsonl");
        let original = json!({"source_file":"case.json","test":[]});
        let ledger = json!({"reference":{},"implementation":{},"assertions":[]});
        fs::write(
            &reference,
            format!(
                "{}\n",
                json!({"id":"case.json#0","original":original,"ledger":ledger})
            ),
        )
        .unwrap();
        fs::write(&candidate, format!("{}\n", json!({"case":{"id":"case.json#0","original":original,"ledger":ledger},"observation":{"status":"observed"}}))).unwrap();
        join_report(
            reference.to_str().unwrap(),
            candidate.to_str().unwrap(),
            output.to_str().unwrap(),
        )
        .unwrap();
        let joined: Value =
            serde_json::from_str(fs::read_to_string(output).unwrap().lines().next().unwrap())
                .unwrap();
        assert_eq!(joined["id"], "case.json#0");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn join_report_rejects_order_mismatch_and_missing_side_id() {
        let dir = std::env::temp_dir().join(format!("join-report-errors-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("reference.jsonl");
        let candidate = dir.join("candidate.jsonl");
        let output = dir.join("joined.jsonl");
        let ledger = json!({"reference":{},"implementation":{},"assertions":[]});
        let orig = json!({"source_file":"case.json"});
        fs::write(
            &reference,
            format!("{}\n", json!({"id":"a","original":orig,"ledger":ledger})),
        )
        .unwrap();
        fs::write(
            &candidate,
            format!(
                "{}\n",
                json!({"case":{"id":"b","original":orig,"ledger":ledger}})
            ),
        )
        .unwrap();
        assert!(
            join_report(
                reference.to_str().unwrap(),
                candidate.to_str().unwrap(),
                output.to_str().unwrap()
            )
            .unwrap_err()
            .contains("mismatched")
        );
        fs::write(
            &candidate,
            format!("{}\n", json!({"case":{"original":orig,"ledger":ledger}})),
        )
        .unwrap();
        assert!(
            join_report(
                reference.to_str().unwrap(),
                candidate.to_str().unwrap(),
                output.to_str().unwrap()
            )
            .unwrap_err()
            .contains("missing string id")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn join_report_lists_assertion_differences_without_resolving_pending_errors() {
        let dir = std::env::temp_dir().join(format!("join-report-diff-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("reference.jsonl");
        let candidate_path = dir.join("candidate.jsonl");
        let output = dir.join("joined.jsonl");
        let original = json!({"source_file":"case.json","test":[]});
        let assertion = json!({"path":"ret","expected":true,"reference":{"observed":true,"assertion":"pass"},"implementation":{"observed":null,"assertion":"pending"}});
        let base = json!({"id":"case.json#0","original":original,"ledger":{"reference":{"status":"observed"},"implementation":{"status":"pending","errors":[{"display":"native loader error"}]},"assertions":[assertion],"compatibility":"pending"}});
        fs::write(&reference, format!("{base}\n")).unwrap();
        let mut candidate = base.clone();
        candidate["ledger"]["assertions"][0]["implementation"] =
            json!({"observed":false,"assertion":"fail"});
        fs::write(&candidate_path, format!("{}\n", json!({"case":candidate}))).unwrap();
        join_report(
            reference.to_str().unwrap(),
            candidate_path.to_str().unwrap(),
            output.to_str().unwrap(),
        )
        .unwrap();
        let joined: Value =
            serde_json::from_str(fs::read_to_string(output).unwrap().trim()).unwrap();
        assert_eq!(
            joined["ledger"]["discrepancies"].as_array().unwrap().len(),
            1
        );
        assert_eq!(
            joined["ledger"]["implementation"]["errors"][0]["display"],
            "native loader error"
        );
        assert_eq!(joined["ledger"]["compatibility"], "pending");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_transport_failures_are_restart_eligible_and_errors_keep_status() {
        for status in [
            "write_error",
            "read_error",
            "child_died",
            "protocol_error",
            "timeout",
        ] {
            assert!(is_transport_failure(status), "{status}");
        }
        for status in ["invalid_case", "unsupported", "ingestion_error"] {
            assert!(!is_transport_failure(status), "{status}");
            let observation = reference_failure_observation(&TransportFailure {
                reason: "exact test reason".into(),
                status: status.into(),
            });
            assert_eq!(observation["status"], status);
            assert_eq!(observation["errors"][0]["display"], "exact test reason");
            assert_eq!(observation["provenance"]["transport_error"], false);
        }
        let observation = reference_failure_observation(&TransportFailure {
            reason: "executor exited".into(),
            status: "child_died".into(),
        });
        assert_eq!(observation["status"], "execution_error");
        assert_eq!(observation["provenance"]["transport_status"], "child_died");
    }
    #[test]
    fn tsv_protocol_retains_empty_trailing_fields() {
        assert_eq!(protocol_fields("error\t\t\n"), ["error", "", ""]);
        assert_eq!(protocol_fields("error\t\t\r\n"), ["error", "", ""]);
    }
    #[test]
    fn ordered_map_retains_duplicate_header_keys() {
        let input = r#"[{"request":{"headers":{"X":"first","X":"second"}},"rules":[],"expected":{"http_code":200,"http_code":201}}]"#;
        let cases = convert("fixture.json", input).expect("valid fixture");
        let headers = cases[0]["transactions"][0]["request_headers"]
            .as_array()
            .expect("headers");
        assert_eq!(headers.len(), 3);
        assert_eq!(headers[0][1], "first");
        assert_eq!(headers[1][1], "second");
        assert_eq!(headers[2], json!(["Content-Length", "0"]));
        let expected = cases[0]["ledger"]["assertions"].as_array().expect("ledger");
        assert_eq!(expected.len(), 2);
    }
    #[test]
    fn regression_import_rejects_wrong_types_and_dropped_header_entries() {
        for raw in [
            r#"[{"rules":["SecRule x y",7]}]"#,
            r#"[{"request":{"body":["ok",7]}}]"#,
            r#"[{"request":{"headers":[["X","ok"],["Y"]]}}]"#,
            r#"[{"response":{"headers":{"X":false}}}]"#,
            r#"[{"client":{"port":"80"}}]"#,
            r#"[{"response":{"status":"200"}}]"#,
        ] {
            assert!(convert("malformed.json", raw).is_err(), "accepted {raw}");
        }
    }
    #[test]
    fn regression_import_distinguishes_absent_optional_values_from_invalid_ones() {
        let absent = convert("valid.json", r#"[{"request":{},"response":{}}]"#).unwrap();
        assert_eq!(absent[0]["transactions"][0]["method"], "GET");
        assert_eq!(absent[0]["transactions"][0]["status"], 200);
        assert!(convert("invalid.json", r#"[{"request":{"method":null}}]"#).is_err());
    }
    #[test]
    fn processes_unmodified_official_regression_file() {
        let path = "/opt/modsecurity-3.0.17/test/test-cases/regression/action-allow.json";
        let raw = fs::read_to_string(path).expect("official fixture present");
        let cases = convert(path, &raw).expect("official fixture parses");
        assert_eq!(cases.len(), 3);
        assert!(
            cases
                .iter()
                .all(|c| c["ledger"]["reference"]["status"] == "pending")
        );
        assert_eq!(cases[0]["original"]["source_byte_len"], raw.len());
    }
    #[test]
    fn unit_protocol_preserves_byte_expectations() {
        assert_eq!(decode_unit_bytes("A\\x00\\u00e9"), [b'A', 0, 0xe9]);
        let raw =
            r#"[{"type":"tfn","name":"lowercase","input":"A\\x00","ret":1,"output":"a\\x00"}]"#;
        let rows = convert_unit("unit.json", raw).expect("valid unit fixture");
        assert_eq!(rows[0]["unit"]["mode"], "transformation");
        assert_eq!(rows[0]["unit"]["input"]["bytes"], json!([65, 0]));
        assert_eq!(
            rows[0]["original"]["decoded_expected_output"],
            json!([97, 0])
        );
        assert_eq!(rows[0]["ledger"]["assertions"].as_array().unwrap().len(), 2);
    }
    #[test]
    fn per_side_ingestion_evaluates_assertions_without_cross_side_verdict() {
        let raw = r#"[{"type":"op","name":"x","input":"A","ret":1,"output":"a"}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        ingest(
            &mut case,
            "reference",
            &json!({"status":"observed","ret":true,"output":[97]}),
        )
        .unwrap();
        assert_eq!(case["ledger"]["reference"]["status"], "observed");
        assert_eq!(
            case["ledger"]["assertions"][1]["reference"]["assertion"],
            "pass"
        );
        assert_eq!(case["ledger"]["reference"]["assertion_counts"]["pass"], 2);
        assert_eq!(
            case["ledger"]["reference"]["assertion_counts"]["pending"],
            0
        );
        assert_eq!(case["ledger"]["implementation"]["status"], "pending");
        assert_eq!(case["ledger"]["compatibility"], "pending");
    }
    #[test]
    fn regression_expected_assertions_remain_pending_when_unknown() {
        let raw = r#"[{"rules":[],"expected":{"http_code":403,"future_internal_field":7}}]"#;
        let mut case = convert("regression.json", raw).unwrap().remove(0);
        let observation =
            json!({"status":"observed","assertions":{"http_code":403,"future_internal_field":7}});
        ingest(&mut case, "reference", &observation).unwrap();
        assert_eq!(
            case["ledger"]["assertions"][0]["reference"]["assertion"],
            "pass"
        );
        assert_eq!(
            case["ledger"]["assertions"][1]["reference"]["assertion"],
            "pending"
        );
        assert_eq!(
            case["ledger"]["assertions"][1]["reference"]["reason"],
            "unsupported_assertion"
        );
        assert_eq!(case["ledger"]["reference"]["assertion_counts"]["pass"], 1);
        assert_eq!(
            case["ledger"]["reference"]["assertion_counts"]["pending"],
            1
        );
        assert_eq!(case["ledger"]["implementation"]["status"], "pending");
    }
    #[test]
    fn per_side_ingestion_records_failures_and_missing_values() {
        let raw = r#"[{"type":"op","name":"x","input":"A","ret":1,"output":"a"}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        ingest(
            &mut case,
            "implementation",
            &json!({"status":"observed","ret":false,"output":[120]}),
        )
        .unwrap();
        assert_eq!(
            case["ledger"]["implementation"]["assertion_counts"]["fail"],
            2
        );
        assert_eq!(
            case["ledger"]["assertions"][0]["implementation"]["observed"],
            false
        );
        assert_eq!(
            case["ledger"]["assertions"][1]["implementation"]["observed"],
            json!([120])
        );
        assert_eq!(
            case["ledger"]["assertions"][0]["reference"]["assertion"],
            "pending"
        );
        assert_eq!(case["ledger"]["compatibility"], "pending");
    }

    #[test]
    fn failed_status_and_invalid_expectations_never_pass_and_raw_is_retained() {
        let raw = r#"[{"type":"op","name":"x","input":"A","ret":1,"output":"a"}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        let failed = json!({"status":"execution_error","ret":true,"output":[97],"errors":[{"display":"failed"}]});
        ingest(&mut case, "reference", &failed).unwrap();
        assert_eq!(
            case["ledger"]["assertions"][0]["reference"]["assertion"],
            "pending"
        );
        assert_eq!(
            case["ledger"]["assertions"][0]["reference"]["reason"],
            "observation_status_execution_error"
        );
        assert_eq!(case["ledger"]["reference"]["raw_observation"], failed);

        case["ledger"]["assertions"][0]["expected"] = Value::Null;
        ingest(
            &mut case,
            "implementation",
            &json!({"status":"observed","ret":true}),
        )
        .unwrap();
        assert_eq!(
            case["ledger"]["assertions"][0]["implementation"]["assertion"],
            "pending"
        );
        assert_eq!(
            case["ledger"]["assertions"][0]["implementation"]["reason"],
            "expected_missing_or_invalid"
        );
    }

    #[test]
    fn transformation_return_is_not_asserted_but_output_remains_asserted() {
        let raw = r#"[{"type":"tfn","name":"x","input":"A","ret":1,"output":"a"}]"#;
        for (output, expected) in [([97], "pass"), ([120], "fail")] {
            let mut case = convert_unit("u.json", raw).unwrap().remove(0);
            for side in ["reference", "implementation"] {
                let obs = json!({"status":"observed","ret":false,"output":output});
                ingest(&mut case, side, &obs).unwrap();
                let ret = &case["ledger"]["assertions"][0][side];
                assert_eq!(ret["assertion"], "not_applicable");
                assert_eq!(
                    ret["reason"],
                    "upstream does not assert transformation return values"
                );
                assert_eq!(ret["observed"], false);
                assert_eq!(case["ledger"]["assertions"][1][side]["assertion"], expected);
            }
            let failed = json!({"status":"execution_error","ret":false,"output":output});
            ingest(&mut case, "reference", &failed).unwrap();
            assert_eq!(
                case["ledger"]["assertions"][0]["reference"]["assertion"],
                "pending"
            );
        }
        let absent = convert_unit("u.json", r#"[{"type":"op","name":"x","input":"A"}]"#)
            .unwrap()
            .remove(0);
        assert_eq!(absent["ledger"]["assertions"][0]["expected"], 0);
        let malformed = convert_unit(
            "u.json",
            r#"[{"type":"op","name":"x","input":"A","ret":"bad"}]"#,
        )
        .unwrap()
        .remove(0);
        assert_eq!(malformed["ledger"]["assertions"][0]["expected"], "bad");
    }

    #[test]
    fn bool_return_matches_only_valid_integer_contract_on_both_sides() {
        let raw = r#"[{"type":"op","name":"contains","input":"x","param":"x","ret":1}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        for side in ["reference", "implementation"] {
            ingest(&mut case, side, &json!({"status":"observed","ret":true})).unwrap();
            assert_eq!(case["ledger"]["assertions"][0][side]["assertion"], "pass");
        }
    }

    #[test]
    fn malformed_status_and_output_shapes_are_pending_on_each_side() {
        let mut case = convert_unit(
            "u.json",
            r#"[{"type":"op","name":"x","input":"A","ret":1,"output":"a"}]"#,
        )
        .unwrap()
        .remove(0);
        for side in ["reference", "implementation"] {
            for observation in [
                json!({"ret":true,"output":[97]}),
                json!({"status":7,"ret":true,"output":[97]}),
                json!({"status":"observed","ret":true,"output":null}),
                json!({"status":"observed","ret":true,"output":[256]}),
                json!({"status":"observed","ret":"true","output":[97]}),
            ] {
                ingest(&mut case, side, &observation).unwrap();
                let valid_status = observation
                    .get("status")
                    .and_then(Value::as_str)
                    .is_some_and(|s| matches!(s, "observed" | "partial"));
                let valid_ret = observation.get("ret").and_then(Value::as_bool).is_some();
                assert_eq!(
                    case["ledger"]["assertions"][0][side]["assertion"],
                    if valid_status && valid_ret {
                        "pass"
                    } else {
                        "pending"
                    }
                );
                let valid_output = observation
                    .get("output")
                    .and_then(Value::as_array)
                    .is_some_and(|a| a.iter().all(|b| b.as_u64().is_some_and(|n| n <= 255)));
                assert_eq!(
                    case["ledger"]["assertions"][1][side]["assertion"],
                    if valid_status && valid_output {
                        "pass"
                    } else {
                        "pending"
                    }
                );
            }
        }
    }

    #[test]
    fn unsupported_partial_observation_is_not_counted_as_observed() {
        let raw = r#"[{"type":"op","name":"contains","input":"x","param":"x","ret":1,"capture":1,"output":"x"}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        let observation = json!({"status":"unsupported","errors":[{"display":"capture unsupported"}],"provenance":{"capture_supported":false},"logs":["raw engine log"]});
        ingest(&mut case, "implementation", &observation).unwrap();
        let side = &case["ledger"]["implementation"];
        assert_eq!(side["status"], "unsupported");
        assert_eq!(side["assertion_counts"]["total"], 2);
        assert_eq!(side["assertion_counts"]["unsupported"], 2);
        assert_eq!(side["assertion_counts"]["pending"], 0);
        assert_eq!(side["raw_observation"], observation);
        assert_eq!(side["logs"][0], "raw engine log");
        for assertion in case["ledger"]["assertions"].as_array().unwrap() {
            assert_eq!(assertion["implementation"]["assertion"], "unsupported");
        }
    }

    #[test]
    fn partial_rows_count_available_and_unsupported_capture_independently() {
        let raw = r#"[{"type":"op","name":"contains","input":"needle","param":"needle","ret":1,"capture":1,"output":"needle"}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        let observation = json!({"status":"partial","ret":true,"unsupported_fields":["output"],"unsupported_reasons":{"output":"capture result unavailable"},"provenance":{"capture_supported":false},"logs":["unmodified raw log"]});
        ingest(&mut case, "implementation", &observation).unwrap();
        let counts = &case["ledger"]["implementation"]["assertion_counts"];
        assert_eq!(counts["total"], 2);
        assert_eq!(counts["pass"], 1);
        assert_eq!(counts["unsupported"], 1);
        assert_eq!(counts["pending"], 0);
        assert_eq!(
            case["ledger"]["assertions"][0]["implementation"]["observed"],
            true
        );
        assert_eq!(
            case["ledger"]["assertions"][1]["implementation"]["assertion"],
            "unsupported"
        );
        assert_eq!(
            case["ledger"]["assertions"][1]["implementation"]["reason"],
            "capture result unavailable"
        );
        assert_eq!(
            case["ledger"]["implementation"]["raw_observation"]["logs"][0],
            "unmodified raw log"
        );
    }
}
