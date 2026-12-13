//! Canonicalize v1 case records for downstream, independent verdict accounting.
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

struct StrictValue;

impl<'de> DeserializeSeed<'de> for StrictValue {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(ValueVisitor)
    }
}

struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON value without duplicate object keys")
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_owned()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = seq.next_element_seed(StrictValue)? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut values = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if values.contains_key(&key) {
                return Err(de::Error::custom(format!("duplicate object key {key:?}")));
            }
            let value = map.next_value_seed(StrictValue)?;
            values.insert(key, value);
        }
        Ok(Value::Object(values))
    }
}

fn parse_strict(input: &str) -> Result<Value, serde_json::Error> {
    let mut deserializer = serde_json::Deserializer::from_str(input);
    let value = StrictValue.deserialize(&mut deserializer)?;
    deserializer.end()?;
    Ok(value)
}

fn bytes(value: &Value, label: &str) -> Result<Vec<u8>, String> {
    match value {
        Value::String(s) => Ok(s.as_bytes().to_vec()),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, x)| {
                x.as_u64()
                    .filter(|n| *n <= 255)
                    .map(|n| n as u8)
                    .ok_or_else(|| format!("{label}[{i}] must be a u8"))
            })
            .collect(),
        _ => Err(format!("{label} must be a UTF-8 string or byte array")),
    }
}

fn canonical_bytes(value: &Value) -> Result<Value, String> {
    let b = bytes(value, "byte field")?;
    Ok(Value::Array(b.into_iter().map(Value::from).collect()))
}

fn canonical(v: &Value, top_level: bool) -> Value {
    match v {
        Value::Object(m) => {
            let mut sorted = Map::new();
            for (key, value) in m {
                if top_level && key == "id" {
                    continue;
                }
                sorted.insert(key.clone(), canonical(value, false));
            }
            Value::Object(sorted)
        }
        Value::Array(a) => Value::Array(a.iter().map(|v| canonical(v, false)).collect()),
        other => other.clone(),
    }
}

fn canonical_case(v: &Value) -> Result<Value, String> {
    let obj = v.as_object().ok_or("case must be an object")?;
    for key in obj.keys() {
        if !["v", "id", "rules", "transactions", "probes"].contains(&key.as_str()) {
            return Err(format!("unknown case field {key}"));
        }
    }
    if obj.get("v") != Some(&Value::from(1)) {
        return Err("v must be integer 1".into());
    }
    if obj.get("id").is_some_and(|x| !x.is_string()) {
        return Err("id must be a string".into());
    }
    if let Some(probes) = obj.get("probes") {
        let probes = probes.as_array().ok_or("probes must be an array")?;
        if probes.iter().any(|probe| !probe.is_string()) {
            return Err("each probe must be a string".into());
        }
    }
    let rules = obj.get("rules").ok_or("rules is required")?;
    let rules = canonical_bytes(rules).map_err(|e| format!("rules: {e}"))?;
    let txs = obj
        .get("transactions")
        .and_then(Value::as_array)
        .ok_or("transactions must be an array")?;
    let mut out = Map::new();
    for (key, value) in obj {
        if key == "id" || key == "rules" {
            continue;
        }
        out.insert(key.clone(), canonical(value, false));
    }
    out.insert("rules".into(), rules);
    out.insert(
        "transactions".into(),
        Value::Array(txs.iter().map(canonical_tx).collect::<Result<_, _>>()?),
    );
    Ok(Value::Object(out))
}

fn canonical_tx(tx: &Value) -> Result<Value, String> {
    let obj = tx.as_object().ok_or("transaction must be an object")?;
    let mut out = Map::new();
    let defaults = [
        ("client_ip", "127.0.0.1"),
        ("server_ip", "127.0.0.1"),
        ("method", "GET"),
        ("uri", "/"),
        ("version", "1.1"),
        ("protocol", "HTTP/1.1"),
    ];
    for (key, val) in defaults {
        out.insert(
            key.into(),
            Value::Array(val.bytes().map(Value::from).collect()),
        );
    }
    for (key, val) in [
        ("client_port", 12345),
        ("server_port", 80),
        ("status", 200),
        ("wait_ms", 0),
    ] {
        out.insert(key.into(), Value::from(val));
    }
    out.insert("request_headers".into(), Value::Array(vec![]));
    out.insert("response_headers".into(), Value::Array(vec![]));
    out.insert("request_body".into(), Value::Array(vec![]));
    out.insert("response_body".into(), Value::Array(vec![]));
    for (key, value) in obj {
        match key.as_str() {
            "client_ip" | "server_ip" | "method" | "uri" | "version" | "protocol" => {
                out.insert(
                    key.clone(),
                    canonical_bytes(value).map_err(|e| format!("{key}: {e}"))?,
                );
            }
            "request_body" | "response_body" => {
                let a = value
                    .as_array()
                    .ok_or_else(|| format!("{key} must be an array of byte chunks"))?;
                let converted = a
                    .iter()
                    .map(canonical_bytes)
                    .collect::<Result<Vec<_>, _>>()?;
                out.insert(key.clone(), Value::Array(converted));
            }
            "request_headers" | "response_headers" => {
                let a = value
                    .as_array()
                    .ok_or_else(|| format!("{key} must be an array"))?;
                let mut headers = Vec::new();
                for (i, pair) in a.iter().enumerate() {
                    let p = pair
                        .as_array()
                        .filter(|p| p.len() == 2)
                        .ok_or_else(|| format!("{key}[{i}] must be a two-element pair"))?;
                    headers.push(Value::Array(vec![
                        canonical_bytes(&p[0])?,
                        canonical_bytes(&p[1])?,
                    ]));
                }
                out.insert(key.clone(), Value::Array(headers));
            }
            "client_port" | "server_port" | "status" | "wait_ms" => {
                if value.as_u64().is_none() {
                    return Err(format!("{key} must be a nonnegative integer"));
                }
                out.insert(key.clone(), value.clone());
            }
            _ => return Err(format!("unknown transaction field {key}")),
        }
    }
    Ok(Value::Object(out))
}

fn run() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() == Some("ledger") {
        return run_ledger();
    }
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (line_no, line) in stdin.lock().lines().enumerate() {
        let line = line.map_err(|e| format!("stdin line {}: {e}", line_no + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = parse_strict(&line).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        let value = canonical_case(&value).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        writeln!(out, "{value}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

/// Consume independent batch records and emit a fail-closed distinct-input report.
/// This first implementation keeps identities on disk only through the input stream;
/// the in-memory index is bounded by the number of distinct cases and suited to shards.
fn run_ledger() -> Result<(), String> {
    let stdin = io::stdin();
    // Stream canonical records to a scratch file, then use the platform's
    // external merge-sort. This bounds resident memory independently of the
    // number of cases (sort may use TMPDIR for merge runs).
    let nonce = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    );
    let unsorted = std::env::temp_dir().join(format!("case-ledger-{nonce}.jsonl"));
    let sorted = std::env::temp_dir().join(format!("case-ledger-{nonce}.sorted"));
    let mut input = std::fs::File::create(&unsorted).map_err(|e| e.to_string())?;
    for (line_no, line) in stdin.lock().lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let rec: Value = parse_strict(&line).map_err(|e| format!("line {}: {e}", line_no + 1))?;
        let o = rec
            .as_object()
            .ok_or_else(|| format!("line {}: record must be object", line_no + 1))?;
        for key in o.keys() {
            if ![
                "case",
                "generator",
                "generator_params",
                "seed",
                "shard",
                "input_ref",
                "verdicts",
            ]
            .contains(&key.as_str())
            {
                return Err(format!("line {}: unknown record field {key}", line_no + 1));
            }
        }
        let case = canonical_case(o.get("case").ok_or("record.case is required")?)?;
        let identity = case.to_string();
        let generator = o
            .get("generator")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or("generator required")?;
        let generator_params = o
            .get("generator_params")
            .filter(|value| value.is_object())
            .ok_or("generator_params must be an object")?;
        let seed = o.get("seed").ok_or("seed required")?;
        let input_ref = o
            .get("input_ref")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or("input_ref required")?;
        let verdicts = o
            .get("verdicts")
            .and_then(Value::as_array)
            .ok_or("verdicts must be array")?;
        let mut seen_tools = std::collections::BTreeSet::new();
        for v in verdicts {
            let v = v.as_object().ok_or("verdict must be object")?;
            for key in v.keys() {
                if ![
                    "tool",
                    "applicable",
                    "compared",
                    "complete",
                    "input_ref",
                    "output_ref",
                    "outcome",
                ]
                .contains(&key.as_str())
                {
                    return Err(format!("unknown verdict field {key}"));
                }
            }
            let tool = v
                .get("tool")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .ok_or("verdict.tool required")?;
            if !seen_tools.insert(tool) {
                return Err(format!("duplicate tool verdict {tool}"));
            }
            for field in ["applicable", "compared", "complete"] {
                if !v.get(field).is_some_and(Value::is_boolean) {
                    return Err(format!("verdict.{field} must be boolean"));
                }
            }
            for field in ["input_ref", "output_ref"] {
                if !v
                    .get(field)
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty())
                {
                    return Err(format!("verdict.{field} required"));
                }
            }
            if !v
                .get("outcome")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
            {
                return Err("verdict.outcome must be a nonempty string".into());
            }
        }
        let row = serde_json::json!({"identity":identity,"generator":generator,"generator_params":generator_params,"seed":seed,"shard":o.get("shard"),"input_ref":input_ref,"verdicts":verdicts});
        // Prefix with the complete canonical identity. JSON escaping guarantees
        // the separator cannot occur in the key; sort compares this key only.
        writeln!(input, "{identity}\t{row}").map_err(|e| e.to_string())?;
    }
    drop(input);
    let status = std::process::Command::new("sort")
        .arg("-t")
        .arg("\t")
        .arg("-k1,1")
        .arg(&unsorted)
        .arg("-o")
        .arg(&sorted)
        .status()
        .map_err(|e| format!("cannot run external sort: {e}"))?;
    let _ = std::fs::remove_file(&unsorted);
    if !status.success() {
        let _ = std::fs::remove_file(&sorted);
        return Err("external sort failed".into());
    }
    let mut total = 0u64;
    let mut eligible = 0u64;
    let mut mismatches = 0u64;
    let mut out = io::BufWriter::new(io::stdout().lock());
    // JSONL records keep report memory bounded too: provenance and mismatch
    // details are emitted as soon as each sorted identity group is complete.
    let sorted_file = io::BufReader::new(std::fs::File::open(&sorted).map_err(|e| e.to_string())?);
    let mut current: Option<String> = None;
    let mut outcomes = BTreeMap::<String, String>::new();
    for line in sorted_file.lines() {
        let line = line.map_err(|e| e.to_string())?;
        let (key, json) = line.split_once('\t').ok_or("malformed sorted record")?;
        if current.as_deref().is_some_and(|c| c != key) {
            finish_group(
                current.take().ok_or("missing group key")?,
                &mut outcomes,
                &mut total,
                &mut eligible,
                &mut mismatches,
                &mut out,
            )?;
        }
        current = Some(key.to_owned());
        let row: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        writeln!(out, "{}", serde_json::json!({"type":"provenance","case":key,"generator":row["generator"],"generator_params":row["generator_params"],"seed":row["seed"],"shard":row["shard"],"input_ref":row["input_ref"],"verdicts":row["verdicts"]})).map_err(|e| e.to_string())?;
        for verdict in row["verdicts"].as_array().into_iter().flatten() {
            if verdict["applicable"] == true
                && verdict["compared"] == true
                && verdict["complete"] == true
            {
                let tool = verdict["tool"]
                    .as_str()
                    .ok_or("validated verdict missing tool")?
                    .to_owned();
                let outcome = verdict["outcome"]
                    .as_str()
                    .ok_or("validated verdict missing outcome")?
                    .to_owned();
                if let Some(old) = outcomes.get(&tool) {
                    if old != &outcome {
                        return Err(format!(
                            "conflicting complete outcomes for tool {tool} on one canonical case"
                        ));
                    }
                } else {
                    outcomes.insert(tool, outcome);
                }
            }
        }
    }
    if let Some(identity) = current {
        finish_group(
            identity,
            &mut outcomes,
            &mut total,
            &mut eligible,
            &mut mismatches,
            &mut out,
        )?;
    }
    let _ = std::fs::remove_file(&sorted);
    let report = serde_json::json!({"type":"summary","schema":"case-ledger-report-v1-jsonl","distinct_inputs":total,"eligible_distinct_inputs":eligible,"mismatch_count":mismatches});
    writeln!(out, "{report}").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn finish_group(
    identity: String,
    outcomes: &mut BTreeMap<String, String>,
    total: &mut u64,
    eligible: &mut u64,
    mismatches: &mut u64,
    out: &mut impl Write,
) -> Result<(), String> {
    *total += 1;
    if outcomes.len() >= 2 {
        *eligible += 1;
    }
    if outcomes
        .values()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        > 1
    {
        *mismatches += 1;
        writeln!(
            out,
            "{}",
            serde_json::json!({"type":"mismatch","case":identity,"outcomes":outcomes})
        )
        .map_err(|e| e.to_string())?;
    }
    outcomes.clear();
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        let _ = writeln!(io::stderr().lock(), "case-ledger: {error}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_and_byte_encodings_do_not_change_case_identity() {
        let a: Value =
            serde_json::from_str(r#"{"v":1,"id":"a","rules":"{}","transactions":[{}]}"#).unwrap();
        let b: Value = serde_json::from_str(
            r#"{"v":1,"id":"b","rules":[123,125],"transactions":[{"method":[71,69,84]}]}"#,
        )
        .unwrap();
        assert_eq!(canonical_case(&a).unwrap(), canonical_case(&b).unwrap());
    }
    #[test]
    fn preserves_transaction_and_header_order_and_chunk_boundaries() {
        let v: Value = serde_json::from_str(r#"{"v":1,"rules":"x","transactions":[{"request_body":["a","b"],"request_headers":[["X","1"],["X","2"]]}]}"#).unwrap();
        let c = canonical_case(&v).unwrap();
        assert_eq!(
            c["transactions"][0]["request_body"],
            serde_json::json!([[97], [98]])
        );
        assert_eq!(
            c["transactions"][0]["request_headers"][1][1],
            serde_json::json!([50])
        );
    }
    #[test]
    fn rejects_bad_bytes_unknown_fields_and_invalid_numbers() {
        assert!(canonical_bytes(&serde_json::json!([256])).is_err());
        assert!(canonical_tx(&serde_json::json!({"surprise":1})).is_err());
        assert!(canonical_tx(&serde_json::json!({"wait_ms":-1})).is_err());
    }

    #[test]
    fn rejects_unknown_case_fields_and_malformed_probes() {
        let unknown = serde_json::json!({"v":1,"rules":"x","transactions":[],"extra":true});
        assert!(
            canonical_case(&unknown)
                .unwrap_err()
                .contains("unknown case field")
        );
        let probes = serde_json::json!({"v":1,"rules":"x","transactions":[],"probes":["ARGS",7]});
        assert!(canonical_case(&probes).unwrap_err().contains("each probe"));
        let probes = serde_json::json!({"v":1,"rules":"x","transactions":[],"probes":{}});
        assert!(
            canonical_case(&probes)
                .unwrap_err()
                .contains("probes must be an array")
        );
        let nested = serde_json::json!({"v":1,"rules":"x","transactions":[{"headers":[]}]});
        assert!(
            canonical_case(&nested)
                .unwrap_err()
                .contains("unknown transaction field")
        );
    }

    #[test]
    fn accounting_counts_only_distinct_cases_with_two_complete_tool_results() {
        let mut total = 0;
        let mut eligible = 0;
        let mut mismatches = 0;
        let mut report = Vec::new();

        // One tool is insufficient, even if the case was actually compared.
        finish_group(
            "case-one".into(),
            &mut BTreeMap::from([("reference".into(), "accept".into())]),
            &mut total,
            &mut eligible,
            &mut mismatches,
            &mut report,
        )
        .unwrap();
        assert_eq!((total, eligible, mismatches), (1, 0, 0));

        // Matching complete verdicts from two tools count once.
        finish_group(
            "case-two".into(),
            &mut BTreeMap::from([
                ("reference".into(), "reject".into()),
                ("candidate".into(), "reject".into()),
            ]),
            &mut total,
            &mut eligible,
            &mut mismatches,
            &mut report,
        )
        .unwrap();
        assert_eq!((total, eligible, mismatches), (2, 1, 0));

        // A complete disagreement remains eligible and emits a mismatch record.
        finish_group(
            "case-three".into(),
            &mut BTreeMap::from([
                ("reference".into(), "accept".into()),
                ("candidate".into(), "reject".into()),
            ]),
            &mut total,
            &mut eligible,
            &mut mismatches,
            &mut report,
        )
        .unwrap();
        assert_eq!((total, eligible, mismatches), (3, 2, 1));
        assert!(
            String::from_utf8(report)
                .unwrap()
                .contains("\"type\":\"mismatch\"")
        );
    }
}
