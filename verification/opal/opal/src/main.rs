use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::Duration;

type WriteCompletion = SyncSender<Result<(), String>>;
type WriteCommand = (Vec<u8>, WriteCompletion);

/// A line-oriented persistent adapter process. One process is reused for all cases.
struct Worker {
    child: Child,
    input: SyncSender<WriteCommand>,
    lines: Receiver<io::Result<String>>,
    name: String,
}

impl Worker {
    fn deadline() -> Duration {
        std::env::var("OPAL_LINE_DEADLINE_MS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|n| *n > 0)
            .map(Duration::from_millis)
            .unwrap_or(Duration::from_secs(5))
    }

    fn start(exe: &str) -> Result<Self, String> {
        Self::start_command(exe, &[])
    }

    fn start_command(exe: &str, args: &[&str]) -> Result<Self, String> {
        let mut command = Command::new(exe);
        command.args(args);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // Give the adapter and any descendants a private group so a timed-out
            // shell wrapper cannot leave grandchildren holding its pipes open.
            command.process_group(0);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("cannot start {exe}: {e}"))?;
        let mut input = child.stdin.take().ok_or("missing child stdin")?;
        let (sender, commands) = mpsc::sync_channel::<(Vec<u8>, SyncSender<Result<(), String>>)>(1);
        std::thread::spawn(move || {
            while let Ok((line, done)) = commands.recv() {
                let result = input
                    .write_all(&line)
                    .and_then(|()| input.write_all(b"\n"))
                    .and_then(|()| input.flush())
                    .map_err(|e| e.to_string());
                if done.send(result).is_err() {
                    break;
                }
            }
        });
        let output = child.stdout.take().ok_or("missing child stdout")?;
        let (stdout_sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            let mut output = io::BufReader::new(output);
            loop {
                let mut line = String::new();
                match output.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if stdout_sender.send(Ok(line)).is_err() {
                            break;
                        }
                    }
                    Err(error) => {
                        let _ = stdout_sender.send(Err(error));
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            input: sender,
            lines,
            name: exe.into(),
        })
    }

    fn request(&mut self, input: &Value) -> Result<Value, String> {
        self.request_recovering(input, Self::deadline())
    }

    fn request_recovering(&mut self, input: &Value, deadline: Duration) -> Result<Value, String> {
        match self.request_with_timeout(input, deadline) {
            Ok(value) => Ok(value),
            Err(error) => {
                let executable = self.name.clone();
                // A timed-out reader may still own a partial line. Never reuse
                // that stream: terminate it and start a clean adapter before the
                // next case. The caller retains this request's original error.
                let replacement = Self::start(&executable)
                    .map_err(|restart| format!("{error}; adapter restart failed: {restart}"))?;
                *self = replacement;
                Err(error)
            }
        }
    }

    fn request_with_timeout(&mut self, input: &Value, deadline: Duration) -> Result<Value, String> {
        let bytes = serde_json::to_vec(input).map_err(|e| e.to_string())?;
        let (done, completion) = mpsc::sync_channel(1);
        self.input
            .send((bytes, done))
            .map_err(|e| format!("{} stdin writer stopped: {e}", self.name))?;
        match completion.recv_timeout(deadline) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(format!("{} stdin: {e}", self.name)),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return Err(format!("{} stdin write deadline exceeded", self.name));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(format!("{} stdin writer exited", self.name));
            }
        }
        let line = match self.lines.recv_timeout(deadline) {
            Ok(Ok(line)) => line,
            Ok(Err(e)) => return Err(format!("{} stdout: {e}", self.name)),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return Err(format!("{} stdout response deadline exceeded", self.name));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(format!(
                    "{} exited before replying (status {:?})",
                    self.name,
                    self.child.try_wait().ok().flatten()
                ));
            }
        };
        serde_json::from_str(&line).map_err(|e| format!("{} returned invalid JSON: {e}", self.name))
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            // SAFETY-free process-group termination: the child is its own group
            // leader (configured in `start`), and a negative PID targets the group.
            let _ = Command::new("kill")
                .args(["-KILL", "--"])
                .arg(format!("-{}", self.child.id()))
                .status();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn normalize(v: &Value) -> Value {
    // Compare the complete behavioral contract while excluding adapter identity.
    let mut out = serde_json::Map::new();
    for key in ["accepted", "transactions", "error"] {
        if let Some(value) = v.get(key) {
            let mut value = value.clone();
            if key == "transactions"
                && let Some(txs) = value.as_array_mut()
            {
                for tx in txs {
                    // Phase arrays are raw adapter evidence. Compare a second,
                    // keyed view so a skipped callback cannot masquerade as a
                    // zero return from an executed callback.
                    if let (Some(ids), Some(values)) =
                        (tx["phase_ids"].as_array(), tx["returns"].as_array())
                    {
                        let keyed: Vec<_> = ids
                            .iter()
                            .zip(values)
                            .map(|(id, value)| json!({"phase_id":id,"return":value}))
                            .collect();
                        tx["phase_results"] = Value::Array(keyed);
                    }
                    if let Some(logs) = tx.get("logs").and_then(Value::as_array).cloned() {
                        // Keep the exact source observations alongside the semantic view.
                        tx["raw_logs"] = Value::Array(logs.clone());
                        tx["logs"] = Value::Array(logs.iter().map(normalize_rule_log).collect());
                    }
                    // Keep raw audit bytes in the adapter outcome; compare a
                    // parsed semantic view and make absent/malformed records explicit.
                    let audit = audit_observation(tx);
                    tx["audit_observation"] = audit;
                    tx.as_object_mut().map(|object| object.remove("audit_raw"));
                }
            }
            out.insert(key.into(), value);
        }
    }
    Value::Object(out)
}

fn audit_observation(tx: &Value) -> Value {
    match tx.get("audit_raw") {
        None | Some(Value::Null) => json!({"status":"missing"}),
        Some(Value::String(raw)) => match parse_audit_json(raw) {
            Ok(record) => json!({"status":"valid","record":normalize_audit_record(record)}),
            // Invalid observations are not interchangeable: retain both the
            // exact evidence and parser diagnosis so distinct corruption can
            // never collapse to a false equality.
            Err(error) => json!({"status":"invalid","raw":raw,"error":error.to_string()}),
        },
        Some(other) => {
            json!({"status":"invalid","raw":other,"error":format!("audit_raw must be a JSON string, got {}", other_type(other))})
        }
    }
}

// Recognize the reference adapter's quoted diagnostic transport without
// treating it as a parsed audit record. The original transport remains evidence.
fn is_reference_diagnostic_transport(raw: &Value) -> bool {
    let text = match raw {
        Value::String(text) => text.clone(),
        Value::Object(object) if object.len() == 1 => {
            let Some(Value::String(hex)) = object.get("byte_hex") else {
                return false;
            };
            if hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return false;
            }
            let bytes: Vec<u8> = hex
                .as_bytes()
                .chunks(2)
                .map(|pair| {
                    let digit = |b: u8| match b {
                        b'0'..=b'9' => b - b'0',
                        b'a'..=b'f' => b - b'a' + 10,
                        b'A'..=b'F' => b - b'A' + 10,
                        _ => 0,
                    };
                    digit(pair[0]) * 16 + digit(pair[1])
                })
                .collect();
            String::from_utf8_lossy(&bytes).into_owned()
        }
        _ => return false,
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    value.as_object().is_some_and(|_| {
        value
            .get("transaction")
            .and_then(Value::as_object)
            .is_some_and(|tx| {
                tx.get("request").is_some_and(Value::is_object)
                    && tx.get("response").is_some_and(Value::is_object)
            })
    })
}

// Prove only the small configuration-only subset where audit is necessarily
// disabled. Any syntax outside this allowlist deliberately declines inference.
fn audit_provably_disabled(rules: Option<&str>) -> bool {
    let Some(rules) = rules else { return false };
    let bytes = rules.as_bytes();
    if bytes.iter().enumerate().any(|(i, b)| {
        (*b == b'\r' && bytes.get(i + 1) != Some(&b'\n'))
            || (b.is_ascii_control() && !matches!(*b, b'\r' | b'\n' | b'\t'))
    }) || rules.lines().any(|line| line.ends_with('\\'))
    {
        return false;
    }
    rules.lines().all(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return true;
        }
        let mut words = line.split_ascii_whitespace();
        let Some(directive) = words.next() else {
            return true;
        };
        let Some(value) = words.next() else {
            return false;
        };
        if words.next().is_some() {
            return false;
        }
        if directive.eq_ignore_ascii_case("SecAuditEngine") {
            value.eq_ignore_ascii_case("Off")
        } else if directive.eq_ignore_ascii_case("SecRuleEngine") {
            ["On", "Off", "DetectionOnly"]
                .iter()
                .any(|v| value.eq_ignore_ascii_case(v))
        } else if directive.eq_ignore_ascii_case("SecRequestBodyAccess")
            || directive.eq_ignore_ascii_case("SecResponseBodyAccess")
        {
            ["On", "Off"].iter().any(|v| value.eq_ignore_ascii_case(v))
        } else {
            false
        }
    })
}

fn parse_audit_json(raw: &str) -> Result<Value, String> {
    // ModSecurity's public rendering can be multipart-only or append JSON to
    // the native A--Z format. Normalize the portable sections when present.
    let sections = parse_audit_sections(raw);
    if !sections.is_empty() {
        return Ok(Value::Object(sections));
    }
    let start = raw.find('{').unwrap_or(0);
    let parsed: Value = serde_json::from_str(&raw[start..]).map_err(|error| error.to_string())?;
    if let Some(sections) = audit_json_sections(parsed.clone()) {
        return Ok(sections);
    }
    if parsed.get("transaction_id").is_some_and(|v| match v {
        Value::String(s) => !s.is_empty(),
        Value::Number(_) => true,
        _ => false,
    }) {
        return Ok(normalize_audit_record(parsed));
    }
    Err("unsupported JSON audit record shape".to_owned())
}

fn audit_json_sections(value: Value) -> Option<Value> {
    let tx = value.get("transaction")?;
    if !tx.is_object() {
        return None;
    }
    let request = tx.get("request")?;
    let response = tx.get("response")?;
    if !request.is_object() || !response.is_object() {
        return None;
    }
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    let uri = request.get("uri").and_then(Value::as_str).unwrap_or("");
    let version = request
        .get("http_version")
        .and_then(Value::as_str)
        .unwrap_or("");
    let protocol = response
        .get("protocol")
        .and_then(Value::as_str)
        .unwrap_or("HTTP/1.1");
    let status = response
        .get("http_code")
        .map_or("".into(), Value::to_string);
    let messages = tx
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let headers = messages
        .iter()
        .map(|m| {
            let msg = m
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("")
                .replace("\\\"", "\"");
            let details = m.get("details").cloned().unwrap_or(Value::Null);
            let id = details.get("ruleId").and_then(Value::as_str).unwrap_or("");
            let severity = details
                .get("severity")
                .and_then(Value::as_str)
                .unwrap_or("0");
            format!("{msg} [id \"{id}\"] [status \"{severity}\"]")
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(
        json!({"A":"   0  0", "B":format!("{method} {uri} HTTP/{version}"),
        "F":format!("{protocol} {status}"), "H":headers, "Z":""}),
    )
}

fn parse_audit_sections(raw: &str) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    let mut current: Option<char> = None;
    let mut content = String::new();
    let flush =
        |out: &mut serde_json::Map<String, Value>, current: Option<char>, content: &mut String| {
            if let Some(section) = current {
                out.insert(section.to_string(), json!(content.trim_end_matches('\n')));
            }
            content.clear();
        };
    for line in raw.lines() {
        if let Some(marker) = line.strip_prefix("---------------------------")
            && let Some(section) = marker.chars().next().filter(|c| c.is_ascii_uppercase())
        {
            flush(&mut out, current, &mut content);
            current = Some(section);
            continue;
        }
        if current.is_some() {
            content.push_str(line);
            content.push('\n');
        }
    }
    flush(&mut out, current, &mut content);
    out
}

fn other_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn normalize_audit_record(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(key, _)| {
                    // Volatile render metadata is not semantic; retain IDs and their
                    // relationships rather than erasing transaction identity.
                    !matches!(
                        key.to_ascii_lowercase().as_str(),
                        "timestamp" | "time_stamp" | "wall_clock"
                    )
                })
                .map(|(key, value)| (key, normalize_audit_record(value)))
                .collect(),
        ),
        Value::Array(values) => {
            Value::Array(values.into_iter().map(normalize_audit_record).collect())
        }
        other => other,
    }
}

/// Ignore only engine-generated lead-in wording on recognized RULE records.
/// All structured fields, event order, unknown records and original bytes remain observable.
fn normalize_rule_log(value: &Value) -> Value {
    let Some(line) = value.as_str() else {
        return value.clone();
    };
    let Some(marker) = line.find(" [") else {
        return value.clone();
    };
    let prefix = &line[..marker];
    if !prefix.contains("RULE") && !prefix.contains("Warning") && !prefix.contains("Access denied")
    {
        return value.clone();
    }
    let mut fields = serde_json::Map::new();
    let bytes = line.as_bytes();
    let mut i = marker + 1;
    while i < bytes.len() {
        if bytes[i] != b'[' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let Some(end_rel) = line[start..].find(']') else {
            break;
        };
        let end = start + end_rel;
        let item = &line[start..end];
        if let Some((key, raw)) = item.trim().split_once(' ')
            && let Some(raw) = raw
                .trim()
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
        {
            fields.entry(key.to_owned()).or_insert_with(|| json!(raw));
        }
        i = end + 1;
    }
    // Only normalize a record whose rule identity and message data can be retained.
    if fields.contains_key("id") || fields.contains_key("msg") {
        json!({"kind":"rule_log","fields":fields})
    } else {
        value.clone()
    }
}

fn normalize_for(v: &Value, reference: bool, audit_disabled: bool) -> Value {
    let mut normalized = normalize(v);
    if audit_disabled && let Some(txs) = normalized["transactions"].as_array_mut() {
        for (index, tx) in txs.iter_mut().enumerate() {
            let source = v
                .get("transactions")
                .and_then(Value::as_array)
                .and_then(|xs| xs.get(index));
            let raw_absent = source.is_some_and(|x| x.get("audit_raw").is_none());
            let logs_valid =
                source.is_some_and(|x| x.get("audit_logs").is_some_and(Value::is_array));
            let diagnostic_valid = source
                .and_then(|x| x.get("audit_raw"))
                .is_some_and(is_reference_diagnostic_transport);
            let accepted = v.get("accepted") == Some(&Value::Bool(true));
            let candidate_disabled = !reference
                && accepted
                && raw_absent
                && logs_valid
                && source
                    .is_some_and(|x| x.get("audit_error") == Some(&json!("audit unavailable")));
            let reference_disabled = reference
                && accepted
                && diagnostic_valid
                && logs_valid
                && source.is_some_and(|x| x.get("audit_error").is_none());
            if reference_disabled || candidate_disabled {
                tx["audit_observation"] = json!({"status":"disabled"});
                if candidate_disabled {
                    tx.as_object_mut()
                        .map(|object| object.remove("audit_error"));
                }
            }
        }
    }
    if v["accepted"] == false
        && let Some(cause) = rejection_cause(v, reference)
    {
        normalized["rejection_cause"] = json!(match cause {
            RejectionCause::Syntax => "syntax",
            RejectionCause::Configuration => "configuration",
            RejectionCause::Compilation => "compilation",
        });
    }
    normalized
}

fn category(a: &Value, r: &Value) -> Vec<String> {
    let mut paths = Vec::new();
    // byte_hex is an intentionally unsupported transport tag. Never let it
    // compare as an ordinary string (or silently accept identical unknown
    // encodings); report the path so callers fail closed pending a decoder.
    fn tagged(v: &Value, path: &str, out: &mut Vec<String>) {
        match v {
            Value::Object(m) if m.contains_key("byte_hex") => out.push(path.to_owned()),
            Value::Object(m) => {
                for (k, x) in m {
                    tagged(x, &format!("{path}/{k}"), out);
                }
            }
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    tagged(x, &format!("{path}/{i}"), out);
                }
            }
            _ => {}
        }
    }
    tagged(a, "", &mut paths);
    tagged(r, "", &mut paths);
    fn walk(a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
        if a == b {
            return;
        }
        match (a, b) {
            (Value::Object(aa), Value::Object(bb)) => {
                for k in aa.keys().chain(bb.keys()) {
                    if k == "raw_logs" {
                        continue;
                    }
                    if aa.get(k) != bb.get(k) {
                        if let (Some(x), Some(y)) = (aa.get(k), bb.get(k)) {
                            walk(x, y, &format!("{path}/{k}"), out);
                        } else {
                            out.push(format!("{path}/{k}"));
                        }
                    }
                }
            }
            (Value::Array(aa), Value::Array(bb)) => {
                for i in 0..aa.len().max(bb.len()) {
                    match (aa.get(i), bb.get(i)) {
                        (Some(x), Some(y)) => walk(x, y, &format!("{path}/{i}"), out),
                        _ => out.push(format!("{path}/{i}")),
                    }
                }
            }
            _ => out.push(if path.is_empty() {
                "/".into()
            } else {
                path.into()
            }),
        }
    }
    walk(a, r, "", &mut paths);
    paths.sort();
    paths.dedup();
    paths
}

/// Stable semantic identity for reduction: the JSON location is only one part
/// of the key; phase and rule/action/variable context prevent substitution by
/// an unrelated difference at the same location.
fn discrepancy_fingerprint(
    input: &Value,
    paths: &[String],
    actual: &Value,
    reference: &Value,
) -> Vec<String> {
    // Bind each path to its actual observations and source transaction, rather
    // than guessing a rule from the first SecRule in the file. This prevents
    // delta debugging from substituting an unrelated transaction at the same
    // array location after an earlier transaction has been deleted.
    let mut identities = Vec::new();
    for path in paths {
        let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
        let tx_index = if parts.first() == Some(&"transactions") {
            parts.get(1).and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        };
        let source = tx_index.and_then(|i| input["transactions"].get(i));
        let a = lookup_pointer(actual, path);
        let r = lookup_pointer(reference, path);
        let location = if tx_index.is_some() && parts.len() >= 3 {
            // Transaction array positions are unstable under deletion. Replace
            // the ordinal with the complete source transaction identity, while
            // retaining the field suffix and observed values.
            format!(
                "/transactions/@source:{}",
                source.map_or("null".into(), Value::to_string)
            ) + &format!("/{}", parts[2..].join("/"))
        } else {
            path.to_owned()
        };
        identities.push(format!(
            "{location}|actual:{}|reference:{}",
            a.map_or("null".into(), Value::to_string),
            r.map_or("null".into(), Value::to_string)
        ));
    }
    identities.sort();
    identities
}

fn lookup_pointer<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    value.pointer(path)
}

fn bytes(v: &Value) -> bool {
    v.is_string()
        || v.as_array()
            .is_some_and(|a| a.iter().all(|x| x.as_u64().is_some_and(|n| n <= 255)))
}

fn valid_case(v: &Value) -> Result<(), String> {
    if v.get("v").and_then(Value::as_u64) != Some(1) {
        return Err("v must be 1".into());
    }
    if !bytes(&v["rules"]) {
        return Err("rules must be a UTF-8 string or byte array".into());
    }
    let txs = v["transactions"]
        .as_array()
        .ok_or("transactions must be an array")?;
    if let Some(probes) = v.get("probes")
        && !probes
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string))
    {
        return Err("probes must be strings".into());
    }
    if let Some(probes) = v.get("probes").and_then(Value::as_array) {
        for probe in probes {
            let name = probe.as_str().ok_or("probes must be strings")?;
            let Some(key) = name.strip_prefix("TX:") else {
                return Err(format!(
                    "unsupported variable probe {name:?}; only TX:key is supported"
                ));
            };
            if key.is_empty() || key.contains(':') {
                return Err(format!("unsupported TX probe key {key:?}"));
            }
        }
    }
    for (i, tx) in txs.iter().enumerate() {
        let obj = tx
            .as_object()
            .ok_or_else(|| format!("transaction {i} must be an object"))?;
        for key in [
            "client_ip",
            "server_ip",
            "method",
            "uri",
            "version",
            "protocol",
        ] {
            if obj.get(key).is_some_and(|x| !bytes(x)) {
                return Err(format!("transaction {i}.{key} must be bytes"));
            }
        }
        for key in ["client_port", "server_port", "status", "wait_ms"] {
            if obj.get(key).is_some_and(|x| x.as_u64().is_none()) {
                return Err(format!(
                    "transaction {i}.{key} must be a nonnegative integer"
                ));
            }
        }
        if obj
            .get("wait_ms")
            .and_then(Value::as_u64)
            .is_some_and(|ms| ms > 60_000)
        {
            return Err(format!(
                "transaction {i}.wait_ms exceeds the 60000 ms safety bound"
            ));
        }
        for key in ["request_body", "response_body"] {
            if obj
                .get(key)
                .is_some_and(|x| !x.as_array().is_some_and(|a| a.iter().all(bytes)))
            {
                return Err(format!(
                    "transaction {i}.{key} must be an array of byte chunks"
                ));
            }
        }
        for key in ["request_headers", "response_headers"] {
            if let Some(h) = obj.get(key)
                && !h.as_array().is_some_and(|a| {
                    a.iter().all(|pair| {
                        pair.as_array()
                            .is_some_and(|p| p.len() == 2 && bytes(&p[0]) && bytes(&p[1]))
                    })
                })
            {
                return Err(format!("transaction {i}.{key} must contain byte pairs"));
            }
        }
    }
    Ok(())
}

fn outcome_complete(v: &Value, input: &Value) -> Result<(), String> {
    if !(v.get("engine").is_some_and(Value::is_string)
        && v.get("version").is_some_and(Value::is_string)
        && v.get("accepted").is_some_and(Value::is_boolean)
        && v.get("load_result").is_some_and(Value::is_number)
        && v.get("rejection_reason").is_some_and(Value::is_string)
        && v.get("transactions").is_some_and(Value::is_array))
    {
        return Err("missing required top-level outcome fields".into());
    }
    if !v["accepted"].as_bool().unwrap_or(false) {
        if !v["transactions"].as_array().is_some_and(Vec::is_empty) {
            return Err("rejected load must not report executed transactions".into());
        }
        return Ok(());
    }
    let expected = input["transactions"].as_array().map_or(0, Vec::len);
    let outcomes = v["transactions"]
        .as_array()
        .ok_or("transactions is not an array")?;
    if outcomes.len() != expected {
        return Err(format!(
            "transaction count mismatch: expected {expected}, got {}",
            outcomes.len()
        ));
    }
    let requested: Vec<&str> = input
        .get("probes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    for (i, tx) in outcomes.iter().enumerate() {
        if tx["index"].as_u64() != Some(i as u64)
            || !tx["returns"]
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_number))
            || !tx["phase_ids"].as_array().is_some_and(|ids| {
                ids.len() == tx["returns"].as_array().map_or(0, Vec::len)
                    && ids.iter().all(Value::is_number)
            })
            || !tx.get("intervention").is_some()
            || !tx["logs"].is_array()
        {
            return Err(format!(
                "transaction {i} lacks ordered lifecycle, intervention, or log observations"
            ));
        }
        let phase_ids = tx["phase_ids"].as_array().unwrap();
        let ids: Vec<u64> = phase_ids.iter().filter_map(Value::as_u64).collect();
        let prefix_len = ids.len().saturating_sub(1);
        if ids.last() != Some(&7)
            || prefix_len > 6
            || ids[..prefix_len] != (1..=prefix_len as u64).collect::<Vec<_>>()
            || (prefix_len < 6 && tx["intervention"].is_null())
        {
            return Err(format!(
                "transaction {i} has malformed phase sequence or missing intervention"
            ));
        }
        let expected_probe_ids: Vec<u64> = ids[..prefix_len].to_vec();
        let probe_ids = tx["probe_phase_ids"]
            .as_array()
            .ok_or_else(|| format!("transaction {i} lacks explicit probe_phase_ids"))?;
        if probe_ids
            .iter()
            .filter_map(Value::as_u64)
            .collect::<Vec<_>>()
            != expected_probe_ids
        {
            return Err(format!(
                "transaction {i} probe phase IDs do not align with executed phases"
            ));
        }
        let samples = tx["probes"]
            .as_array()
            .ok_or_else(|| format!("transaction {i} lacks phase probe samples"))?;
        if samples.len() != expected_probe_ids.len() {
            return Err(format!(
                "transaction {i} probe sample count does not match executed phases"
            ));
        }
        for (phase, sample) in samples.iter().enumerate() {
            if !sample.is_object()
                || requested
                    .iter()
                    .any(|key| !sample.get(*key).is_some_and(Value::is_array))
            {
                return Err(format!(
                    "transaction {i} phase {phase} omits a requested probe"
                ));
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RejectionCause {
    Syntax,
    Configuration,
    Compilation,
}

/// Classify only public diagnostics that identify a broad load-failure class.
/// Unknown and unrecognized forms remain inconclusive rather than being
/// conflated into one generic rejection.
fn rejection_cause(outcome: &Value, reference: bool) -> Option<RejectionCause> {
    let message = outcome.get("rejection_reason")?.as_str()?;
    if reference {
        if message.starts_with("Configuration error:") {
            return Some(RejectionCause::Configuration);
        }
        if message.starts_with("Compilation error:") {
            return Some(RejectionCause::Compilation);
        }
        if message.contains("Syntax error") || message.contains("syntax error") {
            return Some(RejectionCause::Syntax);
        }
    } else {
        if message.starts_with("Compile: Config") {
            return Some(RejectionCause::Configuration);
        }
        if message.starts_with("Compile: Error") {
            return Some(RejectionCause::Compilation);
        }
        if message.starts_with("Compile: Syntax") {
            return Some(RejectionCause::Syntax);
        }
    }
    None
}

fn rejection_is_inconclusive(actual: &Value, reference: &Value) -> bool {
    if actual["accepted"] != false || reference["accepted"] != false {
        return false;
    }
    !matches!(
        (
            rejection_cause(actual, false),
            rejection_cause(reference, true),
        ),
        (Some(_), Some(_))
    )
}

// Invalid/unparsed audit payloads carry evidence but cannot establish parity.
// Keep the transaction index in the diagnostic, including when both sides
// have the same parser failure or unsupported transport shape.
fn audit_uncomparable(actual: &Value, reference: &Value) -> Vec<usize> {
    let mut indexes = Vec::new();
    let a = actual.get("transactions").and_then(Value::as_array);
    let r = reference.get("transactions").and_then(Value::as_array);
    for i in 0..a.map_or(0, Vec::len).max(r.map_or(0, Vec::len)) {
        let invalid = [a.and_then(|xs| xs.get(i)), r.and_then(|xs| xs.get(i))]
            .into_iter()
            .flatten()
            .any(|tx| tx["audit_observation"]["status"] == "invalid");
        if invalid {
            indexes.push(i);
        }
    }
    indexes
}

fn process(line: &str, actual: &mut Worker, reference: &mut Worker) -> Value {
    let parsed: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return json!({"status":"invalid_input","error":e.to_string()}),
    };
    if let Err(error) = valid_case(&parsed) {
        return json!({"id":parsed.get("id"),"status":"unsupported","error":error,"input":parsed});
    }
    let (a, r) = match (actual.request(&parsed), reference.request(&parsed)) {
        (Ok(a), Ok(r)) => (a, r),
        (a, r) => {
            return execution_error(&parsed, a, r);
        }
    };
    if let Err(side) = outcome_complete(&a, &parsed)
        .and_then(|()| outcome_complete(&r, &parsed).map_err(|e| format!("reference: {e}")))
    {
        return json!({"id":parsed.get("id"),"status":"execution_error","error":format!("incomplete adapter outcome: {side}"),"actual":a,"reference":r,"input":parsed});
    }
    let disabled = audit_provably_disabled(parsed.get("rules").and_then(Value::as_str));
    let na = normalize_for(&a, false, disabled);
    let nr = normalize_for(&r, true, disabled);
    let paths = category(&na, &nr);
    let audit_indexes = audit_uncomparable(&na, &nr);
    let fingerprint = discrepancy_fingerprint(&parsed, &paths, &na, &nr);
    // Preserve diagnostics in raw outcomes; compare only the conservative
    // cross-engine taxonomy added to normalized results.
    let inconclusive_rejections = rejection_is_inconclusive(&a, &r);
    let minimized = if paths.is_empty() || inconclusive_rejections || !audit_indexes.is_empty() {
        None
    } else {
        Some(reduce(parsed.clone(), actual, reference, &fingerprint))
    };
    let status = if inconclusive_rejections || !audit_indexes.is_empty() {
        "inconclusive"
    } else if paths.is_empty() {
        "equal"
    } else {
        "different"
    };
    json!({"id":parsed.get("id"),"status":status,"category":paths,"fingerprint":fingerprint,"actual_raw":a,"reference_raw":r,"actual_normalized":na,"reference_normalized":nr,"input":parsed,"minimized_input":minimized,"note":if !audit_indexes.is_empty() {Some(format!("audit observations are uncomparable at transaction indexes {audit_indexes:?}; inspect actual_raw and reference_raw"))} else if inconclusive_rejections {Some("both implementations rejected the rules but public diagnostics do not establish a shared semantic cause".to_owned())} else {None}})
}

fn execution_error(
    input: &Value,
    actual: Result<Value, String>,
    reference: Result<Value, String>,
) -> Value {
    json!({"id":input.get("id"),"status":"execution_error",
        "actual_error":actual.as_ref().err(),"reference_error":reference.as_ref().err(),
        "actual_raw":actual.ok(),"reference_raw":reference.ok(),"input":input})
}

fn reduce(
    mut input: Value,
    actual: &mut Worker,
    reference: &mut Worker,
    expected: &[String],
) -> Value {
    // Greedy structural delta debugging. Accept only candidates retaining the same observed paths.
    loop {
        let mut changed = false;
        let txs = input["transactions"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for i in 0..txs.len() {
            let mut candidate = input.clone();
            candidate["transactions"]
                .as_array_mut()
                .map(|a| a.remove(i));
            if same_discrepancy(&candidate, actual, reference, expected) {
                input = candidate;
                changed = true;
                break;
            }
        }
        if changed {
            continue;
        }
        if let Some(rules) = input["rules"].as_str() {
            let lines: Vec<_> = rules.lines().collect();
            for i in 0..lines.len() {
                let candidate_rules = lines
                    .iter()
                    .enumerate()
                    .filter_map(|(j, s)| (i != j).then_some(*s))
                    .collect::<Vec<_>>()
                    .join("\n");
                let mut candidate = input.clone();
                candidate["rules"] = json!(candidate_rules);
                if same_discrepancy(&candidate, actual, reference, expected) {
                    input = candidate;
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            return input;
        }
    }
}

fn same_discrepancy(
    input: &Value,
    actual: &mut Worker,
    reference: &mut Worker,
    expected: &[String],
) -> bool {
    match (actual.request(input), reference.request(input)) {
        (Ok(a), Ok(r)) => {
            let disabled = audit_provably_disabled(input.get("rules").and_then(Value::as_str));
            let na = normalize_for(&a, false, disabled);
            let nr = normalize_for(&r, true, disabled);
            let paths = category(&na, &nr);
            let audit_indexes = audit_uncomparable(&na, &nr);
            !paths.is_empty()
                && !rejection_is_inconclusive(&a, &r)
                && audit_indexes.is_empty()
                && discrepancy_fingerprint(input, &paths, &na, &nr) == expected
        }
        _ => false,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let actual = args.next().unwrap_or_else(|| "opal-candidate".into());
    let reference = args.next().unwrap_or_else(|| "opal-reference".into());
    let (mut actual, mut reference) = match (Worker::start(&actual), Worker::start(&reference)) {
        (Ok(a), Ok(r)) => (a, r),
        (a, r) => {
            eprintln!(
                "adapter startup failed: actual={:?}; reference={:?}",
                a.err(),
                r.err()
            );
            std::process::exit(2);
        }
    };
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let result = match line {
            Ok(s) => process(&s, &mut actual, &mut reference),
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

    fn fixture_worker(name: &str) -> Worker {
        let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        Worker::start_command("/bin/sh", &[&path]).unwrap()
    }
    #[test]
    fn audit_records_compare_semantically_while_preserving_raw_values() {
        let a = json!({"audit_raw":"--A--\nmetadata\n{\"transaction_id\":\"a\",\"timestamp\":\"12:00\",\"messages\":[{\"id\":\"9\",\"message\":\"blocked\"}]}"});
        let b = json!({"audit_raw":"--A--\nmetadata\n{\"transaction_id\":\"a\",\"timestamp\":\"13:00\",\"messages\":[{\"id\":\"9\",\"message\":\"blocked\"}]}"});
        let na = audit_observation(&a);
        let nb = audit_observation(&b);
        assert_eq!(na, nb);
        assert_ne!(a["audit_raw"], b["audit_raw"]);
        let changed = json!({"audit_raw":"{\"transaction_id\":\"a\",\"timestamp\":\"13:00\",\"messages\":[{\"id\":\"9\",\"message\":\"allowed\"}]}"});
        assert_ne!(na, audit_observation(&changed));
    }

    #[test]
    fn audit_absence_and_malformed_record_are_explicit() {
        assert_eq!(audit_observation(&json!({})), json!({"status":"missing"}));
        let invalid = audit_observation(&json!({"audit_raw":"not json"}));
        assert_eq!(invalid["status"], "invalid");
        assert_eq!(invalid["raw"], "not json");
        let other = audit_observation(&json!({"audit_raw":"also not json"}));
        assert_ne!(invalid, other);
        let unknown_shape = audit_observation(&json!({"audit_raw":"{\"unexpected\":true}"}));
        assert_eq!(unknown_shape["status"], "invalid");
        assert_eq!(unknown_shape["raw"], "{\"unexpected\":true}");
        let bad = json!({"transactions":[{"audit_raw":"bad"}]});
        let bad_a = normalize_for(&bad, false, false);
        let bad_r = normalize_for(&bad, true, false);
        assert_eq!(audit_uncomparable(&bad_a, &bad_r), [0]);
        let unsupported = audit_observation(&json!({"audit_raw":{"byte_hex":"00"}}));
        assert_eq!(unsupported["raw"]["byte_hex"], "00");
        let unsupported_a = normalize_for(
            &json!({"transactions":[{"audit_raw":{"byte_hex":"00"}}]}),
            false,
            false,
        );
        let unsupported_r =
            normalize_for(&json!({"transactions":[{"audit_raw":"{}"}]}), true, false);
        assert_eq!(audit_uncomparable(&unsupported_a, &unsupported_r), [0]);
    }

    #[test]
    fn audit_comparability_tracks_multiple_transactions_without_erasing_differences() {
        let valid = json!({"transactions":[{"audit_raw":"{\"transaction_id\":1}"},{"audit_raw":"bad"},{"audit_raw":"nope"}]});
        let other = json!({"transactions":[{"audit_raw":"{\"transaction_id\":2}"},{"audit_raw":"bad"},{"audit_raw":"different"}]});
        let valid = normalize_for(&valid, false, false);
        let other = normalize_for(&other, true, false);
        assert_eq!(audit_uncomparable(&valid, &other), [1, 2]);
        let a = audit_observation(&json!({"audit_raw":"{\"transaction_id\":1}"}));
        let b = audit_observation(&json!({"audit_raw":"{\"transaction_id\":2}"}));
        assert_ne!(a, b, "valid semantic audit differences remain observable");
    }
    #[test]
    fn byte_hex_representation_roundtrips_and_nested_logs_compare_exactly() {
        let bytes = [0x61, 0xff, 0x00, 0xc3];
        let wire = json!({"byte_hex":"61ff00c3"});
        let encoded = wire["byte_hex"].as_str().unwrap();
        let decoded = encoded
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(decoded, bytes);
        let a = json!({"logs":[{"rule":{"byte_hex":"ff"},"message":{"byte_hex":"6100"}}]});
        let b = json!({"logs":[{"rule":{"byte_hex":"fe"},"message":{"byte_hex":"6100"}}]});
        assert_eq!(
            category(&a, &b),
            ["/logs/0/message", "/logs/0/rule", "/logs/0/rule/byte_hex"]
        );
    }
    #[test]
    fn incomplete_adapters_fail_closed() {
        let out = process(
            r#"{"v":1,"id":"x","rules":"","transactions":[]}"#,
            &mut Worker::start("/bin/cat").unwrap(),
            &mut Worker::start("/bin/cat").unwrap(),
        );
        assert_eq!(out["status"], "execution_error");
        assert!(
            out["error"]
                .as_str()
                .unwrap()
                .contains("incomplete adapter outcome")
        );
    }

    #[test]
    fn short_deadline_reports_hung_child_and_drop_reaps_it() {
        let mut worker = fixture_worker("hang.sh");
        let error = worker
            .request_with_timeout(&json!({}), Duration::from_secs(2))
            .unwrap_err();
        assert!(
            error.contains("stdout response deadline exceeded"),
            "{error}"
        );
        let pid = worker.child.id();
        drop(worker);
        assert!(
            !Command::new("kill")
                .arg("-0")
                .arg(pid.to_string())
                .status()
                .unwrap()
                .success()
        );
    }
    #[test]
    fn partial_line_timeout_is_bounded_reaped_and_restarted() {
        let mut worker = fixture_worker("partial.sh");
        let first_pid = worker.child.id();
        let error = worker
            .request_recovering(&json!({}), Duration::from_millis(30))
            .unwrap_err();
        assert!(
            error.contains("stdout response deadline exceeded"),
            "{error}"
        );
        assert_ne!(
            worker.child.id(),
            first_pid,
            "timed-out worker was not replaced"
        );
        drop(worker);
    }

    #[test]
    fn invalid_reply_is_execution_failure_not_a_comparison() {
        let mut worker = fixture_worker("invalid.sh");
        let error = worker
            .request_with_timeout(&json!({}), Duration::from_secs(1))
            .unwrap_err();
        assert!(error.contains("invalid JSON"), "{error}");
        drop(worker);
    }
    #[test]
    fn normalized_load_result_compares_acceptance_not_adapter_count() {
        let candidate = normalize(&json!({"accepted":true,"load_result":0}));
        let reference = normalize(&json!({"accepted":true,"load_result":1}));
        assert_eq!(candidate, reference);
        assert!(candidate.get("load_result").is_none());
        assert_eq!(json!({"load_result":0})["load_result"], 0);
    }

    #[test]
    fn audit_disabled_proof_is_strict_and_case_insensitive() {
        for rules in [
            "",
            " # comment\n",
            "SecAuditEngine Off",
            "secruleengine DetectionOnly\nSecAuditEngine off\nSecRequestBodyAccess On\nSecResponseBodyAccess OFF",
        ] {
            assert!(audit_provably_disabled(Some(rules)), "{rules:?}");
        }
        for rules in [
            "SecAuditEngine RelevantOnly",
            "SecAuditEngine On",
            "SecRuleEngine On\nSecRule X @rx y id:1",
            "Include rules.conf",
            "SecAuditEngine Off # trailing",
            "SecAuditEngine\tOff\n\0",
            "# harmless\rambiguous",
            "# continued \\\nSecAuditEngine Off",
        ] {
            assert!(!audit_provably_disabled(Some(rules)), "{rules:?}");
        }
        assert!(!audit_provably_disabled(None));
    }

    #[test]
    fn diagnostic_dump_is_not_erased_and_disabled_candidate_is_explicit() {
        let record = r#"{"transaction":{"request":{"method":"GET","uri":"/"},"response":{}}}"#;
        let reference =
            json!({"accepted":true,"transactions":[{"audit_raw":record,"audit_logs":[]}]});
        let candidate = json!({"accepted":true,"transactions":[{"audit_error":"audit unavailable","audit_logs":[]}]});
        let normalized_reference = normalize_for(&reference, true, true);
        let normalized_candidate = normalize_for(&candidate, false, true);
        assert_eq!(reference["transactions"][0]["audit_raw"], record);
        assert_eq!(
            normalized_reference["transactions"][0]["audit_observation"],
            json!({"status":"disabled"})
        );
        assert_eq!(
            normalized_candidate["transactions"][0]["audit_observation"]["status"],
            "disabled"
        );
        assert_eq!(
            category(&normalized_reference, &normalized_candidate),
            Vec::<String>::new()
        );
        assert_eq!(
            candidate["transactions"][0]["audit_error"],
            "audit unavailable"
        );
    }

    #[test]
    fn diagnostic_disabled_string_and_hex_transports_match_candidate_marker() {
        let bytes = br#"{"transaction":{"request":{},"response":{}}}"#;
        let record = String::from_utf8(bytes.to_vec()).unwrap();
        let hex = bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let candidate = json!({"accepted":true,"transactions":[{"audit_error":"audit unavailable","audit_logs":[]}]});
        for transport in [json!(record), json!({"byte_hex":hex})] {
            let reference =
                json!({"accepted":true,"transactions":[{"audit_raw":transport,"audit_logs":[]}]});
            let nr = normalize_for(&reference, true, true);
            let nc = normalize_for(&candidate, false, true);
            assert_eq!(
                nr["transactions"][0]["audit_observation"],
                json!({"status":"disabled"})
            );
            assert_eq!(category(&nr, &nc), Vec::<String>::new());
            assert_eq!(reference["transactions"][0]["audit_raw"], transport);
        }
    }

    #[test]
    fn diagnostic_transport_accepts_strict_byte_hex_and_rejects_bad_shape_or_encoding() {
        let bytes = br#"{"transaction":{"request":{},"response":{}}}"#;
        let encoded = bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert!(is_reference_diagnostic_transport(
            &json!({"byte_hex":encoded})
        ));
        assert!(!is_reference_diagnostic_transport(
            &json!({"byte_hex":"7bff"})
        ));
        assert!(!is_reference_diagnostic_transport(
            &json!({"byte_hex":"7b" , "extra":true})
        ));
        assert!(!is_reference_diagnostic_transport(&json!({"byte_hex":"0"})));
        assert!(!is_reference_diagnostic_transport(&json!(
            "{\"transaction\":{\"request\":{},\"response\":[]}}"
        )));
    }

    #[test]
    fn audit_mismatches_and_candidate_raw_remain_differences_when_disabled() {
        let raw = r#"{"transaction":{"request":{"method":"GET","uri":"/"},"response":{}}}"#;
        let reference = json!({"accepted":true,"transactions":[{"audit_raw":raw,"audit_logs":[]}]});
        let candidate_raw =
            json!({"accepted":true,"transactions":[{"audit_raw":raw,"audit_logs":[]}]});
        let mut mismatched = reference.clone();
        mismatched["transactions"][0]["audit_logs"] = json!([{"rule_id":"77"}]);
        let nr = normalize_for(&reference, true, true);
        let nc_raw = normalize_for(&candidate_raw, false, true);
        let nm = normalize_for(&mismatched, true, true);
        assert_eq!(
            nr["transactions"][0]["audit_observation"]["status"],
            "disabled"
        );
        assert_eq!(
            nc_raw["transactions"][0]["audit_observation"]["status"],
            "valid"
        );
        assert!(!category(&nr, &nc_raw).is_empty());
        assert!(!category(&nr, &nm).is_empty());
    }

    #[test]
    fn rejection_wording_is_not_a_semantic_difference() {
        let a = normalize(
            &json!({"accepted":false,"load_result":-1,"rejection_reason":"line 1: unexpected token"}),
        );
        let b = normalize(
            &json!({"accepted":false,"load_result":-1,"rejection_reason":"syntax error at byte 0"}),
        );
        assert_eq!(a, b);
        assert_ne!(
            json!({"accepted":false,"rejection_reason":"line 1: unexpected token"}),
            json!({"accepted":false,"rejection_reason":"syntax error at byte 0"})
        ); // Raw diagnostic retention is tested independently from semantic normalization.
    }

    #[test]
    fn rejected_cases_without_cause_taxonomy_are_inconclusive_even_if_text_matches() {
        let ambiguous =
            json!({"accepted":false,"rejection_reason":"Invalid input: malformed operator"});
        assert!(rejection_is_inconclusive(
            &json!({"accepted":false,"rejection_reason":"Compile: Directive"}),
            &json!({"accepted":false,"rejection_reason":"unrecognized diagnostic"})
        ));
        assert!(rejection_is_inconclusive(
            &json!({"accepted":false,"rejection_reason":"Compile: Directive"}),
            &json!({"accepted":false,"rejection_reason":"Invalid input: NotADirective"})
        ));
        assert!(rejection_is_inconclusive(&ambiguous, &ambiguous));
        assert_eq!(
            normalize_for(&ambiguous, true, false).get("rejection_cause"),
            None
        );
        assert!(rejection_is_inconclusive(
            &json!({"accepted":false,"rejection_reason":"Compile: Directive"}),
            &json!({"accepted":false,"rejection_reason":"Syntax error near token"})
        ));
        assert_eq!(
            rejection_cause(&json!({"rejection_reason":"unknown"}), true),
            None
        );
    }

    #[test]
    fn known_rejection_categories_compare_semantically() {
        let candidate =
            json!({"accepted":false,"rejection_reason":"Compile: Directive (bytes 1..2)"});
        let reference = json!({"accepted":false,"rejection_reason":"Invalid input: Mystery"});
        let ca = normalize_for(&candidate, false, false);
        let rb = normalize_for(&reference, true, false);
        assert_eq!(ca.get("rejection_cause"), None);
        assert_eq!(rb.get("rejection_cause"), None);
        assert!(rejection_is_inconclusive(&candidate, &reference));

        let syntax = json!({"accepted":false,"rejection_reason":"Syntax error near token"});
        let candidate_syntax =
            json!({"accepted":false,"rejection_reason":"Compile: Syntax (bytes 1..2)"});
        assert_eq!(
            normalize_for(&syntax, true, false)["rejection_cause"],
            "syntax"
        );
        assert_eq!(
            normalize_for(&candidate_syntax, false, false)["rejection_cause"],
            "syntax"
        );
        assert!(
            category(
                &normalize_for(&syntax, true, false),
                &normalize_for(&candidate_syntax, false, false)
            )
            .is_empty()
        );
        assert!(!rejection_is_inconclusive(
            &json!({"accepted":false,"rejection_reason":"Compile: Config invalid"}),
            &json!({"accepted":false,"rejection_reason":"Configuration error: invalid"})
        ));
    }

    #[test]
    fn known_different_rejection_categories_are_different() {
        let directive = json!({"accepted":false,"rejection_reason":"Compile: Directive"});
        let syntax = json!({"accepted":false,"rejection_reason":"Syntax error"});
        assert!(rejection_is_inconclusive(&directive, &syntax));
    }

    #[test]
    fn config_and_compilation_rejections_are_distinct_from_rule_failures() {
        let config = json!({"accepted":false,"rejection_reason":"Compile: Config invalid"});
        let compiled = json!({"accepted":false,"rejection_reason":"Compile: Error backend"});
        assert_eq!(
            normalize_for(&config, false, false)["rejection_cause"],
            "configuration"
        );
        assert_eq!(
            normalize_for(&compiled, false, false)["rejection_cause"],
            "compilation"
        );
        assert_eq!(
            category(
                &normalize_for(&compiled, false, false),
                &normalize_for(&config, false, false)
            ),
            ["/rejection_cause"]
        );
    }

    #[test]
    fn unknown_or_different_failure_taxonomies_never_claim_equality() {
        let unknown_a = json!({"accepted":false,"rejection_reason":"opaque A"});
        let unknown_b = json!({"accepted":false,"rejection_reason":"opaque B"});
        assert!(rejection_is_inconclusive(&unknown_a, &unknown_b));
        assert_ne!(unknown_a["rejection_reason"], unknown_b["rejection_reason"]);
        let cfg_a = json!({"accepted":false,"rejection_reason":"Compile: Config A"});
        let cfg_b = json!({"accepted":false,"rejection_reason":"Configuration error: B"});
        assert!(!rejection_is_inconclusive(&cfg_a, &cfg_b));
        assert!(
            category(
                &normalize_for(&cfg_a, false, false),
                &normalize_for(&cfg_b, true, false)
            )
            .is_empty()
        );
    }

    #[test]
    fn rejection_acceptance_disagreement_remains_semantic() {
        let a = normalize(&json!({"accepted":false,"load_result":-1}));
        let b = normalize(&json!({"accepted":true,"load_result":0}));
        assert_eq!(category(&a, &b), ["/accepted"]);
    }

    #[test]
    fn equivalent_adapter_schemas_compare_equal_with_ordered_observations() {
        // The public reference API reports the number of loaded rules while the
        // candidate API reports zero on success. All behavioral observations,
        // including duplicate/order-sensitive data and phase probes, stay exact.
        let candidate = json!({
            "engine":"candidate","version":"x", "accepted": true, "load_result": 0, "rejection_reason": "",
            "transactions": [{"index":0,"phase_ids":[1,2,3,4,5,6,7],"returns":[1,1,1,1,1,1,1],"intervention":null,"probe_phase_ids":[1,2,3,4,5,6],
                "logs":[],"probes":[{"TX:k":["one","two"]},{"TX:k":["two"]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]}]}]
        });
        let reference = json!({
            "engine":"reference","version":"y", "accepted": true, "load_result": 2, "rejection_reason": "",
            "transactions": [{"index":0,"phase_ids":[1,2,3,4,5,6,7],"returns":[1,1,1,1,1,1,1],"intervention":null,"probe_phase_ids":[1,2,3,4,5,6],
                "logs":[],"probes":[{"TX:k":["one","two"]},{"TX:k":["two"]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]}]}]
        });
        let input = json!({"transactions":[{}],"probes":["TX:k"]});
        assert!(outcome_complete(&candidate, &input).is_ok());
        assert!(outcome_complete(&reference, &input).is_ok());
        assert!(category(&normalize(&candidate), &normalize(&reference)).is_empty());
    }

    #[test]
    fn executed_phase_results_are_compared_by_id_without_erasing_raw_vectors() {
        let ref_out =
            json!({"accepted":true,"transactions":[{"phase_ids":[1,2,3,7],"returns":[1,1,1,1]}]});
        let same = normalize(
            &json!({"accepted":true,"transactions":[{"phase_ids":[1,2,3,7],"returns":[1,1,1,1]}]}),
        );
        assert!(category(&normalize(&ref_out), &same).is_empty());
        let different_host_result = normalize(
            &json!({"accepted":true,"transactions":[{"phase_ids":[1,2,3,7],"returns":[1,1,0,1]}]}),
        );
        assert_eq!(
            category(&normalize(&ref_out), &different_host_result),
            [
                "/transactions/0/phase_results/2/return",
                "/transactions/0/returns/2"
            ]
        );
        let missing_executed_stage = normalize(
            &json!({"accepted":true,"transactions":[{"phase_ids":[1,2,7],"returns":[1,1,1]}]}),
        );
        let missing = category(&normalize(&ref_out), &missing_executed_stage);
        assert!(
            missing
                .iter()
                .any(|p| p == "/transactions/0/phase_results/2/phase_id"),
            "{missing:?}"
        );
        assert!(
            missing.iter().any(|p| p == "/transactions/0/phase_ids/2"),
            "raw phase IDs must remain visible: {missing:?}"
        );
        assert!(
            missing.iter().any(|p| p == "/transactions/0/returns/3"),
            "raw result vector must remain visible: {missing:?}"
        );
        assert_eq!(ref_out["transactions"][0]["returns"], json!([1, 1, 1, 1]));
    }

    #[test]
    fn semantic_log_differences_are_not_normalized_away() {
        let a = normalize(
            &json!({"accepted":true,"load_result":0,"rejection_reason":"",
            "transactions":[{"logs":["matched rule 7"],"returns":[1]}]}),
        );
        let b = normalize(
            &json!({"accepted":true,"load_result":1,"rejection_reason":"",
            "transactions":[{"logs":[],"returns":[1]}]}),
        );
        assert_eq!(category(&a, &b), ["/transactions/0/logs/0"]);
    }

    #[test]
    fn persistent_collection_observations_remain_ordered_per_transaction() {
        let candidate = normalize(&json!({"accepted":true,"transactions":[
            {"index":0,"logs":["RULE: collection created [id \"10\" ]"]},
            {"index":1,"logs":["RULE: collection incremented [id \"11\" ]"]},
            {"index":2,"logs":["RULE: collection absent [id \"12\" ]"]}
        ]}));
        let reference = normalize(&json!({"accepted":true,"transactions":[
            {"index":0,"logs":["ModSecurity: Warning. collection created [id \"10\" ]"]},
            {"index":1,"logs":["ModSecurity: Warning. collection incremented [id \"11\" ]"]},
            {"index":2,"logs":["ModSecurity: Warning. collection absent [id \"12\" ]"]}
        ]}));
        assert!(category(&candidate, &reference).is_empty());
        assert_eq!(
            candidate["transactions"][1]["raw_logs"],
            json!(["RULE: collection incremented [id \"11\" ]"])
        );

        let changed = normalize(&json!({"accepted":true,"transactions":[
            {"index":0,"logs":["RULE: collection created [id \"10\" ]"]},
            {"index":1,"logs":[]},
            {"index":2,"logs":["RULE: collection absent [id \"12\" ]"]}
        ]}));
        assert_eq!(category(&candidate, &changed), ["/transactions/1/logs/0"]);
    }

    #[test]
    fn rule_log_preamble_wording_normalizes_but_fields_order_and_raw_survive() {
        let a = json!({"accepted":true,"transactions":[{"logs":[
            "ModSecurity: Warning. Matched phrase alpha [id \"101\" ] [msg \"blocked\" ] [severity \"2\" ] [data \"ARGS:x\" ]"
        ]}]});
        let b = json!({"accepted":true,"transactions":[{"logs":[
            "RULE: phrase matched [id \"101\" ] [msg \"blocked\" ] [severity \"2\" ] [data \"ARGS:x\" ]"
        ]}]});
        let na = normalize(&a);
        let nb = normalize(&b);
        assert!(category(&na, &nb).is_empty());
        assert_eq!(
            na["transactions"][0]["raw_logs"],
            a["transactions"][0]["logs"]
        );
        let changed = json!({"accepted":true,"transactions":[{"logs":[
            "RULE: phrase matched [id \"101\" ] [msg \"blocked\" ] [severity \"3\" ] [data \"ARGS:x\" ]"
        ]}]});
        assert!(
            category(&na, &normalize(&changed))
                .iter()
                .any(|p| p.contains("severity"))
        );
        let reordered = json!({"accepted":true,"transactions":[{"logs":[
            "RULE: phrase matched [id \"101\" ] [msg \"blocked\" ] [severity \"2\" ] [data \"OTHER\" ]"
        ]}]});
        assert!(
            category(&na, &normalize(&reordered))
                .iter()
                .any(|p| p.contains("data"))
        );
    }

    #[test]
    fn unknown_and_non_rule_logs_are_never_erased() {
        let x = json!({"accepted":true,"transactions":[{"logs":["opaque wording A"]}]});
        let y = json!({"accepted":true,"transactions":[{"logs":["opaque wording B"]}]});
        assert!(!category(&normalize(&x), &normalize(&y)).is_empty());
    }

    #[test]
    fn reducer_identity_distinguishes_same_path_for_different_transactions_and_values() {
        let paths = vec!["/transactions/0/logs/0".to_owned()];
        let original = json!({"transactions":[{"uri":"/one"}]});
        let unrelated = json!({"transactions":[{"uri":"/two"}]});
        let a = json!({"transactions":[{"logs":["blocked"]}]});
        let r = json!({"transactions":[{"logs":["allowed"]}]});
        let changed_r = json!({"transactions":[{"logs":["different value"]}]});
        assert_ne!(
            discrepancy_fingerprint(&original, &paths, &a, &r),
            discrepancy_fingerprint(&unrelated, &paths, &a, &r)
        );
        assert_ne!(
            discrepancy_fingerprint(&original, &paths, &a, &r),
            discrepancy_fingerprint(&original, &paths, &a, &changed_r)
        );
    }

    #[test]
    fn adapter_error_objects_cannot_be_equal() {
        assert!(
            outcome_complete(
                &json!({"error":"reference failed"}),
                &json!({"transactions":[]})
            )
            .is_err()
        );
    }
    #[test]
    fn timeout_error_keeps_peer_raw_observation() {
        let input = json!({"id":"case-1"});
        let good = json!({"accepted":true,"transactions":[]});
        let result = execution_error(
            &input,
            Ok(good.clone()),
            Err("response deadline exceeded".into()),
        );
        assert_eq!(result["actual_raw"], good);
        assert_eq!(result["reference_error"], "response deadline exceeded");
        assert_eq!(result["input"], input);
    }

    #[test]
    fn sparse_and_unmatched_transaction_claims_fail_closed() {
        let requested = json!({"transactions":[{},{}],"probes":["TX:flag"]});
        let sparse = json!({"engine":"x","version":"x","accepted":true,"load_result":0,"rejection_reason":"","transactions":[]});
        assert!(outcome_complete(&sparse, &requested).is_err());
        let missing_probe = json!({"engine":"x","version":"x","accepted":true,"load_result":0,"rejection_reason":"","transactions":[
            {"index":0,"returns":[1,1,1,1,1,1,1],"intervention":null,"logs":[],"probes":[{},{},{},{},{},{}]},
            {"index":1,"returns":[1,1,1,1,1,1,1],"intervention":null,"logs":[],"probes":[{},{},{},{},{},{}]}
        ]});
        assert!(outcome_complete(&missing_probe, &requested).is_err());
    }

    #[test]
    fn validates_full_and_intervention_shortened_probe_lifecycle() {
        let input = json!({"transactions":[{}],"probes":["TX:k"]});
        let mut tx = json!({"index":0,"phase_ids":[1,2,3,4,5,6,7],"returns":[1,1,1,1,1,1,1],"intervention":null,"probe_phase_ids":[1,2,3,4,5,6],"logs":[],"probes":[{"TX:k":[]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]},{"TX:k":[]}]});
        let outcome = |tx: Value| json!({"engine":"x","version":"x","accepted":true,"load_result":0,"rejection_reason":"","transactions":[tx]});
        assert!(outcome_complete(&outcome(tx.clone()), &input).is_ok());
        tx["phase_ids"] = json!([1, 2, 3, 7]);
        tx["returns"] = json!([1, 1, 1, 1]);
        tx["intervention"] = json!({"status":403});
        tx["probe_phase_ids"] = json!([1, 2, 3]);
        tx["probes"] = json!([{"TX:k":[]},{"TX:k":[]},{"TX:k":[]}]);
        assert!(outcome_complete(&outcome(tx.clone()), &input).is_ok());
        for (field, value) in [
            ("phase_ids", json!([1, 3, 7])),
            ("phase_ids", json!([1, 2, 3, 4, 5, 6, 7])),
            ("probe_phase_ids", json!([1, 2])),
            ("probe_phase_ids", Value::Null),
            ("probes", json!([{}, {}])),
        ] {
            let mut bad = tx.clone();
            bad[field] = value;
            assert!(
                outcome_complete(&outcome(bad), &input).is_err(),
                "malformed {field}"
            );
        }
        let mut no_intervention = tx;
        no_intervention["intervention"] = Value::Null;
        assert!(outcome_complete(&outcome(no_intervention), &input).is_err());
    }

    #[test]
    fn rejects_unsupported_version() {
        let out = process(
            r#"{"v":2,"rules":"","transactions":[]}"#,
            &mut Worker::start("/bin/cat").unwrap(),
            &mut Worker::start("/bin/cat").unwrap(),
        );
        assert_eq!(out["status"], "unsupported");
    }

    #[test]
    fn validates_byte_transport_and_preserves_duplicate_headers() {
        let good = json!({"v":1,"id":"opaque","rules":[255,0],"transactions":[{"request_headers":[["X","1"],["X","2"]],"request_body":[[0,255]]}]});
        assert!(valid_case(&good).is_ok());
        let bad = json!({"v":1,"rules":[256],"transactions":[]});
        assert!(valid_case(&bad).is_err());
        let bad_wait = json!({"v":1,"rules":"","transactions":[{"wait_ms":-1}]});
        assert!(valid_case(&bad_wait).is_err());
        let excessive_wait = json!({"v":1,"rules":"","transactions":[{"wait_ms":60001}]});
        assert!(valid_case(&excessive_wait).is_err());
        let bounded_wait = json!({"v":1,"rules":"","transactions":[{"wait_ms":60000}]});
        assert!(valid_case(&bounded_wait).is_ok());
    }

    #[test]
    fn tx_collection_probes_are_validated() {
        let case = json!({"v":1,"rules":"","transactions":[],"probes":["TX:opaque_key"]});
        assert!(valid_case(&case).is_ok());
        let unknown = json!({"v":1,"rules":"","transactions":[],"probes":["TX:"]});
        assert!(valid_case(&unknown).is_err());
        let empty = json!({"v":1,"rules":"","transactions":[],"probes":[]});
        assert!(valid_case(&empty).is_ok());
    }

    #[test]
    fn unsupported_byte_hex_never_compares_equal() {
        let tagged = json!({"accepted":true,"value":{"byte_hex":"ff"}});
        assert_eq!(category(&tagged, &tagged), vec!["/value"]);
        assert_eq!(
            category(&tagged, &json!({"accepted":true,"value":"ÿ"})),
            vec!["/value"]
        );
    }

    #[test]
    fn audit_json_requires_object_sections_and_flat_identity() {
        assert!(parse_audit_json(r#"{"transaction":{"request":null,"response":null}}"#).is_err());
        assert!(parse_audit_json(r#"{"transaction":null}"#).is_err());
        assert!(parse_audit_json(r#"{"messages":[]}"#).is_err());
        assert!(parse_audit_json(r#"{"transaction_id":"tx-1","messages":[]}"#).is_ok());
    }

    #[test]
    fn tagged_category_retains_other_independent_differences() {
        let a = json!({"audit_observation":{"status":"invalid","raw":{"byte_hex":"00"}},"returns":[1,1,0]});
        let b = json!({"audit_observation":{"status":"invalid","raw":{"byte_hex":"00"}},"returns":[1,1,1]});
        let paths = category(&a, &b);
        assert!(
            paths
                .iter()
                .any(|path| path.contains("audit_observation/raw"))
        );
        assert!(paths.iter().any(|path| path == "/returns/2"));
    }
}
