//! Converts official regression JSON files into the v1 batch transport.
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead},
    path::Path,
};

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
fn case(file: &str, n: usize, t: &Ordered, raw: &str) -> Value {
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
    let assertions=match expected {Ordered::Obj(xs)=>xs.iter().map(|(key,v)|json!({"path":format!("expected.{key}"),"expected":v.json(),"reference":{"observed":null,"assertion":"pending"},"implementation":{"observed":null,"assertion":"pending"},"scope":if supported.contains(&key.as_str()){"observable"}else{"unsupported_expected_member"},"compatibility":"pending"})).collect::<Vec<_>>(),_=>vec![]};
    let req_body = req.get("body").map(Ordered::strings).unwrap_or_default();
    let resp_body = resp.get("body").map(Ordered::strings).unwrap_or_default();
    // The official regression harness rewrites every Content-Length to the
    // joined body length, or appends one when absent (unless chunked).
    let req_headers = harness_headers(req.get("headers"), &req_body);
    let resp_headers = harness_headers(resp.get("headers"), &resp_body);
    let tx = json!({"client_ip":field(client,"ip",json!("127.0.0.1")),"client_port":field(client,"port",json!(12345)),"server_ip":field(server,"ip",json!("127.0.0.1")),"server_port":field(server,"port",json!(80)),"method":field(req,"method",json!("GET")),"uri":field(req,"uri",json!("/")),"version":field(req,"http_version",json!("1.1")),"request_headers":req_headers,"request_body":req_body,"status":field(resp,"status",json!(200)),"protocol":field(resp,"protocol",json!("HTTP/1.1")),"response_headers":resp_headers,"response_body":resp_body,"wait_ms":0});
    json!({"v":1,"id":format!("{file}#{n}"),"rules":cfg,"transactions":[tx],"original":{"test":t.json(),"source_file":file,"source_ref":file,"source_utf8":raw,"source_byte_len":raw.len(),"applicability":{"enabled":field(t,"enabled",json!(1)),"version_min":field(t,"version_min",json!(0)),"version_max":field(t,"version_max",json!(u64::MAX))},"assertions":assertions},"ledger":{"reference":{"status":"pending","errors":[],"provenance":null},"implementation":{"status":"pending","errors":[],"provenance":null},"assertions":assertions,"compatibility":"pending","note":"Adapter imports assertions only; per-side observations remain pending until executed."}})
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
    let mut assertions = vec![
        json!({"path":"ret","expected":get("ret").map(Ordered::json),"reference":{"observed":null,"assertion":"pending"},"implementation":{"observed":null,"assertion":"pending"},"scope":"observable","compatibility":"pending"}),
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
    Ok(roots
        .iter()
        .enumerate()
        .map(|(i, t)| case(path, i, t, raw))
        .collect())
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
    if args.first().is_some_and(|x| x == "--reference-unit") {
        args.remove(0);
        let Some(executable) = args.first() else {
            eprintln!("--reference-unit requires the compiled unit_reference executable");
            return;
        };
        use std::io::{BufReader, BufWriter};
        use std::process::{Command, Stdio};
        let spawned = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn();
        let Ok(mut child) = spawned else {
            eprintln!(
                "reference unit: could not start persistent executor: {}",
                spawned.err().map(|e| e.to_string()).unwrap_or_default()
            );
            return;
        };
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            eprintln!("reference unit: persistent executor pipes unavailable");
            return;
        };
        let mut writer = BufWriter::new(stdin);
        let mut reader = BufReader::new(stdout);
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            let result = run_reference_unit(&line, &mut writer, &mut reader);
            match result {
                Ok(record) => println!("{record}"),
                Err(error) => {
                    eprintln!("reference unit: {error}");
                    // Preserve a row for every source case, even when process
                    // startup or its wire response fails. This is an explicit
                    // failed observation, never a silently dropped test.
                    if let Ok(mut record) = serde_json::from_str::<Value>(&line) {
                        let observation = json!({
                            "errors": [{"display": error}],
                            "provenance": {"executor": "unit_reference", "transport_error": true},
                            "status": "execution_error"
                        });
                        if ingest(&mut record, "reference", &observation).is_ok() {
                            if let Some(slot) = record
                                .get_mut("ledger")
                                .and_then(|x| x.get_mut("reference"))
                            {
                                slot["status"] = json!("execution_error");
                            }
                            println!("{record}");
                        }
                    }
                }
            }
        }
        drop(writer);
        let _ = child.wait();
        return;
    }
    if args.first().is_some_and(|x| x == "--ingest") {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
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
        for line in io::stdin().lock().lines().map_while(Result::ok) {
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

fn run_reference_unit(
    line: &str,
    writer: &mut impl std::io::Write,
    reader: &mut impl std::io::BufRead,
) -> Result<Value, String> {
    let mut record: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
    let unit = record.get("unit").ok_or("missing unit invocation")?;
    if unit.get("invoke").and_then(Value::as_bool) == Some(false) {
        let observation = json!({"errors":[],"provenance":{"executor":"unit_reference","invoked":false},"status":"not_invoked"});
        ingest(&mut record, "reference", &observation)?;
        if let Some(slot) = record
            .get_mut("ledger")
            .and_then(|x| x.get_mut("reference"))
        {
            slot["status"] = json!("not_invoked");
        }
        return Ok(record);
    }
    let mode = unit
        .get("mode")
        .and_then(Value::as_str)
        .ok_or("missing mode")?;
    if mode != "operator" && mode != "transformation" {
        return Err(format!("unsupported unit mode: {mode}"));
    }
    let name = unit.get("name").and_then(Value::as_str).unwrap_or("");
    let param = unit.get("param").and_then(Value::as_str).unwrap_or("");
    let input = unit
        .get("input")
        .and_then(|v| v.get("bytes"))
        .and_then(Value::as_array)
        .ok_or("missing input bytes")?;
    let bytes = input
        .iter()
        .map(|b| {
            b.as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or("invalid input byte")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let capture = unit.get("capture").and_then(Value::as_i64).unwrap_or(0) != 0;
    let override_value = unit
        .get("flags")
        .and_then(|v| v.get("libinjection_override"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let encoded_param = if param.is_empty() {
        "-".to_owned()
    } else {
        hex(param.as_bytes())
    };
    let encoded_input = if bytes.is_empty() {
        "-".to_owned()
    } else {
        hex(&bytes)
    };
    let row = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\n",
        mode,
        name,
        encoded_param,
        encoded_input,
        usize::from(capture),
        override_value
    );
    writer
        .write_all(row.as_bytes())
        .map_err(|e| format!("transport write failed: {e}"))?;
    writer
        .flush()
        .map_err(|e| format!("transport flush failed: {e}"))?;
    let mut response = String::new();
    reader
        .read_line(&mut response)
        .map_err(|e| format!("transport read failed: {e}"))?;
    if response.is_empty() {
        return Err("reference executor closed stdout before responding".into());
    }
    let fields: Vec<_> = response.trim_end().split('\t').collect();
    if fields.len() < 3 {
        return Err(format!("malformed reference response: {response:?}"));
    }
    let observation = if fields[0] == "error" {
        let error_bytes = unhex(fields[2]);
        json!({"errors":[{"bytes":error_bytes,"display":String::from_utf8_lossy(&unhex(fields[2])).to_string()}],"provenance":{"executor":"unit_reference","transport":"persistent-stdin-stdout"}})
    } else {
        let output_bytes = unhex(fields[1]);
        json!({"ret":fields[0]=="1","output":output_bytes,"errors":[],"provenance":{"executor":"unit_reference","transport":"persistent-stdin-stdout"}})
    };
    ingest(&mut record, "reference", &observation)?;
    Ok(record)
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
    let ledger = case
        .get_mut("ledger")
        .and_then(Value::as_object_mut)
        .ok_or("missing ledger")?;
    let slot = ledger
        .get_mut(side)
        .and_then(Value::as_object_mut)
        .ok_or("missing side ledger")?;
    slot.insert("status".into(), json!("observed"));
    for key in ["ret", "output", "capture", "errors", "provenance"] {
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
        let result = if let Some(value) = observed {
            let matches = if assertion
                .get("scope")
                .and_then(Value::as_str)
                .is_some_and(|s| s.starts_with("internal_only"))
            {
                false
            } else if path == "output" {
                let exp = assertion
                    .get("expected_bytes")
                    .cloned()
                    .unwrap_or(Value::Null);
                value == exp
            } else if path == "ret" {
                value
                    .as_bool()
                    .map(|v| v == (expected.as_i64().unwrap_or(0) != 0))
                    .unwrap_or(value == expected)
            } else {
                value == expected
            };
            json!({"observed":value,"assertion":if assertion.get("scope").and_then(Value::as_str).is_some_and(|s| s.starts_with("internal_only")){"not_applicable"}else if matches{"pass"}else{"fail"}})
        } else {
            json!({"observed":null,"assertion":"pending","reason":"observation_missing"})
        };
        if let Some(obj) = assertion.as_object_mut() {
            obj.insert(side.into(), result);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let raw = r#"[{"type":"tfn","name":"x","input":"A","ret":1,"output":"a"}]"#;
        let mut case = convert_unit("u.json", raw).unwrap().remove(0);
        ingest(&mut case, "reference", &json!({"ret":true,"output":[97]})).unwrap();
        assert_eq!(case["ledger"]["reference"]["status"], "observed");
        assert_eq!(
            case["ledger"]["assertions"][1]["reference"]["assertion"],
            "pass"
        );
        assert_eq!(case["ledger"]["implementation"]["status"], "pending");
        assert_eq!(case["ledger"]["compatibility"], "pending");
    }
}
