use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::Duration;
use std::time::Instant;

const ADAPTER_TIMEOUT: Duration = Duration::from_secs(5);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_ADAPTER_LINE: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Case {
    v: u8,
    id: String,
    rules: Value,
    transactions: Vec<Value>,
    #[serde(default)]
    probes: Vec<String>,
}

struct Adapter {
    child: Child,
    requests: Option<SyncSender<Vec<u8>>>,
    responses: Receiver<io::Result<Vec<u8>>>,
}

impl Adapter {
    fn start(command: &[String]) -> io::Result<Self> {
        // argv is supplied as a JSON array by the CLI; never tokenize or shell-evaluate it.
        let (executable, args) = command
            .split_first()
            .ok_or_else(|| io::Error::other("empty adapter argv"))?;
        let mut child = Command::new(executable)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let input = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("adapter stdin unavailable"))?;
        let output = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("adapter stdout unavailable"))?;
        let (requests, request_rx) = mpsc::sync_channel::<Vec<u8>>(1);
        let (response_tx, responses) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("slate-adapter-io".into())
            .spawn(move || {
                io_worker(input, output, request_rx, response_tx);
            })?;
        Ok(Self {
            child,
            requests: Some(requests),
            responses,
        })
    }
    fn run(&mut self, case: &Case) -> io::Result<Value> {
        // Dispatch identity is transport metadata, separate from the immutable case.
        let dispatch_id = format!("slate-dispatch-{}", case.id);
        let mut request = serde_json::to_vec(&json!({"dispatch_id":dispatch_id,"case":case}))?;
        request.push(b'\n');
        self.requests
            .as_ref()
            .ok_or_else(|| io::Error::other("adapter is closed"))?
            .send(request)
            .map_err(|_| io::Error::other("adapter I/O worker stopped"))?;
        let result = self.responses.recv_timeout(ADAPTER_TIMEOUT);
        let bytes = match result {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(error)) => return self.fail(error),
            Err(error) => {
                return self.fail(io::Error::other(format!(
                    "adapter command timed out or I/O worker stopped: {error}"
                )));
            }
        };
        let line = std::str::from_utf8(&bytes).map_err(|e| {
            io::Error::other(format!(
                "invalid adapter stdout UTF-8: {e}; len={}; hex_prefix={}",
                bytes.len(),
                hex_prefix(&bytes)
            ))
        })?;
        let value: Value = serde_json::from_str(line).map_err(|e| {
            io::Error::other(format!(
                "invalid adapter JSON: {e}; len={}; hex_prefix={}; escaped={}",
                bytes.len(),
                hex_prefix(&bytes),
                line.escape_debug()
            ))
        })?;
        if value.get("dispatch_id").and_then(Value::as_str) != Some(dispatch_id.as_str()) {
            return self.fail(io::Error::other(format!(
                "stale or mismatched dispatch response: expected {dispatch_id:?}"
            )));
        }
        let mut value = value;
        value
            .as_object_mut()
            .ok_or_else(|| io::Error::other("adapter response must be object"))?
            .remove("dispatch_id");
        validate_observation(&value, case).map_err(io::Error::other)?;
        Ok(value)
    }
    fn fail<T>(&mut self, error: io::Error) -> io::Result<T> {
        self.requests.take();
        terminate_and_reap(&mut self.child);
        Err(io::Error::other(format!("adapter failure: {error}")))
    }
}

impl Drop for Adapter {
    fn drop(&mut self) {
        self.requests.take();
        terminate_and_reap(&mut self.child);
    }
}

impl Adapter {
    fn close(&mut self) -> io::Result<std::process::ExitStatus> {
        self.requests.take();
        let deadline = Instant::now() + SHUTDOWN_TIMEOUT;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                self.child.kill()?;
                let status = self.child.wait()?;
                return Err(io::Error::other(format!(
                    "adapter shutdown timed out; killed child (exit {status})"
                )));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn terminate_and_reap(child: &mut Child) {
    let deadline = Instant::now() + SHUTDOWN_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
        }
    }
}

fn io_worker(
    mut input: impl Write,
    output: impl Read,
    requests: Receiver<Vec<u8>>,
    responses: SyncSender<io::Result<Vec<u8>>>,
) {
    let mut output = io::BufReader::new(output);
    while let Ok(request) = requests.recv() {
        let result = (|| {
            input.write_all(&request)?;
            input.flush()?;
            let mut bytes = Vec::new();
            loop {
                let mut byte = [0];
                if output.read_exact(&mut byte).is_err() {
                    return Err(io::Error::other(
                        "adapter exited without complete response line",
                    ));
                }
                bytes.push(byte[0]);
                if byte[0] == b'\n' {
                    return Ok(bytes);
                }
                if bytes.len() > MAX_ADAPTER_LINE {
                    return Err(io::Error::other(
                        "adapter response exceeds maximum line length",
                    ));
                }
            }
        })();
        if responses.send(result).is_err() {
            break;
        }
    }
}

fn hex_prefix(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take(48)
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

const UNEXECUTED_AFTER_REJECTION: &str = "SLATE_UNEXECUTED_AFTER_REJECTION";

fn normalize(value: &Value) -> Value {
    let mut timestamp_baseline = None;
    fn audit_value(
        value: &Value,
        ids: &mut std::collections::BTreeMap<String, String>,
        transaction: bool,
        baseline: &mut Option<i64>,
    ) -> Value {
        match value {
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, child)| {
                        let child =
                            if transaction && matches!(key.as_str(), "timestamp" | "time_stamp") {
                                if let Some(n) = child.as_i64() {
                                    let first = *baseline.get_or_insert(n);
                                    json!(n.saturating_sub(first))
                                } else {
                                    child.clone()
                                }
                            } else {
                                if transaction && key == "unique_id" {
                                    if let Some(id) = child.as_str() {
                                        let next = ids.len();
                                        json!(
                                            ids.entry(id.to_owned())
                                                .or_insert_with(|| format!("<transaction-{next}>"))
                                        )
                                    } else {
                                        child.clone()
                                    }
                                } else {
                                    audit_value(child, ids, key == "transaction", baseline)
                                }
                            };
                        (key.clone(), child)
                    })
                    .collect(),
            ),
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|v| audit_value(v, ids, false, baseline))
                    .collect(),
            ),
            _ => value.clone(),
        }
    }
    fn visit(
        value: &Value,
        ids: &mut std::collections::BTreeMap<String, String>,
        baseline: &mut Option<i64>,
    ) -> Value {
        match value {
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, child)| {
                        let child = if key == "audit" {
                            if let Some(text) = child.as_str() {
                                serde_json::from_str::<Value>(text)
                                    .map(|parsed| {
                                        Value::String(
                                            audit_value(&parsed, ids, false, baseline).to_string(),
                                        )
                                    })
                                    .unwrap_or_else(|_| child.clone())
                            } else {
                                audit_value(child, ids, false, baseline)
                            }
                        } else {
                            visit(child, ids, baseline)
                        };
                        (key.clone(), child)
                    })
                    .collect(),
            ),
            Value::Array(items) => {
                Value::Array(items.iter().map(|v| visit(v, ids, baseline)).collect())
            }
            _ => value.clone(),
        }
    }
    visit(
        value,
        &mut std::collections::BTreeMap::new(),
        &mut timestamp_baseline,
    )
}

fn differs(actual: &Value, reference: &Value) -> bool {
    let (actual, reference) = comparable_pair(actual, reference);
    actual != reference
}

fn comparable_pair(actual: &Value, reference: &Value) -> (Value, Value) {
    // Distinguish failed projections on each side: malformed transport data
    // must never become a false equality merely because both errors match.
    let actual = comparable_view(actual).unwrap_or_else(|e| json!({"actual_transport_error":e}));
    let reference =
        comparable_view(reference).unwrap_or_else(|e| json!({"reference_transport_error":e}));
    (actual, reference)
}

// Equality is deliberately scoped: the current candidate bridge cannot expose
// every host-visible effect available through the reference API. Keep these
// omissions beside the verdict rather than letting an `equal` label imply
// full behavioral agreement.
const OBSERVATION_GAPS: &[&str] = &[
    "candidate bridge has no direct persistent-store snapshot; cross-transaction rule effects are observable only through subsequent transaction behavior",
    "only common audit transaction metadata is projected; full headers, bodies, and all host-visible effects remain incomplete",
    "candidate bridge cannot faithfully report every rule-loading rejection detail",
    "candidate bridge maps the supported response protocol input only to its current status fields; other response protocol semantics remain unverified",
    "candidate bridge uses a fixed synthetic timestamp while the native reference uses the wall clock; temporal equivalence is unverified",
    "unsupported string timestamp formats are retained as raw evidence and are not temporally normalized",
];

// The public ModSecurity collection returns byte strings while the Rust
// candidate exposes TX values as byte arrays. Compare their exact bytes,
// without UTF-8 decoding or lossily normalizing arbitrary values.
fn canonical_probe_value(value: Option<&Value>) -> Value {
    match value {
        Some(Value::String(text)) => json!(text.as_bytes()),
        Some(Value::Array(bytes)) => Value::Array(bytes.clone()),
        Some(other) => other.clone(),
        None => Value::Null,
    }
}

fn canonical_redirect_url(value: &Value, path: &str) -> Result<Value, String> {
    let bytes = match value {
        Value::String(text) => text.as_bytes().to_vec(),
        Value::Array(bytes) => bytes
            .iter()
            .enumerate()
            .map(|(index, byte)| {
                byte.as_u64()
                    .filter(|value| *value <= u8::MAX as u64)
                    .map(|value| value as u8)
                    .ok_or_else(|| format!("{path}[{index}] must be an integer byte in 0..=255"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err(format!("{path} must be a UTF-8 string or byte array")),
    };
    Ok(Value::Array(bytes.into_iter().map(|byte| json!(byte)).collect()))
}

/// ModSecurity's public log callback embeds its unique transaction ID in a
/// prose message, while the candidate exposes the rule message itself. Keep
/// the semantic rule message when the public callback supplies `[msg "…"]`;
/// retain the full raw callback separately in evidence.
fn semantic_log_message(value: Option<&Value>) -> Value {
    let Some(Value::String(message)) = value else {
        return value.cloned().unwrap_or(Value::Null);
    };
    let marker = "[msg \"";
    let Some(start) = message.rfind(marker).map(|i| i + marker.len()) else {
        return Value::String(message.clone());
    };
    let tail = &message[start..];
    let Some(end) = tail.find("\"]") else {
        return Value::String(message.clone());
    };
    Value::String(tail[..end].to_owned())
}

// Audit renderers have different wire formats and host metadata. Compare
// common transaction/request/response semantics, retaining all other data in
// raw evidence rather than equating opaque serialized strings.
fn semantic_audit(tx: &Value) -> Result<Value, String> {
    let raw = tx.get("audit").ok_or("missing audit field")?;
    let value = if let Some(bytes) = raw.get("raw_bytes").and_then(Value::as_array) {
        // The candidate API currently renders the native multipart audit
        // format as bytes, while ModSecurity's public adapter returns JSON.
        // Parse only unambiguous common fields; all original bytes remain in
        // the raw observation for later, richer projections.
        let bytes = bytes
            .iter()
            .map(|value| {
                let n = value
                    .as_u64()
                    .ok_or_else(|| "audit byte is not an unsigned integer".to_owned())?;
                u8::try_from(n).map_err(|_| "audit byte is outside u8 range".to_owned())
            })
            .collect::<Result<Vec<_>, String>>()?;
        let text = String::from_utf8(bytes).map_err(|e| format!("audit is not UTF-8: {e}"))?;
        let sections = native_audit_sections(&text);
        let mut transaction = serde_json::Map::new();
        if let Some(metadata) = sections.get(&'A')
            && let Some((_, fields)) = metadata.split_once("] ")
        {
            let fields: Vec<_> = fields.split_whitespace().collect();
            if fields.len() >= 5 {
                transaction.insert("client_ip".into(), json!(fields[1]));
                transaction.insert("client_port".into(), json!(fields[2].parse::<u64>().ok()));
                transaction.insert("host_ip".into(), json!(fields[3]));
                transaction.insert("host_port".into(), json!(fields[4].parse::<u64>().ok()));
            }
        }
        if let Some(request) = sections.get(&'B').and_then(|s| s.lines().next()) {
            let fields: Vec<_> = request.split_whitespace().collect();
            if fields.len() >= 3 {
                transaction.insert("request".into(), json!({
                    "method":fields[0], "uri":fields[1], "http_version":fields[2].strip_prefix("HTTP/").unwrap_or(fields[2])
                }));
            }
        }
        if let Some(response) = sections.get(&'F').and_then(|s| s.lines().next()) {
            let fields: Vec<_> = response.split_whitespace().collect();
            if fields.len() >= 2 {
                transaction.insert(
                    "response".into(),
                    json!({"http_code":fields[1].parse::<u64>().ok()}),
                );
            }
        }
        Value::Object(serde_json::Map::from_iter([(
            "transaction".into(),
            Value::Object(transaction),
        )]))
    } else if raw.is_object() {
        raw.clone()
    } else if let Some(text) = raw.as_str() {
        serde_json::from_str::<Value>(text).map_err(|e| format!("invalid audit JSON: {e}"))?
    } else {
        return Err("audit must be a JSON string or raw_bytes array".into());
    };
    let transaction = value
        .get("transaction")
        .ok_or("audit JSON missing transaction object")?;
    if !transaction.is_object() {
        return Err("audit transaction must be an object".into());
    }
    let request = transaction.get("request").unwrap_or(&Value::Null);
    let response = transaction.get("response").unwrap_or(&Value::Null);
    let mut fields = serde_json::Map::new();
    for (name, value) in [
        ("client_ip", transaction.get("client_ip")),
        ("client_port", transaction.get("client_port")),
        ("server_ip", transaction.get("host_ip")),
        ("server_port", transaction.get("host_port")),
        ("interrupted", transaction.get("is_interrupted")),
        ("method", request.get("method")),
        ("version", request.get("http_version")),
        ("uri", request.get("uri")),
        ("status", response.get("http_code")),
        ("timestamp", transaction.get("timestamp")),
        ("time_stamp", transaction.get("time_stamp")),
    ] {
        if let Some(value) = value {
            fields.insert(name.to_owned(), value.clone());
        }
    }
    // Preserve every observed non-volatile field (including one-sided fields)
    // instead of silently dropping data outside the common projection.
    for (name, value) in transaction.as_object().into_iter().flatten() {
        if !matches!(name.as_str(), "unique_id")
            && !fields.contains_key(name)
            && !matches!(name.as_str(), "request" | "response")
        {
            fields.insert(name.clone(), value.clone());
        }
    }
    for (section_name, section) in [("request", request), ("response", response)] {
        if let Some(values) = section.as_object() {
            for (name, value) in values {
                if !matches!(
                    (section_name, name.as_str()),
                    ("request", "method" | "http_version" | "uri") | ("response", "http_code")
                ) {
                    fields.insert(format!("{section_name}.{name}"), value.clone());
                }
            }
        }
    }
    Ok(Value::Object(fields))
}

fn native_audit_sections(text: &str) -> std::collections::BTreeMap<char, String> {
    let mut sections = std::collections::BTreeMap::new();
    let mut active = None;
    for line in text.lines() {
        if line.starts_with("-----") {
            let marker = line.as_bytes().get(5).copied().map(char::from);
            active = marker.filter(|_| line.as_bytes().get(6) == Some(&b'-'));
            if let Some(section) = active {
                sections.entry(section).or_insert_with(String::new);
            }
        } else if let Some(section) = active {
            sections
                .entry(section)
                .or_insert_with(String::new)
                .push_str(line);
            sections
                .entry(section)
                .or_insert_with(String::new)
                .push('\n');
        }
    }
    sections
}

/// Project the two adapter wire schemas onto their currently shared semantic
/// observations. Phase return codes are retained on the reference side only in
/// raw evidence; the candidate API exposes success/error rather than integers.
/// Logs and interventions are compared when present on both sides.
fn comparable_view(value: &Value) -> Result<Value, String> {
    // Preserve protocol identity in the semantic view as well as validating it
    // at ingress. Never let an unknown schema silently take the legacy path.
    let phase_schema = value.get("phase_schema");
    let explicit_phase_schema = phase_schema.and_then(Value::as_u64) == Some(2);
    // Neither adapter executes transactions after rule rejection: the C++
    // adapter reports an error placeholder for every supplied transaction,
    // whereas the Rust adapter returns an empty list. Those placeholders are
    // transport bookkeeping, not transaction observations. Keep the rejection
    // reason above as the observable load result and omit both representations.
    let rejected = value.get("load").and_then(Value::as_str) == Some("reject");
    let transactions: Vec<Value> = value
        .get("transactions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|tx| -> Result<Value, String> {
            if rejected {
                return Ok(json!({"transaction_id":tx.get("transaction_id"),"rejected":true,
                    // Strict ingress validation requires a non-empty string error. Since
                    // rejection placeholders are transport bookkeeping only, compare an
                    // explicit canonical marker; the load reason remains semantic/raw.
                    "rejection_placeholder":UNEXECUTED_AFTER_REJECTION}));
            }
            // Project phase outcomes rather than just their count. The candidate
            // API returns Result while ModSecurity returns an integer; zero is
            // the reference adapter's ordinary success value. Preserve nonzero
            // codes instead of erasing potentially meaningful host outcomes.
            let phases = if let Some(items) = tx.get("phases").and_then(Value::as_array) {
                items
                    .iter()
                    .map(|phase| {
                        let phase_id = explicit_phase_schema.then(|| phase.get("phase")).flatten();
                        if phase.get("error").is_some() {
                            json!({"phase":phase_id,"result":"error","error":phase.get("error")})
                        } else {
                            json!({"phase":phase_id,"result":phase.get("result")})
                        }
                    })
                    .collect::<Vec<_>>()
            } else {
                let phase_ids = tx.get("phase_ids").and_then(Value::as_array);
                tx.get("returns")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(|(index, code)| {
                        let phase_id = explicit_phase_schema
                            .then(|| phase_ids.and_then(|ids| ids.get(index)))
                            .flatten();
                        // Public libmodsecurity returns 1 for a completed phase.
                        if code.as_i64() == Some(1) {
                            json!({"phase":phase_id,"result":"ok"})
                        } else {
                            json!({"phase":phase_id,"result":"return","code":code})
                        }
                    })
                    .collect()
            };
            let logs: Vec<Value> = tx
                .get("logs")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|log| {
                    // `TransactionState::logs` exposes only rule/message in
                    // the candidate API; ModSecurity's callback adds phase
                    // and disruptive metadata. Compare the actual shared
                    // fields rather than treating adapter-schema enrichment
                    // as a behavioral difference. Keep richer fields in raw
                    // evidence; this projection is intentionally incomplete.
                    let rule = log.get("rule_id").or_else(|| log.get("rule"));
                    let rule = match rule {
                        Some(Value::Number(n)) => Value::String(n.to_string()),
                        Some(value) => value.clone(),
                        None => Value::Null,
                    };
                    let mut projected = json!({
                        "rule": rule,
                        "message": semantic_log_message(log.get("message"))
                    });
                    // Preserve callback metadata when observed, associated with
                    // its rule/message rather than free-standing text.
                    for key in ["phase", "disruptive"] {
                        if let Some(value) = log.get(key) {
                            projected[key] = value.clone();
                        }
                    }
                    projected
                })
                .collect();
            let raw_intervention = tx.get("intervention").cloned().unwrap_or(Value::Null);
            let intervention = if raw_intervention == json!("None") || raw_intervention.is_null() {
                Value::Null
            } else if raw_intervention.get("type").and_then(Value::as_str) == Some("redirect")
                || raw_intervention.get("url").is_some()
            {
                // The C API reports redirects as a disruptive intervention
                // with a URL; the candidate uses a typed `redirect` variant.
                // Do not collapse this host-visible effect into a deny.
                // Only the status carried by the actual Rust intervention
                // state is evidence of redirect status. The response status
                // (`tx.status`) is independent and must never be substituted.
                let url = raw_intervention.get("url")
                    .ok_or_else(|| "redirect intervention is missing url".to_string())?;
                let url = canonical_redirect_url(url, "intervention.url")?;
                let mut projected = json!({"kind":"redirect","url":url,
                    "status":raw_intervention.get("status")});
                // A typed candidate intervention is inherently disruptive;
                // the reference host schema spells that fact explicitly.
                if raw_intervention.get("type").and_then(Value::as_str) == Some("redirect") {
                    projected["disruptive"] = json!(true);
                }
                for key in ["disruptive", "pause"] {
                    if let Some(value) = raw_intervention.get(key) {
                        projected[key] = value.clone();
                    }
                }
                projected
            } else if raw_intervention.get("type").and_then(Value::as_str) == Some("deny")
                || raw_intervention.get("disruptive").and_then(Value::as_bool) == Some(true)
            {
                let mut projected = json!({"kind":"deny", "status":raw_intervention.get("status")});
                if raw_intervention.get("type").and_then(Value::as_str) == Some("deny") {
                    projected["disruptive"] = json!(true);
                }
                for key in ["disruptive", "pause", "url"] {
                    if let Some(value) = raw_intervention.get(key) {
                        projected[key] = value.clone();
                    }
                }
                projected
            } else {
                raw_intervention
            };
            // Probe samples are a first-class observation. Preserve phase,
            // requested variable name, availability and bytes on both sides.
            // The reference executor currently samples the public TX
            // collection after completion; this must not be mistaken for a
            // per-phase history (see the explicit incomplete limitation).
            let probes: Vec<Value> =
                if let Some(samples) = tx.get("probes").and_then(Value::as_array) {
                    samples
                        .iter()
                        .flat_map(|sample| {
                            let phase = sample.get("phase").cloned().unwrap_or(Value::Null);
                            sample
                            .get("values")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .map(move |probe| {
                                json!({
                                    "phase":phase,
                                    "name":probe.get("name"), "available":probe.get("available"),
                                    "value":canonical_probe_value(probe.get("value"))
                                })
                            })
                        })
                        .collect()
                } else {
                    tx.get("phases")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .flat_map(|phase| {
                            phase
                                .get("probes")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .map(move |probe| (phase, probe))
                        })
                        .map(|(phase, probe)| {
                            json!({
                                "phase":phase.get("phase"),
                                "name":probe.get("name"), "available":probe.get("available"),
                                "value":canonical_probe_value(probe.get("value"))
                            })
                        })
                        .collect()
                };
            let audit_enabled = value
                .get("audit_enabled")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            // Host response status is distinct from the engine's pending
            // intervention (and from candidate STATE.STATUS). Preserve both
            // availability and numeric value; never infer one from another.
            let http_response = tx.get("http_response").cloned().unwrap_or(Value::Null);
            Ok(json!({"phases":phases,"logs":logs,"intervention":intervention,"probes":probes,
                "http_response":http_response,
                "audit":if audit_enabled && tx.get("audit").is_some_and(|audit| !audit.is_null()) { semantic_audit(tx).map_err(|e| format!("audit transport error: {e}"))? } else { Value::Null },
                "audit_error":if audit_enabled {tx.get("audit_error").cloned().unwrap_or(Value::Null)} else {Value::Null}}))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut projected = json!({
        "load": value.get("load"),
        "reason": value.get("reason"),
        "audit_enabled": value.get("audit_enabled"),
        "transactions": transactions,
    });
    if let Some(schema) = phase_schema {
        projected["phase_schema"] = schema.clone();
    }
    Ok(projected)
}

fn validate_probe_values(values: &[Value], expected: &[&str], path: &str) -> Result<(), String> {
    if values.len() != expected.len() {
        return Err(format!(
            "{path} has {} samples; expected {}",
            values.len(),
            expected.len()
        ));
    }
    for (index, (value, name)) in values.iter().zip(expected).enumerate() {
        if value.get("name").and_then(Value::as_str) != Some(*name)
            || !value.get("available").is_some_and(Value::is_boolean)
        {
            return Err(format!("{path}[{index}] has invalid name/availability"));
        }
        let available = value["available"].as_bool().unwrap_or(false);
        match value.get("value") {
            Some(v) if v.is_string() || v.is_array() || v.is_null() => {
                if v.is_array()
                    && !v
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|b| b.as_u64().is_some_and(|n| n <= 255))
                {
                    return Err(format!("{path}[{index}].value is not a byte array"));
                }
                if available == v.is_null() {
                    return Err(format!("{path}[{index}] value contradicts availability"));
                }
            }
            None if !available => (),
            _ => return Err(format!("{path}[{index}] has missing or malformed value")),
        }
    }
    Ok(())
}

fn validate_observation(value: &Value, case: &Case) -> Result<(), String> {
    if value.get("error").is_some() {
        return Err(format!(
            "adapter reported unsupported/error result: {}",
            value["error"]
        ));
    }
    if !matches!(
        value.get("load").and_then(Value::as_str),
        Some("accept" | "reject")
    ) {
        return Err("observation has no valid load outcome".into());
    }
    if !value.get("reason").is_some_and(Value::is_string) {
        return Err("observation has no string load reason".into());
    }
    if value.get("phase_schema").and_then(Value::as_u64) != Some(2) {
        return Err("observation has unsupported or missing phase_schema (expected 2)".into());
    }
    if !value.get("transactions").is_some_and(Value::is_array) {
        return Err("observation has no transaction outcomes array".into());
    }
    let transactions = value["transactions"]
        .as_array()
        .ok_or("transactions must be an array")?;
    if transactions.len() != case.transactions.len() {
        return Err(format!(
            "observation transaction count {} does not match input count {}",
            transactions.len(),
            case.transactions.len()
        ));
    }
    if !value.get("audit_enabled").is_some_and(Value::is_boolean) {
        return Err("audit_enabled must be a boolean".into());
    }
    if value["load"] == "reject" {
        for (i, tx) in transactions.iter().enumerate() {
            let expected_id = format!("slate-tx-{i}");
            if tx.get("transaction_id").and_then(Value::as_str) != Some(expected_id.as_str()) {
                return Err(format!(
                    "rejected transaction {i} has missing or incorrect transaction_id"
                ));
            }
            if tx.get("error").and_then(Value::as_str) != Some(UNEXECUTED_AFTER_REJECTION) {
                return Err(format!(
                    "rejected transaction {i} must carry an adapter transaction error placeholder"
                ));
            }
        }
        return Ok(());
    }
    let phase_names = [
        "Connection",
        "Uri",
        "RequestHeaders",
        "RequestBody",
        "ResponseHeaders",
        "ResponseBody",
        "Logging",
    ];
    let expected_probes: Vec<&str> = case.probes.iter().map(String::as_str).collect();
    for (i, tx) in transactions.iter().enumerate() {
        if !tx.is_object() {
            return Err(format!("transactions[{i}] must be an object"));
        }
        let expected_id = format!("slate-tx-{i}");
        if tx.get("transaction_id").and_then(Value::as_str) != Some(expected_id.as_str()) {
            return Err(format!(
                "transactions[{i}].transaction_id must be {expected_id:?} in input order"
            ));
        }
        let candidate_schema = tx.get("phases").is_some();
        let phase_ids = if candidate_schema {
            let phases = tx
                .get("phases")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("transactions[{i}].phases must be an array"))?;
            if phases.is_empty() || phases.len() > phase_names.len() {
                return Err(format!("transactions[{i}].phases has invalid length"));
            }
            for (j, phase) in phases.iter().enumerate() {
                if phase.get("phase").and_then(Value::as_str) != Some(phase_names[j]) {
                    return Err(format!(
                        "transactions[{i}].phases[{j}] has invalid phase identity/order"
                    ));
                }
                let ok = phase.get("result").and_then(Value::as_str) == Some("ok")
                    && !phase.get("error").is_some();
                let error = phase.get("error").is_some_and(Value::is_string)
                    && !phase.get("result").is_some();
                if !ok && !error {
                    return Err(format!(
                        "transactions[{i}].phases[{j}] has invalid result/error"
                    ));
                }
                match phase.get("probes") {
                    Some(Value::Array(samples)) => validate_probe_values(
                        samples,
                        &expected_probes,
                        &format!("transactions[{i}].phases[{j}].probes"),
                    )?,
                    Some(_) => {
                        return Err(format!(
                            "transactions[{i}].phases[{j}].probes must be an array"
                        ));
                    }
                    None if ok => {
                        return Err(format!(
                            "transactions[{i}].phases[{j}].probes must be an array on success"
                        ));
                    }
                    None => (),
                }
            }
            phases
                .iter()
                .map(|p| p["phase"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        } else {
            let returns = tx
                .get("returns")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("transactions[{i}].returns must be an array"))?;
            let ids = tx
                .get("phase_ids")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("transactions[{i}].phase_ids must be an array"))?;
            if returns.is_empty() || returns.len() > phase_names.len() || ids.len() != returns.len()
            {
                return Err(format!(
                    "transactions[{i}] phase return/identity cardinality is invalid"
                ));
            }
            let mut names = Vec::new();
            for (j, (ret, id)) in returns.iter().zip(ids).enumerate() {
                if ret.as_i64().is_none() || id.as_str() != Some(phase_names[j]) {
                    return Err(format!(
                        "transactions[{i}] phase return or identity at {j} is invalid"
                    ));
                }
                names.push(phase_names[j].to_owned());
            }
            if let Some(samples) = tx.get("probes").and_then(Value::as_array) {
                if samples.len() != names.len() {
                    return Err(format!(
                        "transactions[{i}].probes must cover every returned phase"
                    ));
                }
                for (j, sample) in samples.iter().enumerate() {
                    if sample.get("phase").and_then(Value::as_str) != Some(names[j].as_str()) {
                        return Err(format!(
                            "transactions[{i}].probes[{j}] phase identity mismatch"
                        ));
                    }
                    let values =
                        sample
                            .get("values")
                            .and_then(Value::as_array)
                            .ok_or_else(|| {
                                format!("transactions[{i}].probes[{j}].values must be an array")
                            })?;
                    validate_probe_values(
                        values,
                        &expected_probes,
                        &format!("transactions[{i}].probes[{j}].values"),
                    )?;
                }
            } else if tx.get("probes").is_some() {
                return Err(format!("transactions[{i}].probes must be an array"));
            } else if returns.iter().any(|ret| ret.as_i64() == Some(1)) {
                return Err(format!(
                    "transactions[{i}].probes must be an array for successful phases"
                ));
            }
            names
        };
        if !tx.get("logs").is_some_and(Value::is_array) {
            return Err(format!("transactions[{i}].logs must be an array"));
        }
        if tx["logs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| !l.is_object() || !l.get("message").is_some_and(Value::is_string))
        {
            return Err(format!(
                "transactions[{i}].logs entries require string message"
            ));
        }
        for (j, log) in tx["logs"].as_array().unwrap().iter().enumerate() {
            // Candidate callback schema supplies rule/message/disruptive;
            // reference callback schema supplies rule_id/message/phase/disruptive.
            // Required metadata cannot disappear into null during projection.
            let rule_key = if candidate_schema { "rule" } else { "rule_id" };
            if !log
                .get(rule_key)
                .is_some_and(|v| v.is_string() || v.as_i64().is_some())
                || !log.get("disruptive").is_some_and(Value::is_boolean)
                || (!candidate_schema && !log.get("phase").is_some_and(|v| v.as_i64().is_some()))
            {
                return Err(format!(
                    "transactions[{i}].logs[{j}] is missing required {rule_key}/phase/disruptive metadata"
                ));
            }
            for field in ["rule_id", "rule"] {
                if let Some(v) = log.get(field)
                    && !(v.is_string() || v.as_i64().is_some())
                {
                    return Err(format!(
                        "transactions[{i}].logs[{j}].{field} has invalid type"
                    ));
                }
            }
            if let Some(v) = log.get("phase")
                && v.as_i64().is_none()
            {
                return Err(format!("transactions[{i}].logs[{j}].phase must be integer"));
            }
            if let Some(v) = log.get("disruptive")
                && !v.is_boolean()
            {
                return Err(format!(
                    "transactions[{i}].logs[{j}].disruptive must be boolean"
                ));
            }
        }
        if !tx
            .get("intervention")
            .is_some_and(|v| v.is_null() || v.is_string() || v.is_object())
        {
            return Err(format!(
                "transactions[{i}].intervention must be null, string, or object"
            ));
        }
        let intervention = &tx["intervention"];
        if intervention.is_object() {
            if intervention
                .get("status")
                .is_some_and(|v| v.as_i64().is_none())
                || intervention
                    .get("disruptive")
                    .is_some_and(|v| !v.is_boolean())
                || intervention.get("url").is_some_and(|v| {
                    !v.is_string() && !v.is_array()
                })
                || intervention.get("log").is_some_and(|v| !v.is_string())
                || intervention
                    .get("type")
                    .is_some_and(|v| !matches!(v.as_str(), Some("deny" | "redirect")))
            {
                return Err(format!("transactions[{i}].intervention has invalid fields"));
            }
            if let Some(url) = intervention.get("url") {
                canonical_redirect_url(url, &format!("transactions[{i}].intervention.url"))?;
            }
            if intervention.get("type").is_none()
                && (!intervention
                    .get("status")
                    .is_some_and(|v| v.as_i64().is_some())
                    || !intervention
                        .get("disruptive")
                        .is_some_and(Value::is_boolean))
            {
                return Err(format!(
                    "transactions[{i}].intervention lacks required host fields"
                ));
            }
        }
        if let Some(audit) = tx.get("audit")
            && !audit.is_null()
            && !(audit.is_object() || audit.is_string())
        {
            return Err(format!(
                "transactions[{i}].audit must be null, object, or JSON string"
            ));
        }
        if let Some(error) = tx.get("audit_error")
            && !error.is_null()
            && !error.is_string()
        {
            return Err(format!(
                "transactions[{i}].audit_error must be null or string"
            ));
        }
        if !tx
            .as_object()
            .is_some_and(|fields| fields.contains_key("audit"))
        {
            return Err(format!(
                "transactions[{i}] is missing its audit outcome field"
            ));
        }
        if candidate_schema
            && !tx
                .as_object()
                .is_some_and(|fields| fields.contains_key("audit_error"))
        {
            return Err(format!(
                "transactions[{i}] is missing its audit_error outcome field"
            ));
        }
        if value.get("audit_enabled").and_then(Value::as_bool) == Some(true) {
            let audit_present = tx.get("audit").is_some_and(|audit| !audit.is_null());
            let error_present = tx.get("audit_error").is_some_and(|error| error.is_string());
            if audit_present == error_present {
                return Err(format!(
                    "transactions[{i}] must provide exactly one of non-null audit or string audit_error when auditing is enabled"
                ));
            }
            if audit_present {
                semantic_audit(tx)
                    .map_err(|error| format!("transactions[{i}].audit is invalid: {error}"))?;
            }
        }
        let _ = phase_ids;
    }
    Ok(())
}

fn decode_case(line: &str) -> Result<Case, String> {
    let c: Case = serde_json::from_str(line).map_err(|e| e.to_string())?;
    if c.v != 1 {
        return Err("only protocol v1 is supported".into());
    }
    if c.id.is_empty() {
        return Err("id must be present (metadata only)".into());
    }
    if !c.rules.is_string() && !c.rules.is_array() {
        return Err("rules must be a UTF-8 string or byte array".into());
    }
    if let Some(bytes) = c.rules.as_array()
        && bytes.iter().any(|b| b.as_u64().is_none_or(|n| n > 255))
    {
        return Err("rules byte array must contain only integers in 0..=255".into());
    }
    for (i, tx) in c.transactions.iter().enumerate() {
        if !tx.is_object() {
            return Err(format!("transactions[{i}] must be an object"));
        }
        for field in ["client_port", "server_port", "status", "wait_ms"] {
            if let Some(value) = tx.get(field)
                && value.as_u64().is_none()
            {
                return Err(format!(
                    "transactions[{i}].{field} must be a nonnegative JSON integer"
                ));
            }
        }
        for field in [
            "client_ip",
            "server_ip",
            "method",
            "uri",
            "version",
            "protocol",
        ] {
            if let Some(value) = tx.get(field)
                && !is_bytes(value)
            {
                return Err(format!(
                    "transactions[{i}].{field} must be a UTF-8 string or byte array"
                ));
            }
        }
        for field in ["request_body", "response_body"] {
            if let Some(chunks) = tx.get(field) {
                let Some(chunks) = chunks.as_array() else {
                    return Err(format!(
                        "transactions[{i}].{field} must be an array of byte strings"
                    ));
                };
                if chunks.iter().any(|chunk| !is_bytes(chunk)) {
                    return Err(format!(
                        "transactions[{i}].{field} contains a non-byte chunk"
                    ));
                }
            }
        }
        for field in ["request_headers", "response_headers"] {
            if let Some(headers) = tx.get(field) {
                let Some(headers) = headers.as_array() else {
                    return Err(format!(
                        "transactions[{i}].{field} must be an array of [name,value] pairs"
                    ));
                };
                if headers.iter().any(|header| {
                    header.as_array().is_none_or(|pair| {
                        pair.len() != 2 || pair.iter().any(|part| !is_bytes(part))
                    })
                }) {
                    return Err(format!(
                        "transactions[{i}].{field} contains an invalid header pair"
                    ));
                }
            }
        }
    }
    if c.probes.iter().any(|p| p.is_empty()) {
        return Err("probe names must not be empty".into());
    }
    Ok(c)
}

fn is_bytes(value: &Value) -> bool {
    value.is_string()
        || value.as_array().is_some_and(|bytes| {
            bytes
                .iter()
                .all(|byte| byte.as_u64().is_some_and(|n| n <= u8::MAX as u64))
        })
}

/// Removes elements from a JSON array while preserving order; reduction only
/// accepts a candidate when the same normalized discrepancy is reproduced.
fn reduce_array<F>(items: &[Value], mut reproduces: F) -> Vec<Value>
where
    F: FnMut(&[Value]) -> bool,
{
    let mut current = items.to_vec();
    let mut granularity = 2usize;
    while !current.is_empty() {
        let chunk = current.len().div_ceil(granularity);
        let mut reduced = false;
        for start in (0..current.len()).step_by(chunk.max(1)) {
            let end = (start + chunk).min(current.len());
            let mut candidate = current.clone();
            candidate.drain(start..end);
            if reproduces(&candidate) {
                current = candidate;
                granularity = granularity.saturating_sub(1).max(2);
                reduced = true;
                break;
            }
        }
        if !reduced {
            if granularity >= current.len() {
                break;
            }
            granularity = (granularity * 2).min(current.len());
        }
    }
    current
}

/// Identifies the first semantic location of a mismatch. Reduction requires
/// this signature to remain stable, preventing a different bug from replacing
/// the original discrepancy while minimizing a stream.
fn discrepancy_signature(actual: &Value, reference: &Value) -> Option<String> {
    fn walk(a: &Value, b: &Value, path: &str) -> Option<String> {
        if a == b {
            return None;
        }
        match (a, b) {
            (Value::Object(am), Value::Object(bm)) => {
                let keys: std::collections::BTreeSet<_> = am.keys().chain(bm.keys()).collect();
                for key in keys {
                    if let Some(found) = walk(
                        am.get(key).unwrap_or(&Value::Null),
                        bm.get(key).unwrap_or(&Value::Null),
                        &format!("{path}/{key}"),
                    ) {
                        return Some(found);
                    }
                }
                Some(path.to_owned())
            }
            (Value::Array(aa), Value::Array(ba)) => {
                for i in 0..aa.len().max(ba.len()) {
                    if let Some(found) = walk(
                        aa.get(i).unwrap_or(&Value::Null),
                        ba.get(i).unwrap_or(&Value::Null),
                        &format!("{path}/{i}"),
                    ) {
                        return Some(found);
                    }
                }
                Some(path.to_owned())
            }
            // Anchor a reduction to the differing values as well as the path.
            // Otherwise an unrelated discrepancy at the same location can
            // replace the original one while ddmin is removing transactions.
            _ => {
                // The JSON pointer is the semantic class (for example
                // `/transactions/0/logs/0/message` or `/transactions/0/probes/1/value`).
                // Keep the differing values, rather than only the output path,
                // so reduction cannot silently switch to another discrepancy.
                Some(format!("class={path}\u{1f}{a}\u{1f}{b}"))
            }
        }
    }
    let (a, b) = comparable_pair(&normalize(actual), &normalize(reference));
    let mut signature = walk(&a, &b, "")?;
    // Keep the discrepancy tied to its observable execution context. Log
    // records carry both rule and phase; phase snapshots carry their phase
    // name. This prevents reduction from retaining a same-valued mismatch
    // caused by a different rule or phase.
    if let Some(rest) = signature.strip_prefix("class=") {
        let path = rest.split('\u{1f}').next().unwrap_or("");
        if let Some(index) = path.split('/').nth(2).and_then(|n| n.parse::<usize>().ok())
            && let Some(tx) = a
                .get("transactions")
                .and_then(Value::as_array)
                .and_then(|xs| xs.get(index))
        {
            let context = if path.contains("/logs/") {
                let log_index = path
                    .split("/logs/")
                    .nth(1)
                    .and_then(|s| s.split('/').next())
                    .and_then(|n| n.parse::<usize>().ok());
                log_index
                    .and_then(|i| {
                        tx.get("logs")
                            .and_then(Value::as_array)
                            .and_then(|xs| xs.get(i))
                    })
                    .map(|log| json!({"phase":log.get("phase"),"rule":log.get("rule")}))
            } else if let Some(rest) = path.split("/phases/").nth(1) {
                let phase_index = rest.split('/').next().and_then(|n| n.parse::<usize>().ok());
                phase_index
                    .and_then(|i| tx.get("phases").and_then(Value::as_array)?.get(i))
                    .map(|phase| json!({"phase":phase.get("phase"),"rule":Value::Null}))
            } else if let Some(rest) = path.split("/probes/").nth(1) {
                let probe_index = rest.split('/').next().and_then(|n| n.parse::<usize>().ok());
                probe_index
                    .and_then(|i| tx.get("probes").and_then(Value::as_array)?.get(i))
                    .map(|probe| json!({"phase":probe.get("phase"),"rule":Value::Null}))
            } else {
                None
            };
            if let Some(context) = context {
                signature.push_str(&format!("\u{1e}context={context}"));
            }
        }
    }
    Some(signature)
}

fn minimize_transactions(
    case: &Case,
    signature: &str,
    actual: &mut Adapter,
    reference: &mut Adapter,
) -> Vec<Value> {
    // Never claim a transaction discrepancy was reduced to a transactionless
    // case: that would no longer exercise the behavior under investigation.
    if case.transactions.len() <= 1 {
        return case.transactions.clone();
    }
    let mut minimized = reduce_array(&case.transactions, |transactions| {
        if transactions.is_empty() {
            return false;
        }
        let mut candidate = case.clone();
        candidate.transactions = transactions.to_vec();
        match (actual.run(&candidate), reference.run(&candidate)) {
            (Ok(a), Ok(r)) => discrepancy_signature(&a, &r).as_deref() == Some(signature),
            _ => false,
        }
    });
    // After ddmin identifies the minimal ordered transaction subsequence,
    // remove optional transaction fields one at a time. Every candidate is
    // replayed through both persistent adapters and must retain the exact
    // discrepancy signature (including semantic path and differing values).
    for tx_index in 0..minimized.len() {
        let keys: Vec<String> = minimized[tx_index]
            .as_object()
            .map(|object| object.keys().cloned().collect())
            .unwrap_or_default();
        for key in keys {
            let mut candidate_transactions = minimized.clone();
            if let Some(object) = candidate_transactions[tx_index].as_object_mut() {
                object.remove(&key);
            }
            let mut candidate = case.clone();
            candidate.transactions = candidate_transactions.clone();
            let keeps = match (actual.run(&candidate), reference.run(&candidate)) {
                (Ok(a), Ok(r)) => discrepancy_signature(&a, &r).as_deref() == Some(signature),
                _ => false,
            };
            if keeps {
                minimized = candidate_transactions;
            }
        }
    }
    minimized
}

/// Minimize a rejected rule document by deleting byte ranges. The predicate
/// replays through both adapters and keeps only the same structured rejection
/// discrepancy; successful loads and adapter failures are never candidates.
fn minimize_rejected_rules(
    case: &Case,
    signature: &str,
    actual: &mut Adapter,
    reference: &mut Adapter,
) -> Vec<u8> {
    let bytes = match &case.rules {
        Value::String(text) => Some(text.as_bytes().to_vec()),
        Value::Array(values) => Some(
            values
                .iter()
                .filter_map(Value::as_u64)
                .map(|n| n as u8)
                .collect(),
        ),
        _ => return Vec::new(),
    };
    let Some(bytes) = bytes else {
        return Vec::new();
    };
    reduce_array(
        &bytes.iter().map(|b| json!(b)).collect::<Vec<_>>(),
        |items| {
            let reduced: Option<Vec<u8>> = items
                .iter()
                .map(Value::as_u64)
                .map(|n| n.map(|n| n as u8))
                .collect();
            let Some(reduced) = reduced else { return false };
            let mut candidate = case.clone();
            candidate.rules = json!(reduced);
            match (actual.run(&candidate), reference.run(&candidate)) {
                (Ok(a), Ok(r)) => discrepancy_signature(&a, &r).as_deref() == Some(signature),
                _ => false,
            }
        },
    )
    .iter()
    .map(|b| b.as_u64().unwrap_or(0) as u8)
    .collect()
}

/// Reduce a behaviorally divergent rules document, replaying each candidate
/// with the already-minimized transaction stream against both live adapters.
/// A reduction is accepted only when the exact discrepancy signature remains.
fn minimize_behavior_rules(
    case: &Case,
    transactions: &[Value],
    signature: &str,
    actual: &mut Adapter,
    reference: &mut Adapter,
) -> Vec<u8> {
    let bytes = match &case.rules {
        Value::String(text) => Some(text.as_bytes().to_vec()),
        Value::Array(values) => values
            .iter()
            .map(Value::as_u64)
            .map(|n| n.and_then(|n| u8::try_from(n).ok()))
            .collect::<Option<Vec<_>>>(),
        _ => None,
    };
    let Some(bytes) = bytes else {
        return Vec::new();
    };
    reduce_array(
        &bytes.iter().map(|b| json!(b)).collect::<Vec<_>>(),
        |items| {
            let reduced: Option<Vec<u8>> = items
                .iter()
                .map(Value::as_u64)
                .map(|n| n.and_then(|n| u8::try_from(n).ok()))
                .collect();
            let Some(reduced) = reduced else { return false };
            let mut candidate = case.clone();
            candidate.rules = json!(reduced);
            candidate.transactions = transactions.to_vec();
            match (actual.run(&candidate), reference.run(&candidate)) {
                (Ok(a), Ok(r)) => discrepancy_signature(&a, &r).as_deref() == Some(signature),
                _ => false,
            }
        },
    )
    .iter()
    .filter_map(Value::as_u64)
    .map(|n| n as u8)
    .collect()
}

fn write_evidence(path: &str, value: &Value) -> Result<(), Box<dyn std::error::Error>> {
    use std::fs::OpenOptions;
    use std::io::Write;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.write_all(b"\n")?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return Err("usage: slate-diff ACTUAL_ARGV_JSON REFERENCE_ARGV_JSON [EVIDENCE_DIR]".into());
    }
    let actual_argv: Vec<String> = serde_json::from_str(&args[1])?;
    let reference_argv: Vec<String> = serde_json::from_str(&args[2])?;
    let evidence = args.get(3).map(String::as_str).unwrap_or("slate-evidence");
    // create_dir is an atomic reservation: never reuse a directory another run
    // may be writing to, even if it is currently empty.
    std::fs::create_dir(evidence)
        .map_err(|error| format!("cannot reserve evidence directory {evidence}: {error}"))?;
    let mut actual = Adapter::start(&actual_argv)?;
    let mut reference = Adapter::start(&reference_argv)?;
    let mut failed = false;
    for (index, line) in io::stdin().lock().lines().enumerate() {
        let line = line?;
        let case = match decode_case(&line) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("line {} rejected: {e}", index + 1);
                println!(
                    "{}",
                    json!({"v":1,"status":"invalid_input","line":index+1,"error":e})
                );
                failed = true;
                continue;
            }
        };
        let a = match actual.run(&case) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("case {} actual adapter failure: {e}", case.id);
                println!(
                    "{}",
                    json!({"v":1,"id":case.id,"status":"adapter_error","side":"actual"})
                );
                failed = true;
                continue;
            }
        };
        let r = match reference.run(&case) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("case {} reference adapter failure: {e}", case.id);
                println!(
                    "{}",
                    json!({"v":1,"id":case.id,"status":"adapter_error","side":"reference"})
                );
                failed = true;
                continue;
            }
        };
        if differs(&a, &r) {
            let path = format!("{evidence}/case-{index:08}.json");
            let signature = discrepancy_signature(&a, &r).unwrap_or_default();
            let minimized = minimize_transactions(&case, &signature, &mut actual, &mut reference);
            let mut reduced_case = case.clone();
            reduced_case.transactions = minimized.clone();
            let minimized_rules = if case.transactions.is_empty() {
                minimize_rejected_rules(&case, &signature, &mut actual, &mut reference)
            } else {
                minimize_behavior_rules(&case, &minimized, &signature, &mut actual, &mut reference)
            };
            if !minimized_rules.is_empty() {
                reduced_case.rules = json!(minimized_rules);
            }
            let reduced_a = actual.run(&reduced_case)?;
            let reduced_r = reference.run(&reduced_case)?;
            let value = json!({"protocol":1,"signature":signature,"case":case,"actual_raw":a,"reference_raw":r,
                "actual_normalized":normalize(&a),"reference_normalized":normalize(&r),
                "minimized_case":reduced_case,"minimized_rules_bytes":minimized_rules,
                "minimized_actual_raw":reduced_a,"minimized_reference_raw":reduced_r});
            write_evidence(&path, &value)?;
            println!(
                "{}",
                // A concrete mismatch in a field explicitly present in both
                // adapter observations is a reliable difference even when
                // the overall observation set is incomplete. Do not weaken
                // that finding to "incomplete" merely because other fields
                // remain unobservable.
                json!({"v":1,"id":case.id,"status":"difference","verdict":"difference","evidence":path})
            );
        } else {
            // Retain both raw adapter outputs and the exact input even when
            // they compare equal; a verdict alone is not reproducible evidence.
            let path = format!("{evidence}/case-{index:08}.json");
            let value = json!({"protocol":1,"case":case,"actual_raw":a,"reference_raw":r,
                "actual_normalized":normalize(&a),"reference_normalized":normalize(&r),
                "verdict":"incomplete","incomplete_reasons":OBSERVATION_GAPS,
                "compared":["load","reason","per-phase outcomes","TX probes","rule/message logs","intervention","common audit metadata"]});
            write_evidence(&path, &value)?;
            println!(
                "{}",
                json!({"v":1,"id":case.id,"status":"equal","verdict":"incomplete","evidence":path,
                    "incomplete_reasons":OBSERVATION_GAPS,
                    "compared":["load","reason","per-phase outcomes","TX probes","rule/message logs","intervention","common audit metadata"]})
            );
        }
    }
    // Closing stdin is required for persistent adapters to observe EOF and exit.
    // A batch is not valid if either persistent worker fails to shut down
    // cleanly, even when every per-case response was well-formed. Attempt to
    // close both sides so the second child is reaped on the first-side error.
    let a = actual.close();
    let r = reference.close();
    if a.is_err() || r.is_err() {
        let actual_error = a.as_ref().err().map(ToString::to_string);
        let reference_error = r.as_ref().err().map(ToString::to_string);
        println!(
            "{}",
            json!({"v":1,"status":"batch_invalid","reason":"adapter_shutdown_failure",
            "actual_error":actual_error,"reference_error":reference_error})
        );
        return Err(format!(
            "adapter shutdown failure actual={actual_error:?}, reference={reference_error:?}"
        )
        .into());
    }
    let a = a?;
    let r = r?;
    if !a.success() || !r.success() || failed {
        return Err(format!("adapter exit status actual={a}, reference={r}").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_state_fixture_observes_write_update_delete_without_per_tx_reset() {
        let line = include_str!("../evidence/persistent-ip-counter-transitions.jsonl");
        let case = decode_case(line).expect("persistent fixture follows v1 transport");
        assert_eq!(case.transactions.len(), 4);
        let rules = case
            .rules
            .as_str()
            .expect("fixture rules are readable UTF-8");
        assert!(rules.contains("setvar:ip.count=+1"));
        assert!(rules.contains("setvar:ip.count=+2"));
        assert!(rules.contains("setvar:!ip.count"));
        assert!(!rules.contains("setvar:ip.count=0"));
        assert!(rules.contains("SecRule IP:count \"@eq 3\""));
        assert!(rules.contains("SecRule IP:count \"@eq 0\""));
        assert_eq!(
            case.transactions[0]["client_ip"],
            case.transactions[3]["client_ip"]
        );
    }

    #[test]
    fn expiry_fixture_records_equivalent_before_and_after_effects() {
        let input = include_str!("../evidence/expiry-sequence/input.jsonl");
        let case = decode_case(input).expect("expiry fixture follows v1 transport");
        assert_eq!(case.transactions.len(), 4);
        assert_eq!(case.transactions[3]["wait_ms"], 2200);
        assert!(
            case.rules
                .as_str()
                .is_some_and(|rules| rules.contains("expirevar:ip.views=1"))
        );

        let evidence: Value = serde_json::from_str(include_str!(
            "../evidence/expiry-sequence/case-00000000.json"
        ))
        .expect("live expiry comparison evidence is valid JSON");
        assert_eq!(evidence["verdict"], "incomplete");
        let actual = &evidence["actual_raw"];
        let reference = &evidence["reference_raw"];
        assert!(
            differs(actual, reference),
            "missing candidate audit evidence cannot establish equivalence"
        );
        for observation in [actual, reference] {
            let txs = observation["transactions"]
                .as_array()
                .expect("transactions");
            assert_eq!(txs.len(), 4, "all four transactions must be observed");
            for (index, expected_rule) in ["103", "103", "103", "104"].iter().enumerate() {
                assert!(
                    txs[index]["logs"]
                        .as_array()
                        .is_some_and(|logs| logs.iter().any(|log| {
                            log["rule"] == *expected_rule
                                || log["rule_id"] == expected_rule.parse::<i64>().unwrap()
                        })),
                    "transaction {index} should expose rule {expected_rule} effect"
                );
            }
            assert!(
                txs[2]["logs"].as_array().is_some_and(|logs| logs
                    .iter()
                    .any(|log| { log["rule"] == "103" || log["rule_id"] == 103 })),
                "stored value must be visible before expiry"
            );
            assert!(
                txs[3]["logs"].as_array().is_some_and(|logs| logs
                    .iter()
                    .any(|log| { log["rule"] == "104" || log["rule_id"] == 104 })),
                "expiry must be visible through the subsequent rule effect"
            );
        }
    }
    #[test]
    fn meaningful_observations_are_compared() {
        assert!(differs(
            &json!({"load":"reject","reason":"unknown action"}),
            &json!({"load":"reject","reason":"bad operator"})
        ));
        assert_eq!(
            comparable_view(
                &json!({"load":"accept","reason":"","transactions":[{"logs":["one"]}]})
            ),
            comparable_view(
                &json!({"load":"accept","reason":"","transactions":[{"logs":["two"]}]})
            )
        );
        let reference = json!({"load":"accept","reason":"","transactions":[{"returns":[1,1,1,1,1,1,1],"logs":[],"audit":"{}"}]});
        let candidate = json!({"load":"accept","reason":"","transactions":[{"phases":[{"result":"ok"}, {"result":"ok"}, {"result":"ok"}, {"result":"ok"}, {"result":"ok"}, {"result":"ok"}, {"result":"ok"}],"logs":[],"tx":[],"status":200}]});
        assert!(!differs(&reference, &candidate));
        assert!(differs(
            &json!({"load":"accept","reason":"","transactions":[{}]}),
            &json!({"load":"accept","reason":"","transactions":[]})
        ));
        assert!(!differs(
            &json!({"timestamp":12,"event":"x"}),
            &json!({"timestamp":99,"event":"x"})
        ));
        assert!(differs(
            &json!({"load":"accept","reason":"","transactions":[]}),
            &json!({"load":"reject","reason":"","transactions":[]})
        ));
    }

    #[test]
    fn equivalent_simple_adapter_schemas_compare_equal() {
        // The candidate reports phase objects and byte arrays while the host
        // reports integer return codes and UTF-8 strings. Assert actual
        // phase-boundary data as well as completion, including unavailable
        // values, rather than accepting a schema-only empty transaction.
        let phase_names = [
            "Connection",
            "Uri",
            "RequestHeaders",
            "RequestBody",
            "ResponseHeaders",
            "ResponseBody",
            "Logging",
        ];
        let reference_probes: Vec<Value> = phase_names
            .iter()
            .map(|phase| {
                json!({
                    "phase":phase,
                    "values":[if *phase == "Connection" {
                        json!({"name":"TX:key","available":false})
                    } else {
                        json!({"name":"TX:key","available":true,"value":"alpha"})
                    }]
                })
            })
            .collect();
        let reference = json!({"load":"accept","reason":"","phase_schema":2,"transactions":[{
            "returns":[1,1,1,1,1,1,1],"phase_ids":phase_names,"logs":[],"probes":reference_probes,"audit":"{}"
        }]});
        let candidate_phases: Vec<Value> = phase_names
            .iter()
            .map(|phase| {
                json!({
                    "phase":phase,"result":"ok","probes":[if *phase == "Connection" {
                        json!({"name":"TX:key","available":false,"value":null})
                    } else {
                        json!({"name":"TX:key","available":true,"value":[97,108,112,104,97]})
                    }]
                })
            })
            .collect();
        let candidate = json!({"load":"accept","reason":"","phase_schema":2,"transactions":[{
            "phases":candidate_phases,
            "logs":[],"tx":[],"status":200,"intervention":"None"
        }]});
        assert!(!differs(&candidate, &reference));
        assert_eq!(discrepancy_signature(&candidate, &reference), None);
        let mut wrong_phase_value = candidate.clone();
        wrong_phase_value["transactions"][0]["phases"][3]["probes"][0]["value"] = json!([98]);
        assert!(
            differs(&wrong_phase_value, &reference),
            "a probe value mismatch at one boundary must remain visible"
        );
        let stopped = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1,1,1,1,1,1,0],"logs":[]
        }]});
        assert!(
            differs(&candidate, &stopped),
            "phase return outcomes must not collapse to a count"
        );
    }

    #[test]
    fn normalization_preserves_timestamp_intervals_order_presence_and_aliasing() {
        let a = json!({"transactions":[{"audit":"{\"transaction\":{\"unique_id\":\"a\",\"time_stamp\":10,\"request\":{\"timestamp\":\"literal\"}}}"}]});
        let b = json!({"transactions":[{"audit":"{\"transaction\":{\"unique_id\":\"x\",\"time_stamp\":99,\"request\":{\"timestamp\":\"literal\"}}}"}]});
        assert_eq!(normalize(&a), normalize(&b));
        assert_ne!(
            normalize(&a),
            normalize(
                &json!({"transactions":[{"audit":"{\"transaction\":{\"unique_id\":\"x\",\"time_stamp\":99,\"request\":{\"timestamp\":\"changed\"}}}"}]})
            )
        );
        assert_eq!(
            normalize(&a),
            normalize(
                &json!({"transactions":[{"audit":"{\"transaction\":{\"unique_id\":\"z\",\"time_stamp\":11,\"request\":{\"timestamp\":\"literal\"}}}"}]})
            )
        );
        let one_sided = json!({"transactions":[{"audit":"{\"transaction\":{\"unique_id\":\"x\",\"time_stamp\":99,\"request\":{\"timestamp\":\"literal\",\"unique_id\":\"header-id\"}}}"}]});
        assert_ne!(normalize(&a), normalize(&one_sided));
        let sequence = |times: Vec<Value>| json!({"transactions":times.into_iter().map(|time| json!({"audit":json!({"transaction":{"time_stamp":time}}).to_string()})).collect::<Vec<_>>()});
        assert_eq!(
            normalize(&sequence(vec![
                json!(100),
                json!(102),
                json!(102),
                json!(107)
            ])),
            normalize(&sequence(vec![
                json!(900),
                json!(902),
                json!(902),
                json!(907)
            ]))
        );
        assert_ne!(
            normalize(&sequence(vec![json!(100), json!(102)])),
            normalize(&sequence(vec![json!(900), json!(903)]))
        );
        assert_ne!(
            normalize(&sequence(vec![json!(100), json!(102)])),
            normalize(&sequence(vec![json!(900), json!(900)]))
        );
        assert_ne!(
            normalize(&sequence(vec![json!(100), json!(102)])),
            normalize(&sequence(vec![json!(900)]))
        );
        let string_times = sequence(vec![json!("nonsense"), json!("later")]);
        assert_eq!(
            normalize(&string_times),
            string_times,
            "unsupported timestamp strings remain explicit evidence"
        );
    }

    #[test]
    fn explicit_phase_schema_compares_named_boundaries_without_guessing_legacy_slots() {
        let reference = json!({"load":"accept","reason":"","phase_schema":2,"transactions":[{
            "returns":[1,1],"phase_ids":["Connection","RequestHeaders"],"logs":[]
        }]});
        let candidate = json!({"load":"accept","reason":"","phase_schema":2,"transactions":[{
            "phases":[{"phase":"Connection","result":"ok"},{"phase":"RequestHeaders","result":"ok"}],"logs":[]
        }]});
        assert!(!differs(&candidate, &reference));
        let misassociated = json!({"load":"accept","reason":"","phase_schema":2,"transactions":[{
            "returns":[1,1],"phase_ids":["Connection","RequestBody"],"logs":[]
        }]});
        assert!(differs(&candidate, &misassociated));
        let sparse_legacy = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1,1],"logs":[]
        }]});
        // Without explicit phase IDs, do not fabricate associations from array indices.
        assert!(differs(&candidate, &sparse_legacy));
    }

    #[test]
    fn audit_schema_projection_and_host_interventions_compare_semantics() {
        let reference = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{
            "returns":[1],"logs":[],
            "audit":"{\"transaction\":{\"client_ip\":\"192.0.2.1\",\"client_port\":42,\"host_ip\":\"198.51.100.2\",\"host_port\":8080,\"is_interrupted\":true,\"request\":{\"method\":\"GET\",\"http_version\":\"1.1\",\"uri\":\"/blocked\"},\"response\":{\"http_code\":403},\"unique_id\":\"nondeterministic\"}}",
            "intervention":{"status":403,"disruptive":true}
        }]});
        let candidate = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{
            "phases":[{"result":"ok"}],"logs":[],
            "audit":"{\"transaction\":{\"client_ip\":\"192.0.2.1\",\"client_port\":42,\"host_ip\":\"198.51.100.2\",\"host_port\":8080,\"is_interrupted\":true,\"request\":{\"method\":\"GET\",\"http_version\":\"1.1\",\"uri\":\"/blocked\"},\"response\":{\"http_code\":403},\"unique_id\":\"slate-tx\"}}",
            "intervention":{"type":"deny","status":403}
        }]});
        assert!(!differs(&candidate, &reference));
        let mismatch = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{
            "phases":[{"result":"ok"}],"logs":[],
            "audit":"{\"transaction\":{\"client_ip\":\"192.0.2.1\",\"client_port\":42,\"host_ip\":\"198.51.100.2\",\"host_port\":8080,\"is_interrupted\":true,\"request\":{\"method\":\"GET\",\"http_version\":\"1.1\",\"uri\":\"/other\"},\"response\":{\"http_code\":403}}}",
            "intervention":{"type":"deny","status":403}
        }]});
        assert!(differs(&mismatch, &reference));
    }

    #[test]
    fn redirect_intervention_schemas_compare_without_becoming_denials() {
        let reference = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1],"logs":[],"intervention":{"status":302,"disruptive":true,"url":"/login"}
        }]});
        let candidate = json!({"load":"accept","reason":"","transactions":[{
            "phases":[{"result":"ok"}],"logs":[],"status":302,
            "intervention":{"type":"redirect","url":"/login"}
        }]});
        // A response status does not attest to the Rust intervention's
        // STATE.STATUS; absent intervention status remains unknown.
        assert!(differs(&candidate, &reference));
        let wrong_target = json!({"load":"accept","reason":"","transactions":[{
            "phases":[{"result":"ok"}],"logs":[],"intervention":{"type":"redirect","url":"/elsewhere"}
        }]});
        assert!(differs(&wrong_target, &reference));
        let candidate_wrong_status = json!({"load":"accept","reason":"","transactions":[{
            "phases":[{"result":"ok"}],"logs":[],"status":307,
            "intervention":{"type":"redirect","url":"/login"}
        }]});
        assert!(
            differs(&candidate_wrong_status, &reference),
            "redirect status is host-visible and must remain compared"
        );
        let mut null_state_status = candidate.clone();
        null_state_status["transactions"][0]["intervention"]["status"] = Value::Null;
        assert!(differs(&null_state_status, &reference));
        let mut actual_state_status = candidate.clone();
        actual_state_status["transactions"][0]["intervention"]["status"] = json!(302);
        assert!(!differs(&actual_state_status, &reference));
        let mut byte_url = actual_state_status.clone();
        byte_url["transactions"][0]["intervention"]["url"] = json!([47, 108, 111, 103, 105, 110]);
        assert!(!differs(&byte_url, &reference), "UTF-8 string and exact URL bytes compare equally");
        let case = decode_case(r#"{"v":1,"id":"bad-url","rules":"","transactions":[{}]}"#).unwrap();
        let valid = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,
            "transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],
                "logs":[],"intervention":{"type":"redirect","url":"/login"},"audit":null,"audit_error":"disabled"}]});
        for invalid in [json!([256]), json!([-1]), json!(["47"]), json!(false)] {
            let mut malformed = valid.clone();
            malformed["transactions"][0]["intervention"]["url"] = invalid;
            assert!(differs(&malformed, &reference), "invalid URL must not be normalized");
            let message = validate_observation(&malformed, &case).unwrap_err();
            assert!(message.contains("intervention.url"), "{message}");
        }
    }

    #[test]
    fn response_status_is_distinct_from_intervention_and_availability_is_significant() {
        let reference = json!({"load":"accept","reason":"","transactions":[{
            "returns":[],"logs":[],"http_response":{"status":{"available":true,"value":200}},
            "intervention":{"status":302,"disruptive":true,"url":"/login"}
        }]});
        let candidate = json!({"load":"accept","reason":"","transactions":[{
            "phases":[],"logs":[],"http_response":{"status":{"available":true,"value":200}},
            "intervention":{"type":"redirect","status":302,"url":"/login"}
        }]});
        assert!(!differs(&candidate, &reference));
        let mut wrong_response = candidate.clone();
        wrong_response["transactions"][0]["http_response"]["status"]["value"] = json!(302);
        assert!(differs(&wrong_response, &reference));
        let mut unavailable = candidate;
        unavailable["transactions"][0]["http_response"]["status"]["available"] = json!(false);
        assert!(differs(&unavailable, &reference));
    }

    #[test]
    fn live_setvar_fixture_proves_reference_probe_and_candidate_bytes_align() {
        // Captured from independent processes: ModSecurity exposes TX values
        // as strings while the candidate exposes byte vectors, and the
        // adapters attach those values to different phase-boundary schemas.
        let evidence: Value =
            serde_json::from_str(include_str!("../evidence/tx-setvar-schema-live.json")).unwrap();
        let actual = &evidence["actual_raw"];
        let reference = &evidence["reference_raw"];
        assert_eq!(comparable_view(actual), comparable_view(reference));
        let view = comparable_view(actual).unwrap();
        let probes = view["transactions"][0]["probes"].as_array().unwrap();
        let setvar_phase = probes
            .iter()
            .find(|probe| probe["phase"] == "RequestHeaders")
            .unwrap();
        assert_eq!(setvar_phase["name"], "TX:key");
        assert_eq!(setvar_phase["available"], true);
        assert_eq!(setvar_phase["value"], json!([118, 97, 108, 117, 101]));
    }

    #[test]
    fn live_simple_batch_preserves_equal_outcome_and_marks_scope_incomplete() {
        let evidence: Value =
            serde_json::from_str(include_str!("../evidence/simple-equivalent-live/case.json"))
                .unwrap();
        assert_eq!(evidence["verdict"], "incomplete");
        assert!(
            !differs(&evidence["actual_raw"], &evidence["reference_raw"]),
            "live public-API and candidate adapters should agree on this simple rule"
        );
        let input: Value = serde_json::from_str(include_str!(
            "../evidence/simple-equivalent-live/input.jsonl"
        ))
        .unwrap();
        assert_eq!(input["transactions"][0]["request_headers"][0][0], "X-A");
        assert_eq!(input["transactions"][0]["request_headers"][1][1], "2");
        assert_eq!(input["transactions"][0]["request_body"], json!(["a", "b"]));
        assert_eq!(input["rules"], evidence["case"]["rules"]);
        assert_eq!(input["transactions"], evidence["case"]["transactions"]);
        assert_eq!(input["probes"], evidence["case"]["probes"]);
    }

    #[test]
    fn observed_probe_and_rejection_differences_are_not_downgraded() {
        let reference = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1],"logs":[],"probes":[{"phase":"Uri","values":[
                {"name":"TX:KEY","available":true,"value":"old"}]}]
        }]});
        let actual = json!({"load":"accept","reason":"","transactions":[{
            "phases":[{"phase":"Uri","result":"ok","probes":[
                {"name":"TX:KEY","available":true,"value":[110,101,119]}]}],
            "logs":[],"intervention":"None"
        }]});
        let signature = discrepancy_signature(&actual, &reference).unwrap();
        assert!(signature.contains("/transactions/0/probes/0/value"));

        let rejected_a = json!({"load":"reject","reason":"unknown action","transactions":[]});
        let rejected_b = json!({"load":"reject","reason":"bad operator","transactions":[]});
        assert!(differs(&rejected_a, &rejected_b));
        assert!(
            discrepancy_signature(&rejected_a, &rejected_b)
                .unwrap()
                .contains("/reason")
        );
    }

    #[test]
    fn ordered_tx_probe_samples_compare_across_adapter_schemas() {
        let reference = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1,1,1],"logs":[],"probes":[
                {"phase":"Connection","values":[{"name":"TX:key","available":false}]},
                {"phase":"RequestHeaders","values":[{"name":"TX:key","available":true,"value":"alpha"}]},
                {"phase":"RequestBody","values":[{"name":"TX:key","available":true,"value":"bravo"}]}
            ]
        }]});
        let candidate = json!({"load":"accept","reason":"","transactions":[{
            "phases":[
                {"phase":"Connection","result":"ok","probes":[{"name":"TX:key","available":false,"value":null}]},
                {"phase":"RequestHeaders","result":"ok","probes":[{"name":"TX:key","available":true,"value":[97,108,112,104,97]}]},
                {"phase":"RequestBody","result":"ok","probes":[{"name":"TX:key","available":true,"value":[98,114,97,118,111]}]}
            ],"logs":[],"intervention":"None"
        }]});
        assert!(!differs(&candidate, &reference));
        let wrong_order = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1,1,1],"logs":[],"probes":[
                {"phase":"Connection","values":[{"name":"TX:key","available":false}]},
                {"phase":"RequestHeaders","values":[{"name":"TX:key","available":true,"value":"bravo"}]},
                {"phase":"RequestBody","values":[{"name":"TX:key","available":true,"value":"alpha"}]}
            ]
        }]});
        assert!(differs(&candidate, &wrong_order));
    }

    #[test]
    fn ordered_cross_transaction_state_observations_are_not_collapsed() {
        let reference = json!({"load":"accept","reason":"","transactions":[
            {"returns":[1],"logs":[],"probes":[{"phase":"RequestHeaders","values":[
                {"name":"TX:key","available":true,"value":"first"}]}]},
            {"returns":[1],"logs":[],"probes":[{"phase":"RequestHeaders","values":[
                {"name":"TX:key","available":true,"value":"second"}]}]}
        ]});
        let candidate = json!({"load":"accept","reason":"","transactions":[
            {"phases":[{"phase":"RequestHeaders","result":"ok","probes":[
                {"name":"TX:key","available":true,"value":[102,105,114,115,116]}]}],"logs":[]},
            {"phases":[{"phase":"RequestHeaders","result":"ok","probes":[
                {"name":"TX:key","available":true,"value":[115,101,99,111,110,100]}]}],"logs":[]}
        ]});
        assert!(!differs(&candidate, &reference));

        let reversed = json!({"load":"accept","reason":"","transactions":[
            {"returns":[1],"logs":[],"probes":[{"phase":"RequestHeaders","values":[
                {"name":"TX:key","available":true,"value":"second"}]}]},
            {"returns":[1],"logs":[],"probes":[{"phase":"RequestHeaders","values":[
                {"name":"TX:key","available":true,"value":"first"}]}]}
        ]});
        assert!(differs(&candidate, &reversed));
    }

    #[test]
    fn rejected_load_preserves_transaction_cardinality_and_identity() {
        let candidate = json!({"load":"reject","reason":"unknown action",
            "transactions":[{"transaction_id":"slate-tx-0","error":"unknown action"},
                {"transaction_id":"slate-tx-1","error":"unknown action"}]});
        let reference = json!({"load":"reject","reason":"unknown action",
            "transactions":[{"transaction_id":"slate-tx-0","error":"other wording"},
                {"transaction_id":"slate-tx-1","error":"other wording"}]});
        assert!(!differs(&candidate, &reference));
        let wrong_count = json!({"load":"reject","reason":"unknown action",
            "transactions":[{"transaction_id":"slate-tx-0","error":"x"}]});
        assert!(differs(&candidate, &wrong_count));
    }
    #[test]
    fn adapter_errors_and_incomplete_results_fail_closed() {
        let case = decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[{}]}"#).unwrap();
        assert!(validate_observation(&json!({"error":"unsupported probes"}), &case).is_err());
        assert!(
            validate_observation(
                &json!({"load":"accept","reason":"","transactions":[]}),
                &case
            )
            .is_err()
        );
        let valid = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"}]});
        assert!(validate_observation(&valid, &case).is_ok());
        for invalid in [
            json!({"load":"accept","reason":"","transactions":[]}),
            json!({"load":"accept","reason":"","transactions":[{}]}),
            json!({"load":"accept","reason":"","transactions":[{"phases":[],"logs":[],"intervention":null}],"audit_enabled":true}),
            json!({"load":"accept","reason":"","transactions":[{"phases":[],"logs":{},"intervention":null}]}),
            json!({"load":"accept","reason":"","transactions":[{"returns":["ok"],"logs":[],"intervention":null}]}),
            json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Uri","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"}]}),
            json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok"}],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"}]}),
            json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[{"message":"m","disruptive":"yes"}],"intervention":null,"audit":null,"audit_error":"disabled"}]}),
            json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":{"type":"redirect","url":false},"audit":null,"audit_error":"disabled"}]}),
            json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit_error":"disabled"}]}),
        ] {
            assert!(
                validate_observation(&invalid, &case).is_err(),
                "invalid observation accepted: {invalid}"
            );
            // The adapter boundary rejects these before `differs` can produce
            // an equality verdict; projection alone is intentionally not a validator.
            assert!(validate_observation(&invalid, &case).is_err());
        }
    }

    #[test]
    fn phase_schema_and_log_metadata_are_mandatory_and_error_phases_are_runtime_results() {
        let case = decode_case(
            r#"{"v":1,"id":"contract","rules":"","transactions":[{}],"probes":["TX:x"]}"#,
        )
        .unwrap();
        let base = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,
            "transactions":[{"transaction_id":"slate-tx-0","phases":[
                {"phase":"Connection","result":"ok","probes":[{"name":"TX:x","available":false,"value":null}]}
            ],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"}]});
        assert!(validate_observation(&base, &case).is_ok());
        for schema in [None, Some(json!(1)), Some(json!("2"))] {
            let mut malformed = base.clone();
            if let Some(schema) = schema {
                malformed["phase_schema"] = schema;
            } else {
                malformed.as_object_mut().unwrap().remove("phase_schema");
            }
            assert!(validate_observation(&malformed, &case).is_err());
        }

        let mut no_rule = base.clone();
        no_rule["transactions"][0]["logs"] = json!([{"message":"m","disruptive":false}]);
        assert!(validate_observation(&no_rule, &case).is_err());
        let mut no_disruptive = base.clone();
        no_disruptive["transactions"][0]["logs"] = json!([{"rule":"7","message":"m"}]);
        assert!(validate_observation(&no_disruptive, &case).is_err());

        // A phase execution error is a valid runtime observation even when no
        // probes could be sampled; success still requires the requested probe.
        let mut runtime_error = base.clone();
        runtime_error["transactions"][0]["phases"] = json!([
            {"phase":"Connection","error":"synthetic processing failure"}
        ]);
        assert!(validate_observation(&runtime_error, &case).is_ok());
        let view = comparable_view(&runtime_error).unwrap();
        assert_eq!(view["transactions"][0]["phases"][0]["result"], "error");
        assert!(
            view["transactions"][0]["probes"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        runtime_error["transactions"][0]["phases"][0]["probes"] = json!("malformed");
        assert!(validate_observation(&runtime_error, &case).is_err());
        let mut successful_missing_probe = base;
        successful_missing_probe["transactions"][0]["phases"][0]
            .as_object_mut()
            .unwrap()
            .remove("probes");
        assert!(validate_observation(&successful_missing_probe, &case).is_err());

        let reference_runtime_error = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,
            "transactions":[{"transaction_id":"slate-tx-0","returns":[-1],"phase_ids":["Connection"],
                "logs":[],"intervention":null,"audit":null}]});
        assert!(validate_observation(&reference_runtime_error, &case).is_ok());
        let reference_success_missing_probe = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,
            "transactions":[{"transaction_id":"slate-tx-0","returns":[1],"phase_ids":["Connection"],
                "logs":[],"intervention":null,"audit":null}]});
        assert!(validate_observation(&reference_success_missing_probe, &case).is_err());
    }

    #[test]
    fn transaction_identity_is_required_and_bound_to_input_order() {
        let case = decode_case(r#"{"v":1,"id":"ids","rules":"","transactions":[{},{}]}"#).unwrap();
        let observation = |ids: [&str; 2]| {
            json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":false,"transactions":[
                {"transaction_id":ids[0],"phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"},
                {"transaction_id":ids[1],"phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"}
            ]})
        };
        assert!(validate_observation(&observation(["slate-tx-0", "slate-tx-1"]), &case).is_ok());
        for ids in [
            ["slate-tx-1", "slate-tx-0"],
            ["slate-tx-0", "slate-tx-0"],
            ["other", "slate-tx-1"],
        ] {
            assert!(validate_observation(&observation(ids), &case).is_err());
        }
        let missing = json!({"load":"accept","reason":"","transactions":[
            {"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit":null,"audit_error":"disabled"},
            {"phases":[],"logs":[],"intervention":null}
        ]});
        assert!(validate_observation(&missing, &case).is_err());
    }

    #[test]
    fn rejected_rules_require_per_input_transaction_error_records() {
        let case =
            decode_case(r#"{"v":1,"id":"reject","rules":"bad","transactions":[{},{}]}"#).unwrap();
        let valid = json!({"load":"reject","reason":"syntax error","phase_schema":2,"audit_enabled":false,"transactions":[
            {"transaction_id":"slate-tx-0","error":UNEXECUTED_AFTER_REJECTION},
            {"transaction_id":"slate-tx-1","error":UNEXECUTED_AFTER_REJECTION}
        ]});
        assert!(validate_observation(&valid, &case).is_ok());
        assert!(comparable_view(&valid).unwrap()["transactions"][0]["rejected"] == true);
        for malformed in [
            json!({"load":"reject","reason":"x","phase_schema":2,"audit_enabled":false,"transactions":[]}),
            json!({"load":"reject","reason":"x","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"wrong","error":"x"},{"transaction_id":"slate-tx-1","error":"x"}]}),
            json!({"load":"reject","reason":"x","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","error":"attacker supplied error"},{"transaction_id":"slate-tx-1","error":UNEXECUTED_AFTER_REJECTION}]}),
            json!({"load":"reject","reason":"x","phase_schema":2,"audit_enabled":false,"transactions":[{"transaction_id":"slate-tx-0","error":"x"},{"transaction_id":"slate-tx-1","error":"x"}]}),
            json!({"error":"protocol failure"}),
        ] {
            assert!(
                validate_observation(&malformed, &case).is_err(),
                "accepted {malformed}"
            );
        }
        let zero = decode_case(r#"{"v":1,"id":"zero","rules":"bad","transactions":[]}"#).unwrap();
        assert!(validate_observation(&json!({"load":"reject","reason":"x","phase_schema":2,"audit_enabled":false,"transactions":[]}), &zero).is_ok());
    }

    #[test]
    fn rejection_diagnostics_and_audit_one_sided_fields_remain_semantic() {
        let rejection = |reason: &str, control: &str| {
            json!({
                "load":"reject", "reason":reason, "phase_schema":2, "audit_enabled":false,
                "transactions":[{"transaction_id":"slate-tx-0","error":UNEXECUTED_AFTER_REJECTION,"control":control}]
            })
        };
        assert!(differs(
            &rejection("parse error", "a"),
            &rejection("other category", "b")
        ));
        assert!(!differs(
            &rejection("parse error", "same"),
            &rejection("parse error", "same")
        ));

        let audit = |extra: Value| {
            json!({"audit":{"transaction":{
                "request":{"method":"GET","uri":"/","http_version":"1.1"},
                "response":{"http_code":200}, "is_interrupted":false,
                "time_stamp":"Mon Dec 14 00:48:59 2026", "unique_id":"volatile-A",
                "producer":{"modsecurity":"3.0.17"}, "messages":[{"message":"blocked"}],
                "extra":extra
            }}})
        };
        let baseline = semantic_audit(&audit(json!(null))).unwrap();
        let shifted = json!({"audit":{"transaction":{
            "request":{"method":"GET","uri":"/","http_version":"1.1"},
            "response":{"http_code":200}, "is_interrupted":false,
            "time_stamp":"Mon Dec 14 00:49:59 2026", "unique_id":"volatile-B",
            "producer":{"modsecurity":"3.0.17"}, "messages":[{"message":"blocked"}], "extra":null
        }}});
        assert_ne!(
            normalize(&baseline),
            normalize(&semantic_audit(&shifted).unwrap()),
            "unsupported human-readable timestamps remain evidence and cannot be declared equivalent"
        );
        for changed in [
            json!({"audit":{"transaction":{"request":{"method":"GET","uri":"/","http_version":"1.1"},"response":{"http_code":200},"is_interrupted":false,"messages":[{"message":"changed"}],"extra":null}}}),
            json!({"audit":{"transaction":{"request":{"method":"GET","uri":"/","http_version":"1.1"},"response":{"http_code":200},"is_interrupted":true,"producer":{"modsecurity":"3.0.17"},"messages":[{"message":"blocked"}],"extra":null}}}),
            json!({"audit":{"transaction":{"request":{"method":"GET","uri":"/","http_version":"1.1"},"response":{"http_code":200},"is_interrupted":false,"producer":{"modsecurity":"3.0.17"},"messages":[{"message":"blocked"}],"extra":null,"one_sided":"value"}}}),
        ] {
            assert_ne!(baseline, semantic_audit(&changed).unwrap());
        }
    }

    #[test]
    fn stdout_framing_diagnostic_preserves_length_and_hex_prefix() {
        let bytes = b"banner\n{\\\"ok\\\":true}\n";
        assert_eq!(
            hex_prefix(bytes),
            "62 61 6e 6e 65 72 0a 7b 5c 22 6f 6b 5c 22 3a 74 72 75 65 7d 0a"
        );
        let error = serde_json::from_slice::<Value>(bytes).unwrap_err();
        assert!(
            format!(
                "invalid adapter JSON: {error}; len={}; hex_prefix={}",
                bytes.len(),
                hex_prefix(bytes)
            )
            .contains("hex_prefix=62 61 6e")
        );
    }

    #[cfg(unix)]
    #[test]
    fn persistent_adapter_hang_after_eof_is_killed_and_reaped_within_deadline() {
        let command = vec!["python3".into(), "-c".into(), "import json,sys,time; [print(json.dumps({'dispatch_id':(e:=json.loads(line))['dispatch_id'],'load':'accept','reason':'','phase_schema':2,'audit_enabled':False,'transactions':[{'transaction_id':'slate-tx-0','phases':[{'phase':'Connection','result':'ok','probes':[]}],'logs':[],'intervention':None,'audit':None,'audit_error':'disabled'}]}),flush=True) for line in sys.stdin]; time.sleep(30)".into()];
        let case =
            decode_case(r#"{"v":1,"id":"shutdown","rules":"","transactions":[{}]}"#).unwrap();
        let started = Instant::now();
        let mut adapter = Adapter::start(&command).unwrap();
        adapter.run(&case).unwrap();
        let error = adapter.close().unwrap_err();
        assert!(error.to_string().contains("shutdown timed out"));
        assert!(started.elapsed() < Duration::from_secs(3));
        assert!(adapter.child.try_wait().unwrap().is_some());
    }

    #[cfg(unix)]
    #[test]
    fn partial_response_line_fails_transport_without_blocking() {
        let command = vec![
            "sh".into(),
            "-c".into(),
            "printf '{\\\"load\\\":'; exit 0".into(),
        ];
        let case = decode_case(r#"{"v":1,"id":"partial","rules":"","transactions":[{}]}"#).unwrap();
        let started = Instant::now();
        let mut adapter = Adapter::start(&command).unwrap();
        assert!(adapter.run(&case).is_err());
        assert!(started.elapsed() < Duration::from_secs(3));
    }
    #[test]
    fn only_v1_and_metadata_id_are_required() {
        assert!(decode_case(r#"{"v":1,"id":"same","rules":"","transactions":[]}"#).is_ok());
        assert!(decode_case(r#"{"v":2,"id":"x","rules":"","transactions":[]}"#).is_err());
    }
    #[test]
    fn rejects_invalid_rule_bytes_and_non_object_transactions() {
        assert!(decode_case(r#"{"v":1,"id":"x","rules":[256],"transactions":[]}"#).is_err());
        assert!(decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[null]}"#).is_err());
    }
    #[test]
    fn rejects_malformed_transport_fields_instead_of_defaulting_them() {
        for transaction in [
            json!({"wait_ms":-1}),
            json!({"status":"200"}),
            json!({"method":[256]}),
            json!({"request_body":"body"}),
            json!({"request_headers":[["x"]]}),
            json!({"response_headers":[["x",null]]}),
        ] {
            let input = json!({"v":1,"id":"invalid-field","rules":"","transactions":[transaction]});
            assert!(decode_case(&input.to_string()).is_err(), "accepted {input}");
        }
        let valid = json!({"v":1,"id":"bytes","rules":"","transactions":[{
            "client_ip":[49,50,55,46,48,46,48,46,49],"request_headers":[[[88],[121]]],"request_body":[[],[0,255]]
        }]});
        assert!(decode_case(&valid.to_string()).is_ok());
    }
    #[test]
    fn reducer_preserves_same_predicate_and_order() {
        let input = vec![
            json!("noise"),
            json!("keep-a"),
            json!("noise"),
            json!("keep-b"),
        ];
        let result = reduce_array(&input, |xs| {
            xs.iter().any(|x| x == "keep-a") && xs.iter().any(|x| x == "keep-b")
        });
        assert_eq!(result, vec![json!("keep-a"), json!("keep-b")]);
    }

    #[test]
    fn discrepancy_signature_anchors_values_not_only_location() {
        let original = discrepancy_signature(
            &json!({"load":"accept","reason":"","transactions":[]}),
            &json!({"load":"reject","reason":"","transactions":[]}),
        );
        let replacement = discrepancy_signature(
            &json!({"load":"reject","reason":"bad","transactions":[]}),
            &json!({"load":"accept","reason":"","transactions":[]}),
        );
        assert_ne!(original, replacement);
    }

    #[test]
    fn signature_context_uses_the_phase_that_contains_the_mismatch() {
        let probe_actual = json!({"load":"accept","reason":"","transactions":[{
            "phases":[{"phase":"RequestBody","result":"ok","probes":[
                {"name":"TX:x","available":true,"value":[120]}]}],"logs":[]
        }]});
        let probe_reference = json!({"load":"accept","reason":"","transactions":[{
            "returns":[1],"logs":[],"probes":[{"phase":"RequestBody","values":[
                {"name":"TX:x","available":true,"value":"y"}]}]
        }]});
        let signature = discrepancy_signature(&probe_actual, &probe_reference).unwrap();
        assert!(signature.contains("context={\"phase\":\"RequestBody\""));
    }

    #[test]
    fn signature_identifies_phase_probe_and_rule_log_difference_classes() {
        let phase = discrepancy_signature(
            &json!({"load":"accept","reason":"","transactions":[{"phases":[{"phase":"RequestHeaders","probes":[{"name":"TX:x","value":"a"}]}]}]}),
            &json!({"load":"accept","reason":"","transactions":[{"phases":[{"phase":"RequestHeaders","probes":[{"name":"TX:x","value":"b"}]}]}]}),
        ).unwrap();
        assert!(phase.contains("/probes/0/value"));
        assert!(phase.contains("class="));
        let rule = discrepancy_signature(
            &json!({"load":"accept","reason":"","transactions":[{"logs":[{"rule":"100","message":"a"}]}]}),
            &json!({"load":"accept","reason":"","transactions":[{"logs":[{"rule":"100","message":"b"}]}]}),
        ).unwrap();
        assert!(rule.contains("/logs/0/message"));
        assert!(rule.contains("class="));
        assert!(rule.contains("context={\"phase\":null,\"rule\":\"100\"}"));
        assert_ne!(phase, rule);
    }

    #[test]
    fn projects_reference_log_message_without_transaction_id_chatter() {
        let reference = json!({"load":"accept","reason":"","transactions":[{"logs":[{"rule_id":7,"message":"ModSecurity: Warning [id \"7\"] [msg \"blocked\"] [unique_id \"tx-a\"]"}]}]});
        let reference_again = json!({"load":"accept","reason":"","transactions":[{"logs":[{"rule_id":7,"message":"ModSecurity: Warning [id \"7\"] [msg \"blocked\"] [unique_id \"tx-b\"]"}]}]});
        assert_eq!(
            comparable_view(&reference),
            comparable_view(&reference_again)
        );
        let changed = json!({"load":"accept","reason":"","transactions":[{"logs":[{"rule_id":7,"message":"ModSecurity: Warning [id \"7\"] [msg \"denied\"] [unique_id \"tx-b\"]"}]}]});
        assert_ne!(comparable_view(&reference), comparable_view(&changed));
    }

    #[test]
    fn audit_schema_projection_compares_equivalent_candidate_and_reference_records() {
        let candidate = json!({"audit":{"transaction":{
            "client_ip":"127.0.0.1", "client_port":12345, "host_ip":"127.0.0.1",
            "host_port":80, "is_interrupted":false,
            "request":{"method":"GET","http_version":"1.1","uri":"/"},
            "response":{"http_code":200}
        }}});
        let reference = json!({"audit":"{\"transaction\":{\"client_ip\":\"127.0.0.1\",\"client_port\":12345,\"host_ip\":\"127.0.0.1\",\"host_port\":80,\"is_interrupted\":false,\"request\":{\"method\":\"GET\",\"http_version\":\"1.1\",\"uri\":\"/\"},\"response\":{\"http_code\":200}}}"});
        assert_eq!(
            semantic_audit(&candidate).unwrap(),
            semantic_audit(&reference).unwrap()
        );
        let changed = json!({"audit":{"transaction":{"client_ip":"192.0.2.1"}}});
        assert_ne!(
            semantic_audit(&candidate).unwrap(),
            semantic_audit(&changed).unwrap()
        );
    }

    #[test]
    fn native_candidate_audit_projects_shared_http_metadata() {
        let native = "-----A--\n[01/Jan/2000:00:00:00 +0000] slate-tx 192.0.2.1 42 198.51.100.2 8080\n-----B--\nGET /blocked HTTP/1.1\n\n-----F--\nHTTP/1.1 403\n-----Z--\n";
        let candidate = json!({"audit":{"raw_bytes":native.bytes().collect::<Vec<_>>()}});
        let reference = json!({"audit":"{\"transaction\":{\"client_ip\":\"192.0.2.1\",\"client_port\":42,\"host_ip\":\"198.51.100.2\",\"host_port\":8080,\"request\":{\"method\":\"GET\",\"uri\":\"/blocked\",\"http_version\":\"1.1\"},\"response\":{\"http_code\":403}}}"});
        assert_eq!(
            semantic_audit(&candidate).unwrap(),
            semantic_audit(&reference).unwrap()
        );
        let changed = json!({"audit":"{\"transaction\":{\"client_ip\":\"192.0.2.1\",\"client_port\":42,\"host_ip\":\"198.51.100.2\",\"host_port\":8080,\"request\":{\"method\":\"GET\",\"uri\":\"/other\",\"http_version\":\"1.1\"},\"response\":{\"http_code\":403}}}"});
        assert_ne!(
            semantic_audit(&candidate).unwrap(),
            semantic_audit(&changed).unwrap()
        );
    }

    #[test]
    fn audit_decode_rejects_malformed_bytes_json_and_missing_transaction() {
        for audit in [
            json!({"raw_bytes":[256]}),
            json!({"raw_bytes":[255]}),
            json!("{"),
            json!("{\"other\":{}}"),
            Value::Null,
        ] {
            assert!(semantic_audit(&json!({"audit":audit})).is_err());
        }
        let valid = json!({"audit":{"raw_bytes":b"{\"transaction\":{}}".to_vec()}});
        assert_eq!(semantic_audit(&valid).unwrap(), json!({}));
    }

    #[test]
    fn unavailable_audit_is_incomplete_not_a_false_difference() {
        let candidate = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{
            "phases":[{"result":"ok"}],"logs":[],"audit":null,"intervention":null
        }]});
        let reference = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{
            "returns":[1],"logs":[],
            "audit":"{\"transaction\":{\"client_ip\":\"127.0.0.1\"}}"
        }]});
        assert!(differs(&candidate, &reference));
        assert!(discrepancy_signature(&candidate, &reference).is_some());
        let changed = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{
            "returns":[1],"logs":[],
            "audit":"{\"transaction\":{\"client_ip\":\"192.0.2.1\"}}"
        }]});
        // An actual candidate audit record remains compared, not discarded.
        let mut available_candidate = candidate;
        available_candidate["transactions"][0]["audit"] =
            json!("{\"transaction\":{\"client_ip\":\"127.0.0.1\"}}");
        assert!(differs(&available_candidate, &changed));
    }

    #[test]
    fn audit_enablement_mismatch_is_observable_even_with_identical_http_status() {
        let enabled = json!({"load":"accept","reason":"","audit_enabled":true,
            "transactions":[{"status":403,"intervention":{"type":"deny","status":403},
                "phases":[{"result":"ok"}],"logs":[],"audit":{"transaction":{"is_interrupted":true}}}]});
        let disabled = json!({"load":"accept","reason":"","audit_enabled":false,
            "transactions":[{"status":403,"intervention":{"type":"deny","status":403},
                "phases":[{"result":"ok"}],"logs":[],"audit":null}]});
        assert!(differs(&enabled, &disabled));
        assert_eq!(
            discrepancy_signature(&enabled, &disabled).as_deref(),
            Some("class=/audit_enabled\u{1f}true\u{1f}false")
        );
        // When auditing is disabled on both sides, unsolicited audit payloads
        // are not treated as audit observations.
        let mut disabled_with_payload = disabled.clone();
        disabled_with_payload["transactions"][0]["audit"] =
            json!({"transaction":{"is_interrupted":true}});
        assert!(!differs(&disabled, &disabled_with_payload));
    }

    #[test]
    fn rejects_enabled_audit_that_is_missing_or_only_reports_null_error() {
        let tx = json!({"transaction_id":"slate-tx-0","phases":[{"phase":"Connection","result":"ok","probes":[]}],"logs":[],"intervention":null,"audit":null,"audit_error":null});
        for extra in [
            json!({}),
            json!({"audit":null}),
            json!({"audit":null,"audit_error":null}),
        ] {
            let mut observation = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[tx.clone()]});
            if let Some(fields) = extra.as_object() {
                for (key, value) in fields {
                    observation["transactions"][0][key] = value.clone();
                }
            }
            assert!(
                validate_observation(
                    &observation,
                    &decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[{}]}"#).unwrap()
                )
                .is_err()
            );
        }
        let mut valid_error = json!({"load":"accept","reason":"","phase_schema":2,"audit_enabled":true,"transactions":[tx]});
        valid_error["transactions"][0]["audit_error"] = json!("renderer unavailable");
        assert!(
            validate_observation(
                &valid_error,
                &decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[{}]}"#).unwrap()
            )
            .is_ok()
        );
    }

    #[test]
    fn audit_error_remains_semantically_visible() {
        let base = json!({"load":"accept","reason":"","audit_enabled":true,"transactions":[{"audit":null,"audit_error":"missing","phases":[],"logs":[],"intervention":null}]});
        let mut other = base.clone();
        other["transactions"][0]["audit_error"] = json!("other error");
        assert_ne!(comparable_view(&base), comparable_view(&other));
    }

    #[test]
    fn intervention_signature_preserves_disruptive_status_pause_and_byte_url() {
        let base = json!({"load":"accept","reason":"","transactions":[{
            "logs":[],"phases":[],"intervention":{"type":"redirect","status":302,
                "disruptive":true,"pause":false,"url":[47,120]}
        }]});
        for (field, changed) in [
            ("disruptive", json!(false)),
            ("status", json!(307)),
            ("pause", json!(true)),
            ("url", json!([47, 121])),
        ] {
            let mut other = base.clone();
            other["transactions"][0]["intervention"][field] = changed;
            assert!(differs(&base, &other), "intervention {field} was erased");
            assert!(discrepancy_signature(&base, &other).is_some());
        }
    }

    #[test]
    fn callback_audit_rule_association_and_metadata_are_semantic() {
        let base = json!({"load":"accept","reason":"","transactions":[{
            "logs":[{"rule_id":701,"message":"blocked","phase":1,"disruptive":true}],
            "phases":[],"intervention":null
        }]});
        for (field, changed) in [
            ("rule_id", json!(702)),
            ("message", json!("different")),
            ("phase", json!(2)),
            ("disruptive", json!(false)),
        ] {
            let mut other = base.clone();
            other["transactions"][0]["logs"][0][field] = changed;
            assert!(differs(&base, &other), "callback/audit {field} was erased");
        }
    }

    #[test]
    fn transaction_minimizer_never_erases_last_transaction() {
        let case = decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[{},{}]}"#).unwrap();
        let mut a = Adapter::start(&["/bin/cat".to_owned()]).unwrap();
        let mut r = Adapter::start(&["/bin/cat".to_owned()]).unwrap();
        // Different output that is independent of the supplied stream used
        // to trigger a false zero-transaction reduction in earlier versions.
        let reduced = minimize_transactions(&case, "/", &mut a, &mut r);
        assert!(!reduced.is_empty());
        let _ = a.close();
        let _ = r.close();
    }

    #[test]
    fn silent_adapter_times_out_and_is_reaped() {
        let mut adapter =
            Adapter::start(&["/bin/sh".into(), "-c".into(), "sleep 30".into()]).unwrap();
        let case = decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[]}"#).unwrap();
        let error = adapter.run(&case).unwrap_err().to_string();
        assert!(error.contains("adapter failure") && error.contains("timed out"));
        assert!(adapter.child.try_wait().unwrap().is_some());
    }

    #[test]
    fn partial_response_times_out_and_cannot_poison_following_request() {
        let mut adapter = Adapter::start(&[
            "/bin/sh".into(),
            "-c".into(),
            "read request; printf '{'; sleep 30".into(),
        ])
        .unwrap();
        let case = decode_case(r#"{"v":1,"id":"x","rules":"","transactions":[]}"#).unwrap();
        let error = adapter.run(&case).unwrap_err().to_string();
        assert!(error.contains("adapter failure") && error.contains("timed out"));
        assert!(adapter.child.try_wait().unwrap().is_some());
        assert!(adapter.run(&case).is_err());
    }

    #[test]
    fn stale_dispatch_rejection_with_valid_cardinality_fails_closed() {
        let script = r#"import json,sys
cached=None
for line in sys.stdin:
 e=json.loads(line); case=e['case']
 if cached is None: cached=e['dispatch_id']
 # Both responses are valid rejection observations with identical cardinality.
 out={'dispatch_id':cached,'load':'reject','reason':'synthetic rejection','phase_schema':2,'audit_enabled':False,'transactions':[]}
 print(json.dumps(out),flush=True)
"#;
        let mut adapter = Adapter::start(&["python3".into(), "-c".into(), script.into()]).unwrap();
        let accepted =
            decode_case(r#"{"v":1,"id":"dispatch-a","rules":"bad","transactions":[]}"#).unwrap();
        let rejected =
            decode_case(r#"{"v":1,"id":"dispatch-b","rules":"bad","transactions":[]}"#).unwrap();
        assert!(adapter.run(&accepted).is_ok());
        let error = adapter.run(&rejected).unwrap_err().to_string();
        assert!(
            error.contains("stale or mismatched dispatch response"),
            "{error}"
        );
        assert!(adapter.child.try_wait().unwrap().is_some());
    }
}
