//! Offline converter and per-implementation assertion checker for CRS FTW regression cases.
use base64::Engine;
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::{Value, json};
use std::fmt;
use std::io::{self, BufRead, Write};
use yaml_rust2::{
    parser::{Event, Parser},
    scanner::TScalarStyle,
};

/// YAML syntax tree whose mappings are vectors, not maps: duplicate keys and
/// their source order survive deserialization.
#[derive(Debug, PartialEq, Clone)]
enum YamlNode {
    Scalar(Value),
    Sequence(Vec<YamlNode>),
    Mapping(Vec<(YamlNode, YamlNode)>),
}
fn scalar(text: String, style: TScalarStyle) -> YamlNode {
    if style != TScalarStyle::Plain {
        return YamlNode::Scalar(json!(text));
    }
    match text.as_str() {
        "" | "~" | "null" | "Null" | "NULL" => YamlNode::Scalar(Value::Null),
        "true" | "True" | "TRUE" => YamlNode::Scalar(json!(true)),
        "false" | "False" | "FALSE" => YamlNode::Scalar(json!(false)),
        _ if text.parse::<i64>().is_ok() => {
            YamlNode::Scalar(json!(text.parse::<i64>().unwrap_or_default()))
        }
        _ if text.parse::<u64>().is_ok() => {
            YamlNode::Scalar(json!(text.parse::<u64>().unwrap_or_default()))
        }
        _ if text.parse::<f64>().is_ok() => {
            YamlNode::Scalar(json!(text.parse::<f64>().unwrap_or_default()))
        }
        _ => YamlNode::Scalar(json!(text)),
    }
}

fn yaml_documents(text: &str) -> Result<Vec<YamlNode>, String> {
    fn node(
        p: &mut Parser<std::str::Chars<'_>>,
        anchors: &mut std::collections::HashMap<usize, YamlNode>,
        first: Option<Event>,
    ) -> Result<YamlNode, String> {
        let event = match first {
            Some(event) => event,
            None => p.next_token().map_err(|e| e.to_string())?.0,
        };
        match event {
            Event::Scalar(s, style, anchor, tag) => {
                if let Some(t) = tag {
                    return Err(format!("unsupported YAML tag {}{}", t.handle, t.suffix));
                }
                let n = scalar(s, style);
                if anchor != 0 {
                    anchors.insert(anchor, n.clone());
                }
                Ok(n)
            }
            Event::Alias(id) => anchors
                .get(&id)
                .cloned()
                .ok_or_else(|| format!("unknown or recursive alias {id}")),
            Event::SequenceStart(id, tag) => {
                if tag.is_some() {
                    return Err("tagged sequence unsupported".into());
                }
                let mut v = Vec::new();
                loop {
                    let (e, _) = p.peek().map_err(|e| e.to_string())?.clone();
                    if e == Event::SequenceEnd {
                        p.next_token().map_err(|e| e.to_string())?;
                        break;
                    }
                    v.push(node(p, anchors, None)?);
                }
                let n = YamlNode::Sequence(v);
                if id != 0 {
                    anchors.insert(id, n.clone());
                }
                Ok(n)
            }
            Event::MappingStart(id, tag) => {
                if tag.is_some() {
                    return Err("tagged mapping unsupported".into());
                }
                let mut v = Vec::new();
                loop {
                    let (e, _) = p.peek().map_err(|e| e.to_string())?.clone();
                    if e == Event::MappingEnd {
                        p.next_token().map_err(|e| e.to_string())?;
                        break;
                    }
                    let k = node(p, anchors, None)?;
                    let val = node(p, anchors, None)?;
                    v.push((k, val));
                }
                let n = YamlNode::Mapping(v);
                if id != 0 {
                    anchors.insert(id, n.clone());
                }
                Ok(n)
            }
            e => Err(format!("unsupported YAML event {e:?}")),
        }
    }
    let mut p = Parser::new_from_str(text);
    let mut docs = Vec::new();
    let mut anchors = std::collections::HashMap::new();
    loop {
        let (e, _) = p.next_token().map_err(|e| e.to_string())?;
        match e {
            Event::StreamStart | Event::DocumentStart => {}
            Event::DocumentEnd => anchors.clear(),
            Event::StreamEnd => break,
            _ => {
                docs.push(node(&mut p, &mut anchors, Some(e))?);
            }
        }
    }
    Ok(docs)
}
impl YamlNode {
    #[cfg(test)]
    fn as_seq(&self) -> Option<&[YamlNode]> {
        if let Self::Sequence(a) = self {
            Some(a)
        } else {
            None
        }
    }
    #[cfg(test)]
    fn get(&self, key: &str) -> Option<&YamlNode> {
        match self {
            Self::Mapping(items) => items.iter().find_map(|(k, v)| match k {
                Self::Scalar(Value::String(s)) if s == key => Some(v),
                _ => None,
            }),
            _ => None,
        }
    }
    fn value(&self) -> Value {
        self.value_for(None)
    }
    // Header maps are protocol lists, not JSON objects: preserve every entry
    // and its source order before projecting the rest of YAML to JSON.
    fn value_for(&self, field: Option<&str>) -> Value {
        match self {
            Self::Scalar(v) => v.clone(),
            Self::Sequence(a) => Value::Array(a.iter().map(|v| v.value_for(None)).collect()),
            Self::Mapping(m) if matches!(field, Some("headers" | "response_headers")) => {
                Value::Array(
                    m.iter()
                        .map(|(k, v)| json!([k.value(), v.value()]))
                        .collect(),
                )
            }
            Self::Mapping(m) => {
                let mut out = serde_json::Map::new();
                for (k, v) in m {
                    if let Self::Scalar(Value::String(k)) = k {
                        out.insert(k.clone(), v.value_for(Some(k)));
                    }
                }
                Value::Object(out)
            }
        }
    }
}

fn bytes(v: &Value) -> Value {
    match v {
        Value::String(s) => json!(s.as_bytes().to_vec()),
        Value::Array(a) => json!(
            a.iter()
                .filter_map(Value::as_u64)
                .filter(|n| *n <= 255)
                .map(|n| n as u8)
                .collect::<Vec<_>>()
        ),
        _ => Value::Null,
    }
}
fn decode_base64(value: &Value, field: &str) -> Result<Option<Vec<u8>>, String> {
    match value {
        Value::Null => Err(format!("{field} must be a base64 string, not null")),
        // Go's encoding/base64 decoder ignores CR and LF, but not other
        // whitespace. Match that behavior without altering decoded octets.
        Value::String(s) => base64::engine::general_purpose::STANDARD
            .decode(s.replace(['\r', '\n'], "").as_bytes())
            .map(Some)
            .map_err(|e| format!("invalid {field} base64: {e}")),
        _ => Err(format!("{field} must be a base64 string")),
    }
}
fn field_bytes(input: &Value, key: &str, fallback: &str) -> Value {
    bytes(input.get(key).unwrap_or(&json!(fallback)))
}
// FTW stores the protocol token as `HTTP/1.1`; the v1 transport field is the
// request-line version token (`1.1`). Preserve the source spelling in raw_test.
fn version_bytes(input: &Value) -> Value {
    let Some(version) = input.get("version") else {
        return bytes(&json!("1.1"));
    };
    match version.as_str().and_then(|s| s.strip_prefix("HTTP/")) {
        Some(token) => bytes(&json!(token)),
        None => bytes(version),
    }
}
// Deserialize YAML mappings as ordered pairs: converting to serde_json::Value
// first loses source order and collapses duplicate keys.
#[derive(Debug)]
struct OrderedPairs(Vec<(String, Value)>);
impl<'de> Deserialize<'de> for OrderedPairs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PairVisitor;
        impl<'de> Visitor<'de> for PairVisitor {
            type Value = OrderedPairs;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a header mapping")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut out = Vec::new();
                while let Some(pair) = map.next_entry::<String, Value>()? {
                    out.push(pair);
                }
                Ok(OrderedPairs(out))
            }
        }
        deserializer.deserialize_map(PairVisitor)
    }
}
fn ordered_pairs(value: Option<&Value>) -> Vec<Value> {
    let Some(value) = value else { return vec![] };
    let parsed: Result<OrderedPairs, _> = serde_json::from_value(value.clone());
    match parsed {
        Ok(pairs) => pairs
            .0
            .into_iter()
            .map(|(k, v)| json!([k.as_bytes(), v.as_str().map(str::as_bytes).unwrap_or(&[])]))
            .collect(),
        Err(_) => value
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|pair| {
                        let pair = pair.as_array()?;
                        Some(json!([bytes(pair.first()?), bytes(pair.get(1)?)]))
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}
fn int(v: &Value, default: u64) -> Value {
    json!(v.as_u64().unwrap_or(default))
}
fn malformed_optional_integer(input: &Value, field: &str) -> bool {
    input
        .get(field)
        .is_some_and(|value| value.as_u64().is_none())
}
type RawRequestParts = (Vec<u8>, Vec<Value>, Vec<u8>);
fn split_raw_request(raw: &[u8]) -> Result<RawRequestParts, String> {
    let boundary = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "encoded_request lacks CRLF header terminator".to_owned())?;
    let head = &raw[..boundary];
    let mut lines = head
        .split(|b| *b == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line));
    let first = lines
        .next()
        .ok_or_else(|| "encoded_request has no request line".to_owned())?
        .to_vec();
    let mut headers = Vec::new();
    for line in lines {
        let colon = line
            .iter()
            .position(|b| *b == b':')
            .ok_or_else(|| "encoded_request has malformed header".to_owned())?;
        let name = &line[..colon];
        let value = line[colon + 1..]
            .strip_prefix(b" ")
            .unwrap_or(&line[colon + 1..]);
        headers.push(json!([name, value]));
    }
    Ok((first, headers, raw[boundary + 4..].to_vec()))
}
fn parse_request_line(line: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let a = line.iter().position(|b| *b == b' ')?;
    let rest = &line[a + 1..];
    let b = rest.iter().position(|c| *c == b' ')?;
    let version = rest[b + 1..].strip_prefix(b"HTTP/")?;
    (!line[..a].is_empty() && !rest[..b].is_empty() && !version.is_empty()).then_some((
        &line[..a],
        &rest[..b],
        version,
    ))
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
        let headers = ordered_pairs(input.get("headers"));
        let (body, body_error) = if let Some(data) = input.get("data") {
            (json!([bytes(data)]), None)
        } else if let Some(encoded_data) = input.get("encoded_data") {
            match decode_base64(encoded_data, "encoded_data") {
                Ok(Some(decoded)) => (json!([decoded]), None),
                Ok(None) => unreachable!("decode_base64 returns Some for every string"),
                Err(error) => (json!([]), Some(error)),
            }
        } else {
            (json!([]), None)
        };
        let response_headers = ordered_pairs(input.get("response_headers"));
        let response_body = input
            .get("response_body")
            .map(bytes)
            .filter(|v| !v.is_null())
            .map(|v| json!([v]))
            .unwrap_or(json!([]));
        let encoded = input.get("encoded_request").map(|v| {
            decode_base64(v, "encoded_request")
                .and_then(|v| v.ok_or_else(|| "encoded_request must not be null".to_owned()))
        });
        let (request_line, raw_headers, raw_body, raw_error) = match encoded {
            None => (None, None, None, None),
            Some(Ok(raw)) => match split_raw_request(&raw) {
                Ok((line, raw_headers, body)) => (Some(line), Some(raw_headers), Some(body), None),
                Err(e) => (None, None, None, Some(e)),
            },
            Some(Err(e)) => (
                None,
                None,
                None,
                Some(format!("invalid encoded_request base64: {e}")),
            ),
        };
        let parsed_line = request_line.as_deref().and_then(parse_request_line);
        let (method, uri, version) = parsed_line
            .map(|(m, u, v)| (json!(m), json!(u), json!(v)))
            .unwrap_or_else(|| {
                if request_line.is_some() || input.get("encoded_request").is_some() {
                    return (Value::Null, Value::Null, Value::Null);
                }
                (
                    field_bytes(input, "method", "GET"),
                    field_bytes(input, "uri", "/"),
                    version_bytes(input),
                )
            });
        let malformed_projection = input.get("encoded_request").is_some()
            && (request_line.is_none() || parsed_line.is_none());
        // Go-FTW v2.3.0 selects NewRawRequest(decoded bytes) whenever
        // encoded_request is non-empty; the separate request fields are ignored.
        // They remain preserved in the sidecar as source metadata.
        let mismatch = false;
        let effective_headers = if request_line.is_some() {
            raw_headers.unwrap_or_default()
        } else {
            headers
        };
        let effective_body = if request_line.is_some() {
            raw_body
                .map(|b| if b.is_empty() { json!([]) } else { json!([b]) })
                .unwrap_or(json!([]))
        } else {
            body
        };
        // Go-FTW postLoadInput defaults autocomplete_headers to true unless
        // explicitly disabled (or inverted by stop_magic).
        let autocomplete = input
            .get("autocomplete_headers")
            .and_then(Value::as_bool)
            .or_else(|| input.get("stop_magic").and_then(Value::as_bool).map(|v| !v))
            .unwrap_or(true);
        let mut effective_headers = effective_headers;
        let mut projection_reasons = Vec::new();
        if let Some(error) = &body_error {
            projection_reasons.push(error.clone());
        }
        if malformed_projection {
            projection_reasons.push(
                raw_error
                    .clone()
                    .unwrap_or_else(|| "encoded_request has malformed request line".to_owned()),
            );
        }
        if mismatch {
            projection_reasons
                .push("encoded_request conflicts with separate request fields".to_owned());
        }
        if autocomplete && request_line.is_none() {
            let mut names: Vec<Vec<u8>> = effective_headers
                .iter()
                .filter_map(|h| {
                    h.as_array()?.first()?.as_array().map(|a| {
                        a.iter()
                            .filter_map(Value::as_u64)
                            .map(|n| n as u8)
                            .collect()
                    })
                })
                .collect();
            let has =
                |name: &[u8], names: &[Vec<u8>]| names.iter().any(|n| n.eq_ignore_ascii_case(name));
            if !has(b"Content-Length", &names)
                && effective_body.as_array().is_some_and(|a| !a.is_empty())
            {
                let body_bytes = &effective_body[0];
                effective_headers.push(json!([
                    b"Content-Length".to_vec(),
                    body_bytes
                        .as_array()
                        .map_or(0, Vec::len)
                        .to_string()
                        .into_bytes()
                ]));
                names.push(b"Content-Length".to_vec());
            }
            if !has(b"Content-Type", &names)
                && effective_body.as_array().is_some_and(|a| !a.is_empty())
            {
                effective_headers.push(json!([
                    b"Content-Type".to_vec(),
                    b"application/x-www-form-urlencoded".to_vec()
                ]));
            }
        }
        let missing_input = !input.is_object();
        let malformed_integer = ["source_port", "port", "status"]
            .into_iter()
            .filter(|field| malformed_optional_integer(input, field))
            .map(|field| format!("{field} must be a non-negative integer no greater than u64::MAX"))
            .collect::<Vec<_>>();
        projection_reasons.extend(malformed_integer.iter().cloned());
        txs.push(json!({
            "client_ip":field_bytes(input,"source_addr","127.0.0.1"), "client_port":int(&input.get("source_port").cloned().unwrap_or(Value::Null),12345),
            "server_ip":field_bytes(input,"dest_addr","localhost"), "server_port":int(&input.get("port").cloned().unwrap_or(Value::Null),80),
            "method":method, "uri":uri, "version":version,
            "request_headers":effective_headers,"request_body":effective_body,"status":int(&input.get("status").cloned().unwrap_or(Value::Null),200),
            "protocol":field_bytes(input,"protocol","http"),"response_headers":response_headers,"response_body":response_body,"wait_ms":0
        }));
        let output = stage.get("output").unwrap_or(&Value::Null);
        let log = output.get("log").unwrap_or(&Value::Null);
        // Keep the complete unmodified expectation. FTW has multiple assertion
        // dialects; unsupported keys must remain visible to the checker as pending.
        if missing_input {
            projection_reasons.push("stage.input is missing or is not a mapping".to_owned());
        }
        let test_identity = test
            .get("test_id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                test.get("test_id")
                    .map(Value::to_string)
                    .unwrap_or_else(|| "?".to_owned())
            });
        expects.push(json!({"stage":i,"stage_id":format!("{}#{}:input", test_identity, i),"assertion_id":format!("{}#{}:output", test_identity, i),"source_order":i,"raw_input":stage.get("input"),"log":log,"intercepted":output.get("intercepted"),"status":output.get("status"),"raw_output":output,"projection_status":if missing_input||malformed_projection||mismatch||body_error.is_some()||!malformed_integer.is_empty(){"pending"}else{"representable"},"projection_reason":if projection_reasons.is_empty(){Value::Null}else{json!(projection_reasons)}}));
    }
    json!({"case_id":format!("{}#{}",path,test.get("test_id").unwrap_or(&json!("?"))),"file":path,"raw_test":test,"transactions":txs,"assertions":expects,"rule_id":doc.get("rule_id").cloned()})
}
fn auxiliary_metadata(case_id: &Value, test: &Value) -> Vec<Value> {
    test.get("stages").and_then(Value::as_array).map(|stages| stages.iter().enumerate().map(|(index, stage)| {
        let input = stage.get("input").unwrap_or(&Value::Null);
        let decoded = input.get("encoded_request").and_then(|v| decode_base64(v, "encoded_request").ok().flatten());
        let decoded_body = input.get("encoded_data").and_then(|v| decode_base64(v, "encoded_data").ok().flatten());
        let projection = parse_case(&Value::Null, "", &json!({"stages":[stage]}));
        let projected_transaction = projection.get("transactions").and_then(Value::as_array).and_then(|v| v.first()).cloned();
        let retry_once = stage.get("output").and_then(|o| o.get("retry_once")).cloned();
        json!({"stage_id":format!("{}#{}:input", case_id.as_str().unwrap_or("?"), index), "source_fields":input,
            "decoded_encoded_request_base64":decoded.map(|b| base64::engine::general_purpose::STANDARD.encode(b)),
            "decoded_encoded_data_base64":decoded_body.map(|b| base64::engine::general_purpose::STANDARD.encode(b)),
            "projected_transaction":projected_transaction,
            "stage_output":{"retry_once":retry_once,"retry_attempt_projection":"not inferred from adjacent stages; raw stage output retained"},
            "mapping":{"target":"v1 T","wire_octets":"unchanged in parsed byte fields","provenance":"adapter mapping; FTW host semantics unverified"}})
    }).collect()).unwrap_or_default()
}
fn convert(root: &str, crs: &str) -> Result<(), String> {
    let mut paths = vec![];
    fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) -> io::Result<()> {
        for e in std::fs::read_dir(p)? {
            let p = e?.path();
            if p.is_dir() {
                walk(&p, out)?
            } else if p.extension().is_some_and(|x| x == "yaml" || x == "yml") {
                out.push(p)
            }
        }
        Ok(())
    }
    walk(std::path::Path::new(root), &mut paths).map_err(|e| e.to_string())?;
    paths.sort();
    for p in paths {
        let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
        let rel = p.strip_prefix(root).unwrap_or(&p).display().to_string();
        let rules = format!(
            "Include {crs}/crs-setup.conf.example\nSecAction \"id:900005,\\\n  phase:1,\\\n  nolog,\\\n  pass,\\\n  ctl:ruleEngine=DetectionOnly,\\\n  ctl:ruleRemoveById=910000,\\\n  setvar:tx.blocking_paranoia_level=4,\\\n  setvar:tx.crs_validate_utf8_encoding=1,\\\n  setvar:tx.arg_name_length=100,\\\n  setvar:tx.arg_length=400,\\\n  setvar:tx.total_arg_length=64000,\\\n  setvar:tx.max_num_args=255,\\\n  setvar:tx.max_file_size=64100,\\\n  setvar:tx.combined_file_sizes=65535\"\nInclude {crs}/rules/*.conf\n"
        );
        // FTW permits multiple YAML documents in one scenario file. Visit every
        // document independently so no official test is lost to first-doc parsing.
        let mut docs = 0usize;
        for (doc_index, parsed) in match yaml_documents(&text) {
            Ok(d) => d.into_iter().map(Ok).collect::<Vec<_>>(),
            Err(e) => vec![Err(e)],
        }
        .into_iter()
        .enumerate()
        {
            let source = match parsed {
                Ok(source) => source,
                Err(error) => {
                    eprintln!(
                        "MANIFEST {}",
                        json!({"v":1,"file":rel,"document":doc_index+1,"status":"pending","reason":"YAML root deserialization failed; original fixture retained","error":error.to_string(),"raw_yaml":text})
                    );
                    docs += 1;
                    continue;
                }
            };
            let doc = source.value();
            docs += 1;
            let Some(tests) = doc.get("tests").and_then(Value::as_array) else {
                eprintln!(
                    "MANIFEST {}",
                    json!({"v":1,"file":rel,"document":docs,"status":"pending","reason":"YAML document has no FTW tests array; source preserved verbatim","raw_yaml":text})
                );
                continue;
            };
            for test in tests {
                let mut case = parse_case(&doc, &rel, test);
                // Keep metadata that the v1 transaction schema cannot express
                // outside the transport projection. The raw YAML below remains
                // the byte-for-byte source of truth.
                let auxiliary = auxiliary_metadata(&case["case_id"], test);
                case["auxiliary_metadata"] = json!(auxiliary);
                println!(
                    "{}",
                    json!({"v":1,"id":case["case_id"],"rules":rules,"transactions":case["transactions"],"probes":[]})
                );
                eprintln!(
                    "MANIFEST {}",
                    json!({"v":1,"case":case,"auxiliary_metadata":auxiliary,"raw_yaml":text})
                );
            }
        }
        if docs == 0 {
            eprintln!(
                "MANIFEST {}",
                json!({"v":1,"file":rel,"status":"pending","reason":"empty YAML file","raw_yaml":text})
            );
        }
    }
    Ok(())
}

fn contains_expectation(expected: &Value, observed: &Value) -> bool {
    match expected {
        Value::Object(e) => e
            .iter()
            .all(|(k, v)| observed.get(k).is_some_and(|o| contains_expectation(v, o))),
        Value::Array(e) => e
            .iter()
            .all(|v| observed.as_array().is_some_and(|a| a.contains(v))),
        Value::String(s) => observed.as_str().is_some_and(|o| o.contains(s)),
        _ => expected == observed,
    }
}
// FTW metadata assertions describe a single matching audit event. Matching the
// value against the whole event list loses scalar and nested field semantics.
fn event_field_matches(expected: &Value, logs: &Value, key: &str) -> bool {
    logs.as_array().is_some_and(|events| {
        events.iter().any(|event| {
            event
                .get(key)
                .is_some_and(|observed| contains_expectation(expected, observed))
        })
    })
}
fn regex_assertion(spec: &Value, text: Option<&str>, positive: bool) -> Option<bool> {
    let pattern = spec.as_str()?;
    let text = text?;
    Some((regex::Regex::new(pattern).ok()?).is_match(text) == positive)
}
fn error_observation(value: &Value) -> Option<bool> {
    let value = value.get("error")?;
    Some(match value {
        Value::Bool(b) => *b,
        Value::Null => false,
        Value::String(s) => !s.is_empty(),
        _ => true,
    })
}

fn log_assertion_passes(spec: &Value, actual: &Value) -> bool {
    let logs = actual.get("logs").and_then(Value::as_array);
    let ids = logs.map(|events| {
        events
            .iter()
            .filter_map(|e| e.get("id").or_else(|| e.get("rule_id")).cloned())
            .collect::<Vec<_>>()
    });
    spec.get("expect_ids")
        .and_then(Value::as_array)
        .is_none_or(|want| {
            ids.as_ref()
                .is_some_and(|got| want.iter().all(|id| got.contains(id)))
        })
        && spec
            .get("expect_id")
            .is_none_or(|want| ids.as_ref().is_some_and(|got| got.contains(want)))
        && spec
            .get("no_expect_ids")
            .and_then(Value::as_array)
            .is_none_or(|want| {
                ids.as_ref()
                    .is_some_and(|got| want.iter().all(|id| !got.contains(id)))
            })
        && [
            "msg", "data", "severity", "accuracy", "ver", "rev", "maturity", "tags",
        ]
        .iter()
        .all(|key| {
            spec.get(*key).is_none_or(|want| {
                actual
                    .get("logs")
                    .is_some_and(|logs| event_field_matches(want, logs, key))
            })
        })
        && ["match_regex", "no_match_regex"].iter().all(|key| {
            spec.get(*key).is_none_or(|pattern| {
                regex_assertion(
                    pattern,
                    actual.get("log_text").and_then(Value::as_str),
                    *key == "match_regex",
                ) == Some(true)
            })
        })
}
fn check(expected: &Value, observed: &Value) -> Value {
    let mut assertions = vec![];
    let stages = expected
        .get("assertions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if stages.is_empty() {
        return json!({"v":1,"status":"pending","assertions":[{"status":"pending","reason":"source assertion stages are absent or empty; no assertion may be inferred as passing"}]});
    }
    let mut expected_ids = std::collections::HashSet::new();
    let mut duplicate_expected = false;
    for stage in &stages {
        for key in ["stage_id", "assertion_id"] {
            if let Some(id) = stage.get(key).and_then(Value::as_str)
                && !expected_ids.insert((key, id))
            {
                duplicate_expected = true;
            }
        }
    }
    let observed_transactions = observed
        .get("transactions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut observed_ids = std::collections::HashSet::new();
    let duplicate_observations = observed_transactions
        .iter()
        .filter_map(|v| v.get("stage_id").and_then(Value::as_str))
        .any(|id| !observed_ids.insert(id));
    let retry_transactions = observed
        .get("retry")
        .and_then(|v| v.get("transactions"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut retry_ids = std::collections::HashSet::new();
    let duplicate_retries = retry_transactions
        .iter()
        .filter_map(|v| v.get("stage_id").and_then(Value::as_str))
        .any(|id| !retry_ids.insert(id));
    for (index, stage) in stages.iter().enumerate() {
        let wanted = stage.get("raw_output").unwrap_or(&Value::Null);
        if wanted.is_null() {
            assertions.push(
                json!({"stage":index,"stage_id":stage.get("stage_id"),"assertion_id":stage.get("assertion_id"),"status":"pending","reason":"no source output assertions"}),
            );
            continue;
        }
        let actual = observed
            .get("transactions")
            .and_then(Value::as_array)
            .and_then(|a| a.get(index))
            .unwrap_or(&Value::Null);
        // Position alone is not identity: require the stable projected stage ID.
        let expected_identity = stage.get("stage_id").and_then(Value::as_str);
        let observed_identity = actual.get("stage_id").and_then(Value::as_str);
        let identity_matches =
            expected_identity.is_some() && expected_identity == observed_identity;
        let log_text = actual.get("log_text").and_then(Value::as_str);
        let log_ok = wanted.get("log").is_none_or(|spec| {
            let ids = actual.get("logs").and_then(Value::as_array).map(|logs| {
                logs.iter()
                    .filter_map(|v| v.get("id").or_else(|| v.get("rule_id")).cloned())
                    .collect::<Vec<_>>()
            });
            let Some(ids) = ids else { return false };
            let want_ids = spec
                .get("expect_ids")
                .and_then(Value::as_array)
                .cloned()
                .or_else(|| spec.get("expect_id").map(|v| vec![v.clone()]));
            want_ids.is_none_or(|want| want.iter().all(|id| ids.contains(id)))
                && spec
                    .get("no_expect_ids")
                    .and_then(Value::as_array)
                    .is_none_or(|want| want.iter().all(|id| !ids.contains(id)))
                && [
                    "msg", "data", "severity", "accuracy", "ver", "rev", "maturity", "tags",
                ]
                .iter()
                .all(|k| {
                    spec.get(k).is_none_or(|v| {
                        actual
                            .get("logs")
                            .is_some_and(|logs| event_field_matches(v, logs, k))
                    })
                })
                && spec
                    .get("match_regex")
                    .is_none_or(|v| regex_assertion(v, log_text, true).unwrap_or(false))
                && spec
                    .get("no_match_regex")
                    .is_none_or(|v| regex_assertion(v, log_text, false).unwrap_or(false))
        });
        // FTW regex fields operate on the reference logger's formatted text,
        // which is not equivalent to structured event fields. Keep them
        // pending until the caller supplies that exact observation.
        let log_has_unimplemented = wanted
            .get("log")
            .and_then(Value::as_object)
            .is_some_and(|m| {
                m.keys()
                    .any(|k| ["match_regex", "no_match_regex"].contains(&k.as_str()))
            });
        let known_log = wanted
            .get("log")
            .and_then(Value::as_object)
            .is_none_or(|m| {
                m.keys().all(|k| {
                    [
                        "expect_id",
                        "expect_ids",
                        "no_expect_ids",
                        "match_regex",
                        "no_match_regex",
                        "msg",
                        "data",
                        "severity",
                        "accuracy",
                        "ver",
                        "rev",
                        "maturity",
                        "tags",
                    ]
                    .contains(&k.as_str())
                })
            });
        let known_output = wanted.as_object().is_some_and(|m| {
            m.keys().all(|k| {
                ["log", "intercepted", "status", "retry_once", "expect_error"].contains(&k.as_str())
            })
        });
        let retry = wanted.get("retry_once").and_then(Value::as_bool) == Some(true);
        let missing_observations = ["status", "intercepted"]
            .iter()
            .any(|k| wanted.get(k).is_some_and(|_| actual.get(k).is_none()));
        let mut pass = identity_matches
            && ["intercepted", "status"].iter().all(|k| {
                wanted
                    .get(k)
                    .is_none_or(|v| actual.get(k).is_some_and(|a| contains_expectation(v, a)))
            })
            && log_ok;
        let expected_error = wanted.get("expect_error").and_then(Value::as_bool);
        let observed_error = error_observation(actual);
        if let Some(expected) = expected_error {
            pass &= observed_error == Some(expected);
        }
        let retry_observation = observed
            .get("retry")
            .and_then(|v| v.get("transactions"))
            .and_then(Value::as_array)
            .and_then(|a| a.get(index));
        let mut retry_pending = retry && !pass && retry_observation.is_none();
        let mut second_result: Option<Value> = None;
        if retry && let Some(second) = retry_observation {
            let retry_identity_matches = expected_identity.is_some()
                && second.get("stage_id").and_then(Value::as_str) == expected_identity;
            if !retry_identity_matches {
                retry_pending = true;
            } else {
                let mut retry_expected = wanted.clone();
                if let Some(fields) = retry_expected.as_object_mut() {
                    fields.remove("retry_once");
                }
                let retry_check = check(
                    &json!({"assertions":[{
                        "stage_id":expected_identity,
                        "assertion_id":stage.get("assertion_id"),
                        "raw_output":retry_expected
                    }]}),
                    &json!({"transactions":[second]}),
                );
                // Keep the first attempt's field provenance, but decide success using
                // the effective (retry) attempt when it is the designated fallback.
                pass = retry_check["status"] == "passed";
                match retry_check["status"].as_str() {
                    Some("passed" | "failed") => second_result = Some(retry_check),
                    _ => retry_pending = true,
                }
            }
        }
        // A result object without a log observation cannot falsify an assertion
        // about logs: treat absent measurements as pending, not as a mismatch.
        let needs_logs = wanted.get("log").is_some_and(|v| !v.is_null());
        let logs_missing = needs_logs && actual.get("logs").and_then(Value::as_array).is_none();
        let state = if !known_output
            || !known_log
            || (log_has_unimplemented
                && (log_text.is_none()
                    || wanted
                        .get("log")
                        .and_then(Value::as_object)
                        .is_some_and(|m| {
                            ["match_regex", "no_match_regex"].iter().any(|key| {
                                m.get(*key)
                                    .is_some_and(|v| regex_assertion(v, log_text, true).is_none())
                            })
                        })))
            || actual.is_null()
            || !identity_matches
            || missing_observations
            || retry_pending
            || (expected_error.is_some() && observed_error.is_none())
            || logs_missing
        {
            "pending"
        } else if !identity_matches {
            "failed"
        } else if pass {
            "passed"
        } else {
            "failed"
        };
        let mut pending_fields = Vec::new();
        if log_has_unimplemented {
            pending_fields.push(
                "log.match_regex/no_match_regex require raw formatted logger text".to_owned(),
            );
        }
        if let Some(output) = wanted.as_object() {
            for key in output.keys().filter(|key| {
                !["log", "intercepted", "status", "retry_once", "expect_error"]
                    .contains(&key.as_str())
            }) {
                pending_fields.push(format!("output.{key} has no checker semantics"));
            }
        }
        if let Some(log) = wanted.get("log").and_then(Value::as_object) {
            for key in log.keys().filter(|key| {
                ![
                    "expect_id",
                    "expect_ids",
                    "no_expect_ids",
                    "match_regex",
                    "no_match_regex",
                    "msg",
                    "data",
                    "severity",
                    "accuracy",
                    "ver",
                    "rev",
                    "maturity",
                    "tags",
                ]
                .contains(&key.as_str())
            }) {
                pending_fields.push(format!("log.{key} has no checker semantics"));
            }
        }
        if missing_observations {
            for key in ["status", "intercepted"]
                .iter()
                .filter(|key| wanted.get(**key).is_some() && actual.get(**key).is_none())
            {
                pending_fields.push(format!("observation.{key} unavailable"));
            }
        }
        if retry_pending {
            pending_fields.push(
                "retry_once requires retry.transactions when the first attempt fails".to_owned(),
            );
        }
        if expected_error.is_some() && observed_error.is_none() {
            pending_fields.push("observation.error unavailable".to_owned());
        }
        // Preserve a distinct outcome for every source assertion field. The
        // aggregate stage status above is convenient, but must not conceal
        // which observation was unavailable or which assertion failed.
        let mut field_results = Vec::new();
        if let Some(fields) = wanted.as_object() {
            for (key, value) in fields {
                let (field_state, evidence) = match key.as_str() {
                    "status" | "intercepted" => match actual.get(key) {
                        None => ("pending", Value::Null),
                        Some(got) => (
                            if contains_expectation(value, got) {
                                "passed"
                            } else {
                                "failed"
                            },
                            got.clone(),
                        ),
                    },
                    "expect_error" => match observed_error {
                        None => ("pending", Value::Null),
                        Some(got) => (
                            if Some(got) == value.as_bool() {
                                "passed"
                            } else {
                                "failed"
                            },
                            actual.get("error").cloned().unwrap_or(Value::Null),
                        ),
                    },
                    "retry_once" => match retry_observation {
                        None if retry && !pass => ("pending", Value::Null),
                        None => ("not_applicable", Value::Null),
                        Some(got) => {
                            let mut retry_expected = wanted.clone();
                            if let Some(fields) = retry_expected.as_object_mut() {
                                fields.remove("retry_once");
                            }
                            let result = check(
                                &json!({"assertions":[{"stage_id":expected_identity,"assertion_id":stage.get("assertion_id"),"raw_output":retry_expected}]}),
                                &json!({"transactions":[got]}),
                            );
                            (
                                if result["status"] == "passed" {
                                    "passed"
                                } else if result["status"] == "failed" {
                                    "failed"
                                } else {
                                    "pending"
                                },
                                got.clone(),
                            )
                        }
                    },
                    "log" => {
                        let result = if actual.get("logs").and_then(Value::as_array).is_none()
                            || !known_log
                            || (log_has_unimplemented && log_text.is_none())
                        {
                            "pending"
                        } else if log_ok {
                            "passed"
                        } else {
                            "failed"
                        };
                        // Log is a container in FTW: retain a separate verdict for
                        // every nested source assertion instead of collapsing a
                        // mixed pass/fail/pending set into one opaque result.
                        let per_assertion = value.as_object().map(|spec| {
                            spec.iter().map(|(assertion, wanted_value)| {
                                let evidence = match assertion.as_str() {
                                    "expect_ids" | "expect_id" | "no_expect_ids" => actual
                                        .get("logs").cloned().unwrap_or(Value::Null),
                                    "match_regex" | "no_match_regex" => actual
                                        .get("log_text").cloned().unwrap_or(Value::Null),
                                    _ => actual.get("logs").cloned().unwrap_or(Value::Null),
                                };
                                let regex_result = if matches!(assertion.as_str(), "match_regex" | "no_match_regex") {
                                    regex_assertion(
                                        wanted_value,
                                        log_text,
                                        assertion == "match_regex",
                                    )
                                } else {
                                    None
                                };
                                let verdict = if evidence.is_null() || !known_log {
                                    "pending"
                                } else if matches!(assertion.as_str(), "match_regex" | "no_match_regex")
                                    && regex_result.is_none()
                                {
                                    // Missing logger text and malformed patterns are not
                                    // evidence of either success or failure.
                                    "pending"
                                } else {
                                    let one = json!({"log":{assertion:wanted_value}});
                                    if log_assertion_passes(&one["log"], actual) {
                                        "passed"
                                    } else if matches!(assertion.as_str(), "match_regex" | "no_match_regex") && log_text.is_none() {
                                        "pending"
                                    } else { "failed" }
                                };
                                json!({"assertion":assertion,"status":verdict,"expected":wanted_value,"observed":evidence})
                            }).collect::<Vec<_>>()
                        }).unwrap_or_default();
                        (
                            result,
                            json!({"events":actual.get("logs").cloned().unwrap_or(Value::Null),"assertions":per_assertion}),
                        )
                    }
                    _ => ("pending", Value::Null),
                };
                field_results.push(
                    json!({"field":key,"status":field_state,"expected":value,"observed":evidence}),
                );
            }
        }
        assertions.push(
            json!({"stage":stage.get("stage").cloned().unwrap_or(json!(index)),"stage_id":stage.get("stage_id").cloned().unwrap_or(Value::Null),"assertion_id":stage.get("assertion_id").cloned().unwrap_or(json!(format!("stage-{index}:output"))),"source_order":stage.get("source_order").cloned().unwrap_or(json!(index)),"status":state,"expected":wanted,"observed":actual,
            "field_results":if let Some(retry_result) = &second_result { retry_result["assertions"][0]["field_results"].clone() } else { json!(field_results) },"primary_field_results":field_results,"retry_observed":second_result.as_ref().map(|r| r["assertions"][0]["observed"].clone()),"pending_fields": pending_fields}),
        );
    }
    let invalid_identity = duplicate_expected
        || duplicate_observations
        || duplicate_retries
        || retry_transactions.len() > stages.len();
    let has_bad_field = assertions.iter().any(|a| {
        a["field_results"].as_array().is_some_and(|fs| {
            fs.iter()
                .any(|f| f["status"] == "pending" || f["status"] == "failed")
        })
    });
    let status = if invalid_identity {
        "pending"
    } else if assertions.iter().any(|a| a["status"] == "failed") {
        "failed"
    } else if assertions.iter().any(|a| a["status"] == "pending") {
        "pending"
    } else {
        "passed"
    };
    let transaction_count = observed
        .get("transactions")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let expected_count = stages.len();
    let expected_stage_ids = stages
        .iter()
        .filter_map(|stage| stage.get("stage_id").and_then(Value::as_str))
        .collect::<std::collections::HashSet<_>>();
    let observed_stage_ids = observed_transactions
        .iter()
        .filter_map(|txn| txn.get("stage_id").and_then(Value::as_str))
        .collect::<std::collections::HashSet<_>>();
    let unmatched_stage_positions = stages
        .iter()
        .enumerate()
        .filter(|(index, stage)| {
            let expected = stage.get("stage_id").and_then(Value::as_str);
            let actual = observed_transactions
                .get(*index)
                .and_then(|txn| txn.get("stage_id"))
                .and_then(Value::as_str);
            expected.is_none() || expected != actual
        })
        .count();
    let missing_stage_ids = expected_stage_ids
        .iter()
        .filter(|id| !observed_stage_ids.contains(**id))
        .count();
    let unknown_stage_ids = observed_transactions
        .iter()
        .filter(|txn| {
            txn.get("stage_id")
                .and_then(Value::as_str)
                .is_some_and(|id| !expected_stage_ids.contains(id))
        })
        .count();
    let observations_without_stage_id = observed_transactions
        .iter()
        .filter(|txn| txn.get("stage_id").and_then(Value::as_str).is_none())
        .count();
    let unmatched_observations = unknown_stage_ids + observations_without_stage_id;
    let accounting = if transaction_count == expected_count {
        "complete"
    } else {
        "pending"
    };
    json!({"v":1,"status":if accounting == "pending" || status == "pending" || (status == "passed" && has_bad_field) {"pending"} else {status},"accounting":{"status":if invalid_identity {"pending"} else {accounting},"expected_stages":expected_count,"observed_transactions":transaction_count,"missing_observations":expected_count.saturating_sub(transaction_count),"surplus_observations":transaction_count.saturating_sub(expected_count),"unmatched_stage_ids":stages.iter().filter_map(|s|s.get("stage_id").and_then(Value::as_str)).filter(|id| !observed_ids.contains(id)).collect::<Vec<_>>(),"missing_stage_id_count":missing_stage_ids,"unknown_stage_ids":observed_transactions.iter().filter_map(|txn|txn.get("stage_id").and_then(Value::as_str)).filter(|id| !expected_stage_ids.contains(id)).collect::<Vec<_>>(),"unknown_stage_id_count":unknown_stage_ids,"observations_without_stage_id":observations_without_stage_id,"unmatched_stage_positions":unmatched_stage_positions,"duplicate_expected_identity":duplicate_expected,"duplicate_observations":duplicate_observations,"duplicate_retries":duplicate_retries,"surplus_retries":retry_transactions.len().saturating_sub(stages.len()),"unmatched_observations":unmatched_observations},"assertions":assertions})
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
        Some("check") => {
            let stdin = io::stdin();
            for line in stdin.lock().lines().map_while(Result::ok) {
                let out = serde_json::from_str::<Value>(&line)
                    .map(|v| {
                        check(
                            v.get("expected").unwrap_or(&Value::Null),
                            v.get("observed").unwrap_or(&Value::Null),
                        )
                    })
                    .unwrap_or_else(|e| json!({"v":1,"status":"invalid","error":e.to_string()}));
                println!("{out}");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_integer_defaults_only_when_absent_and_fails_closed_when_malformed() {
        let make = |value: Option<Value>| {
            let mut input = serde_json::Map::new();
            if let Some(value) = value {
                input.insert("source_port".to_owned(), value);
            }
            let test =
                json!({"test_id":"integer","stages":[{"input":Value::Object(input),"output":{}}]});
            parse_case(&json!({}), "synthetic.yaml", &test)
        };
        let absent = make(None);
        assert_eq!(absent["transactions"][0]["client_port"], 12345);
        assert_eq!(
            absent["assertions"][0]["projection_status"],
            "representable"
        );
        let too_big: Value = serde_json::from_str("18446744073709551616").unwrap();
        for malformed in [json!("123"), Value::Null, json!(-1), too_big] {
            let case = make(Some(malformed));
            assert_eq!(case["transactions"][0]["client_port"], 12345);
            assert_eq!(case["assertions"][0]["projection_status"], "pending");
            assert!(
                case["assertions"][0]["projection_reason"][0]
                    .as_str()
                    .is_some_and(|reason| reason.contains("source_port"))
            );
        }
    }

    // Legacy unit fixtures model valid paired observations. Keep identity explicit
    // without bypassing the production checker; fault tests call `check` directly.
    fn check_valid_pair(expected: &Value, observed: &Value) -> Value {
        let mut expected = expected.clone();
        let mut observed = observed.clone();
        if let Some(stages) = expected.get_mut("assertions").and_then(Value::as_array_mut) {
            let mut txns = observed
                .get_mut("transactions")
                .and_then(Value::as_array_mut);
            for (index, stage) in stages.iter_mut().enumerate() {
                let id = stage
                    .get("assertion_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("synthetic#{index}:output"));
                let stage_id = stage
                    .get("stage_id")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("synthetic#{index}:input"));
                if let Some(object) = stage.as_object_mut() {
                    object.entry("assertion_id").or_insert_with(|| json!(id));
                    object
                        .entry("stage_id")
                        .or_insert_with(|| json!(stage_id.clone()));
                }
                if let Some(actual) = txns
                    .as_mut()
                    .and_then(|v| v.get_mut(index))
                    .and_then(Value::as_object_mut)
                {
                    actual.entry("stage_id").or_insert_with(|| json!(stage_id));
                }
            }
        }
        if let (Some(stage), Some(retry_txn)) = (
            expected
                .get("assertions")
                .and_then(Value::as_array)
                .and_then(|v| v.first()),
            observed
                .get_mut("retry")
                .and_then(|v| v.get_mut("transactions"))
                .and_then(Value::as_array_mut)
                .and_then(|v| v.first_mut()),
        ) {
            let id = stage
                .get("stage_id")
                .cloned()
                .unwrap_or(json!("synthetic#0:input"));
            retry_txn["stage_id"] = id;
        }
        check(&expected, &observed)
    }

    #[test]
    fn multi_stage_groups_preserve_order_identity_and_account_for_every_stage() {
        let source = json!({"test_id":"group-7","stages":[
            {"input":{"headers":[["X-Order","one"],["x-order","two"]],"data":[0,255]},"output":{"status":201}},
            {"input":{"headers":[["Z","last"],["A","after"]],"data":"body"},"output":{"status":202}}
        ]});
        let group = parse_case(&json!({}), "synthetic.yaml", &source);
        assert_eq!(group["transactions"].as_array().unwrap().len(), 2);
        assert_eq!(group["transactions"][0]["request_body"], json!([[0, 255]]));
        assert_eq!(
            group["transactions"][0]["request_headers"][0][0],
            bytes(&json!("X-Order"))
        );
        assert_eq!(
            group["transactions"][0]["request_headers"][1][0],
            bytes(&json!("x-order"))
        );
        assert_eq!(
            group["transactions"][1]["request_headers"][0][0],
            bytes(&json!("Z"))
        );
        assert_eq!(group["assertions"][1]["assertion_id"], "group-7#1:output");
        assert_eq!(group["assertions"][1]["source_order"], 1);
        let observed = json!({"transactions":[{"status":201},{"status":202}]});
        let checked = check_valid_pair(&group, &observed);
        assert_eq!(checked["accounting"]["status"], "complete");
        assert_eq!(checked["assertions"][1]["assertion_id"], "group-7#1:output");
        assert_eq!(
            check_valid_pair(&group, &json!({"transactions":[{"status":201}]}))["status"],
            "pending"
        );
        assert_eq!(
            check_valid_pair(
                &group,
                &json!({"transactions":[{"status":201},{"status":202},{"status":203}]})
            )["accounting"]["unmatched_observations"],
            1
        );
        let malformed = parse_case(
            &json!({}),
            "synthetic.yaml",
            &json!({"stages":[{"input":{"encoded_data":"%%%"},"output":{"status":200}}]}),
        );
        assert_eq!(malformed["assertions"][0]["projection_status"], "pending");
        assert!(!malformed["assertions"][0]["projection_reason"].is_null());
    }
    #[test]
    fn assertions_report_missing_evidence_pending_and_detect_ids() {
        let exp = json!({"assertions":[{"raw_output":{"log":{"expect_ids":[123]}}}]});
        let missing = check_valid_pair(&exp, &json!({}));
        assert_eq!(missing["status"], "pending");
        let hit = check_valid_pair(&exp, &json!({"transactions":[{"logs":[{"id":123}]}]}));
        assert_eq!(hit["assertions"][0]["status"], "passed");
        let miss = check_valid_pair(&exp, &json!({"transactions":[{"logs":[{"id":456}]}]}));
        assert_eq!(miss["assertions"][0]["status"], "failed");
        assert_eq!(miss["status"], "failed");
    }
    #[test]
    fn absent_assertions_never_pass_vacuously() {
        assert_eq!(
            check_valid_pair(&json!({}), &json!({"transactions":[]}))["status"],
            "pending"
        );
        assert_eq!(
            check_valid_pair(&json!({"assertions":[]}), &json!({}))["status"],
            "pending"
        );
    }
    #[test]
    fn checker_reports_each_requested_field_separately() {
        let expected = json!({"assertions":[{"raw_output":{"status":403,"intercepted":true,"expect_error":true}}]});
        let result = check_valid_pair(
            &expected,
            &json!({"transactions":[{"status":200,"intercepted":true,"error":false}]}),
        );
        let fields = result["assertions"][0]["field_results"].as_array().unwrap();
        assert_eq!(fields.len(), 3);
        let field = |name| fields.iter().find(|f| f["field"] == name).unwrap();
        assert_eq!(field("status")["status"], "failed");
        assert_eq!(field("intercepted")["status"], "passed");
        assert_eq!(field("expect_error")["status"], "failed");
        assert_eq!(result["status"], "failed");
    }
    #[test]
    fn log_container_reports_each_source_assertion_independently() {
        let expected = json!({"assertions":[{"raw_output":{"log":{
            "expect_ids":[42],"no_expect_ids":[99],"match_regex":"blocked"
        }}}]});
        let result = check_valid_pair(
            &expected,
            &json!({"transactions":[{
                "logs":[{"id":42}],"log_text":"request blocked"
            }]}),
        );
        let fields = result["assertions"][0]["field_results"][0]["observed"]["assertions"]
            .as_array()
            .unwrap();
        assert_eq!(fields.len(), 3);
        assert!(fields.iter().all(|field| field["status"] == "passed"));
        let absent = check_valid_pair(&expected, &json!({"transactions":[{}]}));
        let fields = absent["assertions"][0]["field_results"][0]["observed"]["assertions"]
            .as_array()
            .unwrap();
        assert!(fields.iter().all(|field| field["status"] == "pending"));
    }
    #[test]
    fn metadata_fields_match_nested_event_with_exact_source_spellings() {
        let metadata = json!({"msg":"alert", "data":"payload", "severity":"2",
            "accuracy":"7", "ver":"4.31", "rev":"2", "maturity":"9",
            "tags":["attack","protocol"]});
        let logs = json!([{"id":42,"metadata":metadata.clone()}, metadata]);
        for (field, want) in [
            ("msg", json!("alert")),
            ("data", json!("payload")),
            ("severity", json!("2")),
            ("accuracy", json!("7")),
            ("ver", json!("4.31")),
            ("rev", json!("2")),
            ("maturity", json!("9")),
            ("tags", json!(["attack", "protocol"])),
        ] {
            assert!(event_field_matches(&want, &logs, field), "{field}");
            assert!(
                !event_field_matches(&json!("impossible"), &logs, field),
                "{field}"
            );
        }
        let expected = json!({"assertions":[{"raw_output":{"log":{
            "msg":"alert", "data":"payload", "severity":"2", "accuracy":"7",
            "ver":"4.31", "rev":"2", "maturity":"9", "tags":["attack","protocol"]
        }}}]});
        assert_eq!(
            check_valid_pair(&expected, &json!({"transactions":[{"logs":logs}]}))["status"],
            "passed"
        );
        let negative = json!({"assertions":[{"raw_output":{"log":{"accuracy":"8"}}}]});
        assert_eq!(
            check_valid_pair(&negative, &json!({"transactions":[{"logs":logs}]}))["status"],
            "failed"
        );
    }
    #[test]
    fn singular_id_is_checked_but_unknown_regex_is_pending() {
        let exp = json!({"assertions":[{"raw_output":{"log":{"expect_id":12}}}]});
        assert_eq!(
            check_valid_pair(&exp, &json!({"transactions":[{"logs":[{"id":12}]}]}))["status"],
            "passed"
        );
        let exp = json!({"assertions":[{"raw_output":{"log":{"match_regex":"x"}}}]});
        assert_eq!(
            check_valid_pair(&exp, &json!({"transactions":[{"logs":[]}]}))["status"],
            "pending"
        );
    }
    #[test]
    fn regex_assertions_never_pass_from_structured_log_fields_alone() {
        let expected =
            json!({"assertions":[{"raw_output":{"log":{"match_regex":"rule.*blocked"}}}]});
        let observed = json!({"transactions":[{"logs":[{"id":1,"message":"rule was blocked"}]}]});
        let result = check_valid_pair(&expected, &observed);
        assert_eq!(result["status"], "pending");
        assert_eq!(
            result["assertions"][0]["pending_fields"][0],
            "log.match_regex/no_match_regex require raw formatted logger text"
        );
    }
    #[test]
    fn regex_assertions_check_supplied_raw_log_text() {
        let expected = json!({"assertions":[{"raw_output":{"log":{"match_regex":"rule.*blocked","no_match_regex":"allow"}}}]});
        let hit = check_valid_pair(
            &expected,
            &json!({"transactions":[{"logs":[],"log_text":"rule was blocked"}]}),
        );
        assert_eq!(hit["status"], "passed");
        let miss = check_valid_pair(
            &expected,
            &json!({"transactions":[{"logs":[],"log_text":"allow rule"}]}),
        );
        assert_eq!(miss["status"], "failed");
        let invalid = check_valid_pair(
            &json!({"assertions":[{"raw_output":{"log":{"match_regex":"["}}}]}),
            &json!({"transactions":[{"logs":[],"log_text":"anything"}]}),
        );
        assert_eq!(invalid["status"], "pending");
        assert_eq!(
            invalid["assertions"][0]["field_results"][0]["observed"]["assertions"][0]["status"],
            "pending"
        );
    }
    #[test]
    fn absent_log_measurement_is_pending_not_a_failed_assertion() {
        let expected = json!({"assertions":[{"raw_output":{"log":{"expect_ids":[42]}}}]});
        let observed = json!({"transactions":[{"status":403,"intercepted":true}]});
        let result = check_valid_pair(&expected, &observed);
        assert_eq!(result["status"], "pending");
        assert_eq!(result["assertions"][0]["status"], "pending");
    }
    #[test]
    fn unsupported_and_missing_stage_fields_are_reported_pending() {
        let expected = json!({"assertions":[{"raw_output":{"status":403,"retry_once":true,"expect_error":true}}]});
        let result = check_valid_pair(&expected, &json!({"transactions":[{}]}));
        assert_eq!(result["status"], "pending");
        let fields = result["assertions"][0]["pending_fields"]
            .as_array()
            .unwrap();
        assert!(
            !fields
                .iter()
                .any(|v| v == "output.retry_once has no checker semantics")
        );
        assert!(
            !fields
                .iter()
                .any(|v| v == "output.expect_error has no checker semantics")
        );
        assert!(fields.iter().any(|v| v == "observation.error unavailable"));
        assert!(fields.iter().any(|v| v == "observation.status unavailable"));
    }
    #[test]
    fn expect_error_requires_explicit_error_observation() {
        let expected = json!({"assertions":[{"raw_output":{"expect_error":true}}]});
        assert_eq!(
            check_valid_pair(&expected, &json!({"transactions":[{}]}))["status"],
            "pending"
        );
        assert_eq!(
            check_valid_pair(
                &expected,
                &json!({"transactions":[{"error":"host failure"}]})
            )["status"],
            "passed"
        );
        assert_eq!(
            check_valid_pair(&expected, &json!({"transactions":[{"error":false}]}))["status"],
            "failed"
        );
    }
    #[test]
    fn retry_once_uses_second_attempt_only_when_provided() {
        let expected = json!({"assertions":[{"raw_output":{"retry_once":true,"status":403}}]});
        assert_eq!(
            check_valid_pair(&expected, &json!({"transactions":[{"status":200}]}))["status"],
            "pending"
        );
        let retried =
            json!({"transactions":[{"status":200}],"retry":{"transactions":[{"status":403}]}});
        assert_eq!(check_valid_pair(&expected, &retried)["status"], "passed");
        let fails_twice =
            json!({"transactions":[{"status":200}],"retry":{"transactions":[{"status":200}]}});
        assert_eq!(
            check_valid_pair(&expected, &fails_twice)["status"],
            "failed"
        );
    }

    #[test]
    fn retry_results_separate_failure_from_availability_and_keep_primary_provenance() {
        let expected = json!({"assertions":[{"stage_id":"stage-0","assertion_id":"assert-0","raw_output":{"retry_once":true,"status":403,"intercepted":true}}]});
        let failed_twice = json!({"transactions":[{"stage_id":"stage-0","status":200,"intercepted":false}],"retry":{"transactions":[{"stage_id":"stage-0","status":200,"intercepted":false}]}});
        let failed = check(&expected, &failed_twice);
        assert_eq!(failed["status"], "failed");
        assert_eq!(failed["assertions"][0]["status"], "failed");
        assert_eq!(
            failed["assertions"][0]["primary_field_results"][0]["observed"],
            false
        );
        assert_eq!(
            failed["assertions"][0]["primary_field_results"][2]["observed"],
            200
        );

        let successful = json!({"transactions":[{"stage_id":"stage-0","status":200,"intercepted":false}],"retry":{"transactions":[{"stage_id":"stage-0","status":403,"intercepted":true}]}});
        let passed = check(&expected, &successful);
        assert_eq!(passed["status"], "passed");
        assert_eq!(
            passed["assertions"][0]["primary_field_results"][0]["observed"],
            false
        );
        assert_eq!(
            passed["assertions"][0]["field_results"][0]["observed"],
            true
        );

        let missing_primary = json!({"transactions":[{"stage_id":"stage-0","status":200}],"retry":{"transactions":[{"stage_id":"stage-0","status":403,"intercepted":true}]}});
        let pending = check(&expected, &missing_primary);
        assert_eq!(pending["status"], "pending");
        assert_eq!(pending["accounting"]["missing_observations"], 0);
    }

    #[test]
    fn duplicate_expected_stage_and_assertion_identities_are_accounted_for() {
        let expected = json!({"assertions":[
            {"stage_id":"same","assertion_id":"a","raw_output":{"status":200}},
            {"stage_id":"same","assertion_id":"a","raw_output":{"status":201}}
        ]});
        let observed = json!({"transactions":[{"stage_id":"same","status":200},{"stage_id":"same","status":201}]});
        let result = check(&expected, &observed);
        assert_eq!(result["status"], "pending");
        assert_eq!(result["accounting"]["duplicate_expected_identity"], true);
        assert_eq!(result["accounting"]["duplicate_observations"], true);
    }

    #[test]
    fn accounting_distinguishes_wrong_swapped_missing_and_surplus_ids() {
        let expected = json!({"assertions":[
            {"stage_id":"a","raw_output":{"status":200}},
            {"stage_id":"b","raw_output":{"status":201}}
        ]});
        let wrong_same_size = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"a","status":200},{"stage_id":"mystery","status":201}
            ]}),
        );
        assert_eq!(wrong_same_size["status"], "pending");
        assert_eq!(wrong_same_size["accounting"]["surplus_observations"], 0);
        assert_eq!(wrong_same_size["accounting"]["unmatched_observations"], 1);
        assert_eq!(wrong_same_size["accounting"]["unknown_stage_id_count"], 1);
        assert_eq!(wrong_same_size["accounting"]["missing_stage_id_count"], 1);
        assert_eq!(
            wrong_same_size["accounting"]["unmatched_stage_positions"],
            1
        );

        let swapped = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"b","status":200},{"stage_id":"a","status":201}
            ]}),
        );
        assert_eq!(swapped["status"], "pending");
        assert_eq!(swapped["accounting"]["unknown_stage_id_count"], 0);
        assert_eq!(swapped["accounting"]["missing_stage_id_count"], 0);
        assert_eq!(swapped["accounting"]["unmatched_observations"], 0);
        assert_eq!(swapped["accounting"]["unmatched_stage_positions"], 2);

        let absent_id = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"a","status":200},{"status":201}
            ]}),
        );
        assert_eq!(absent_id["accounting"]["observations_without_stage_id"], 1);
        assert_eq!(absent_id["accounting"]["unmatched_observations"], 1);
        assert_eq!(absent_id["accounting"]["missing_stage_id_count"], 1);

        let surplus = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"a","status":200},{"stage_id":"b","status":201},
                {"stage_id":"extra","status":202}
            ]}),
        );
        assert_eq!(surplus["accounting"]["surplus_observations"], 1);
        assert_eq!(surplus["accounting"]["unmatched_observations"], 1);
        assert_eq!(surplus["accounting"]["unknown_stage_id_count"], 1);
    }

    #[test]
    fn duplicate_retry_and_surplus_retry_are_independently_pending() {
        let expected = json!({"assertions":[
            {"stage_id":"a","raw_output":{"retry_once":true,"status":200}},
            {"stage_id":"b","raw_output":{"status":201}}
        ]});
        let duplicate_retry = check(
            &expected,
            &json!({"transactions":[
            {"stage_id":"a","status":500},{"stage_id":"b","status":201}
        ],"retry":{"transactions":[{"stage_id":"a","status":200},{"stage_id":"a","status":200}]}}),
        );
        assert_eq!(duplicate_retry["status"], "pending");
        assert_eq!(duplicate_retry["accounting"]["duplicate_retries"], true);

        let surplus_retry = check(
            &expected,
            &json!({"transactions":[
            {"stage_id":"a","status":500},{"stage_id":"b","status":201}
        ],"retry":{"transactions":[{"stage_id":"a","status":200},{"stage_id":"unknown","status":200},{"stage_id":"extra","status":200}]}}),
        );
        assert_eq!(surplus_retry["status"], "pending");
        assert_eq!(surplus_retry["accounting"]["duplicate_retries"], false);
        assert_eq!(surplus_retry["accounting"]["surplus_retries"], 1);
    }

    #[test]
    fn retry_stage_identity_is_required_and_output_identity_is_retained() {
        let expected = json!({"assertions":[{"stage_id":"c#0:input","assertion_id":"c#0:output","raw_output":{"retry_once":true,"status":403}}]});
        let primary = json!({"transactions":[{"stage_id":"c#0:input","status":200}]});
        assert_eq!(check(&expected, &primary)["status"], "pending");
        for retry in [
            json!({"status":403}),
            json!({"stage_id":"wrong","status":403}),
        ] {
            let observed = json!({"transactions":[{"stage_id":"c#0:input","status":200}],"retry":{"transactions":[retry]}});
            let result = check(&expected, &observed);
            assert_eq!(result["status"], "pending");
            assert_eq!(result["assertions"][0]["assertion_id"], "c#0:output");
        }
        let correct = json!({"transactions":[{"stage_id":"c#0:input","status":200}],"retry":{"transactions":[{"stage_id":"c#0:input","status":403}]}});
        let result = check(&expected, &correct);
        assert_eq!(result["status"], "passed");
        assert_eq!(result["assertions"][0]["assertion_id"], "c#0:output");
    }
    #[test]
    fn production_check_rejects_wrong_swapped_extra_and_absent_stage_transactions() {
        let expected = json!({"assertions":[
            {"stage_id":"c#0:input","assertion_id":"c#0:output","raw_output":{"status":201}},
            {"stage_id":"c#1:input","assertion_id":"c#1:output","raw_output":{"status":202}}
        ]});
        let wrong = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"other","status":201},{"stage_id":"c#1:input","status":202}
            ]}),
        );
        assert_eq!(wrong["assertions"][0]["status"], "pending");
        assert_eq!(wrong["assertions"][0]["assertion_id"], "c#0:output");
        let swapped = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"c#1:input","status":201},{"stage_id":"c#0:input","status":202}
            ]}),
        );
        assert_eq!(swapped["status"], "pending");
        let extra = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"c#0:input","status":201},{"stage_id":"c#1:input","status":202},
                {"stage_id":"extra","status":500}
            ]}),
        );
        assert_eq!(extra["accounting"]["status"], "pending");
        let absent = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"c#0:input","status":201}
            ]}),
        );
        assert_eq!(absent["accounting"]["status"], "pending");
        assert_eq!(absent["status"], "pending");
    }
    #[test]
    fn failed_assertion_does_not_mask_pending_observation_accounting() {
        let expected = json!({"assertions":[
            {"stage_id":"a","assertion_id":"a:output","raw_output":{"status":403}},
            {"stage_id":"b","assertion_id":"b:output","raw_output":{"status":404}}
        ]});
        let checked = check(
            &expected,
            &json!({"transactions":[
                {"stage_id":"a","status":200}
            ]}),
        );
        assert_eq!(checked["assertions"][0]["status"], "failed");
        assert_eq!(checked["accounting"]["status"], "pending");
        assert_eq!(checked["status"], "pending");
    }
    #[test]
    fn explicit_header_pairs_keep_duplicates_and_source_order() {
        let pairs = ordered_pairs(Some(&json!([["X-Test", "first"], ["x-test", "second"]])));
        assert_eq!(
            json!(pairs),
            json!([
                [[88, 45, 84, 101, 115, 116], [102, 105, 114, 115, 116]],
                [[120, 45, 116, 101, 115, 116], [115, 101, 99, 111, 110, 100]]
            ])
        );
    }
    #[test]
    fn actual_crs_scenario_yaml_keeps_duplicate_header_entries() {
        let yaml = include_str!(
            "/opt/owasp-crs-4.31.0/tests/regression/tests/REQUEST-949-BLOCKING-EVALUATION/949110.yaml"
        );
        let doc = yaml_documents(yaml).unwrap().remove(0);
        let input = &doc.get("tests").unwrap().as_seq().unwrap()[0]
            .get("stages")
            .unwrap()
            .as_seq()
            .unwrap()[0]
            .get("input")
            .unwrap();
        let headers = input.get("headers").unwrap();
        let YamlNode::Mapping(pairs) = headers else {
            panic!("expected header mapping")
        };
        let names: Vec<_> = pairs
            .iter()
            .filter_map(|(k, _)| {
                if let YamlNode::Scalar(Value::String(s)) = k {
                    Some(s.as_str())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(names, ["User-Agent", "Host", "Accept"]);
        assert_eq!(pairs.len(), 3);
    }
    #[test]
    fn yaml_header_conversion_preserves_duplicate_names_and_order() {
        let yaml = "tests:\n  - stages:\n      - input:\n          headers:\n            X-Test: first\n            x-test: second\n";
        let doc = yaml_documents(yaml).unwrap().remove(0);
        let converted = doc.value();
        let headers = converted["tests"][0]["stages"][0]["input"]["headers"].clone();
        assert_eq!(headers, json!([["X-Test", "first"], ["x-test", "second"]]));
        assert_eq!(ordered_pairs(Some(&headers)).len(), 2);
        assert_eq!(ordered_pairs(Some(&headers))[0][0], bytes(&json!("X-Test")));
        assert_eq!(ordered_pairs(Some(&headers))[1][0], bytes(&json!("x-test")));
    }
    #[test]
    fn bytes_preserve_utf8_and_arbitrary_arrays() {
        assert_eq!(bytes(&json!("é")), json!([195, 169]));
        assert_eq!(bytes(&json!([0, 255])), json!([0, 255]));
    }
    #[test]
    fn encoded_data_decodes_exact_body_octets_and_invalid_base64_is_pending() {
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode([0, 255, 13, 10]);
        let test = json!({"stages":[{"input":{"encoded_data":encoded},"output":{}}]});
        let case = parse_case(&json!({}), "body.yaml", &test);
        assert_eq!(
            case["transactions"][0]["request_body"],
            json!([[0, 255, 13, 10]])
        );
        assert_eq!(case["assertions"][0]["projection_status"], "representable");
        let invalid = json!({"stages":[{"input":{"encoded_data":"%%%"},"output":{}}]});
        let pending = parse_case(&json!({}), "body.yaml", &invalid);
        assert_eq!(pending["transactions"][0]["request_body"], json!([]));
        assert_eq!(pending["assertions"][0]["projection_status"], "pending");
        assert!(
            pending["assertions"][0]["projection_reason"][0]
                .as_str()
                .unwrap()
                .contains("invalid encoded_data base64")
        );
        for invalid_input in [
            json!({"encoded_data": null}),
            json!({"encoded_data": 7}),
            json!({"encoded_data": {"value": "AQ=="}}),
            json!({"encoded_data": ["AQ=="]}),
            json!({"encoded_data": "%%%"}),
        ] {
            let malformed = json!({"stages":[{"input":invalid_input,"output":{}}]});
            let projected = parse_case(&json!({}), "body.yaml", &malformed);
            assert_eq!(projected["transactions"].as_array().unwrap().len(), 1);
            assert_eq!(projected["transactions"][0]["request_body"], json!([]));
            assert_eq!(projected["assertions"][0]["projection_status"], "pending");
            assert!(!projected["assertions"][0]["projection_reason"].is_null());
        }
        let empty = json!({"stages":[{"input":{"encoded_data":""},"output":{}}]});
        let empty = parse_case(&json!({}), "body.yaml", &empty);
        assert_eq!(empty["transactions"][0]["request_body"], json!([[]]));
        assert_eq!(empty["assertions"][0]["projection_status"], "representable");
        let conflict =
            json!({"stages":[{"input":{"data":"plain","encoded_data":"AQ=="},"output":{}}]});
        let conflict = parse_case(&json!({}), "body.yaml", &conflict);
        assert_eq!(
            conflict["transactions"][0]["request_body"],
            json!([[112, 108, 97, 105, 110]])
        );
        assert_eq!(
            conflict["assertions"][0]["projection_status"],
            "representable"
        );
    }
    #[test]
    fn encoded_request_base64_accepts_go_compatible_crlf_wrapping() {
        let test = json!({"stages":[{"input":{"encoded_request":"R0VUIC8gSFRUUC8xLjENCg0K\n"},"output":{}}]});
        let case = parse_case(&json!({}), "request.yaml", &test);
        assert_eq!(case["assertions"][0]["projection_status"], "representable");
    }
    #[test]
    fn ftw_version_prefix_is_removed_only_for_transport_fixture() {
        assert_eq!(
            version_bytes(&json!({"version":"HTTP/1.1"})),
            json!([49, 46, 49])
        );
        assert_eq!(
            version_bytes(&json!({"version":"1.0"})),
            json!([49, 46, 48])
        );
        assert_eq!(version_bytes(&json!({})), json!([49, 46, 49]));
    }
    #[test]
    fn ftw_stage_fixture_keeps_request_and_response_bytes_and_defaults() {
        let doc = json!({"rule_id": 42});
        let test = json!({"test_id": 7, "stages": [{"input": {
            "data": "a\r\n\u{0}é", "response_body": "r\n",
            "response_headers": {"X-First": "1", "X-Second": "2"},
            "status": 201
        }, "output": {"status": 403}}]});
        let case = parse_case(&doc, "fixture.yaml", &test);
        let tx = &case["transactions"][0];
        assert_eq!(tx["request_body"], json!([[97, 13, 10, 0, 195, 169]]));
        assert_eq!(tx["response_body"], json!([[114, 10]]));
        assert_eq!(
            tx["response_headers"],
            json!([
                [[88, 45, 70, 105, 114, 115, 116], [49]],
                [[88, 45, 83, 101, 99, 111, 110, 100], [50]]
            ])
        );
        assert_eq!(tx["status"], 201);
        assert_eq!(tx["client_ip"], bytes(&json!("127.0.0.1")));
        assert_eq!(tx["method"], bytes(&json!("GET")));
        assert_eq!(tx["uri"], bytes(&json!("/")));
        assert_eq!(tx["version"], bytes(&json!("1.1")));
        assert_eq!(tx["protocol"], bytes(&json!("http")));
        assert_eq!(tx["server_ip"], bytes(&json!("localhost")));
        assert_eq!(tx["wait_ms"], 0);
        assert_eq!(case["assertions"][0]["status"], 403);
    }
    #[test]
    fn encoded_http_request_is_projected_without_losing_duplicate_headers_or_binary_body() {
        use base64::Engine as _;
        let raw = b"POST /a?x=1 HTTP/1.0\r\nX-Test: one\r\nX-Test: two\r\n\r\n\0\xff";
        let encoded = base64::engine::general_purpose::STANDARD.encode(raw);
        let test =
            json!({"test_id":1,"stages":[{"input":{"encoded_request":encoded},"output":{}}]});
        let tx = &parse_case(&json!({}), "x.yaml", &test)["transactions"][0];
        assert_eq!(tx["method"], bytes(&json!("POST")));
        assert_eq!(tx["uri"], bytes(&json!("/a?x=1")));
        assert_eq!(tx["version"], bytes(&json!("1.0")));
        assert_eq!(
            tx["request_headers"],
            json!([
                [b"X-Test".to_vec(), b"one".to_vec()],
                [b"X-Test".to_vec(), b"two".to_vec()]
            ])
        );
        assert_eq!(tx["request_body"], json!([[0, 255]]));
        assert_eq!(
            parse_case(&json!({}), "x.yaml", &test)["assertions"][0]["projection_status"],
            "representable"
        );
    }
    #[test]
    fn auxiliary_sidecar_preserves_raw_metadata_and_decoded_wire_octets() {
        use base64::Engine as _;
        let wire = b"GET /wire HTTP/1.1\r\nX-A: \xff\r\n\r\n";
        let encoded = base64::engine::general_purpose::STANDARD.encode(wire);
        let test = json!({"stages":[{"input":{"encoded_request":encoded,"uri":"/metadata","version":"HTTP/0.9"}}]});
        let sidecar = auxiliary_metadata(&json!("case-9"), &test);
        assert_eq!(sidecar[0]["stage_id"], "case-9#0:input");
        assert_eq!(sidecar[0]["source_fields"]["uri"], "/metadata");
        assert_eq!(sidecar[0]["source_fields"]["version"], "HTTP/0.9");
        assert_eq!(
            sidecar[0]["decoded_encoded_request_base64"],
            base64::engine::general_purpose::STANDARD.encode(wire)
        );
        assert_eq!(sidecar[0]["mapping"]["target"], "v1 T");
        assert!(
            sidecar[0]["mapping"]["provenance"]
                .as_str()
                .unwrap()
                .contains("unverified")
        );
        assert_eq!(
            sidecar[0]["projected_transaction"]["uri"],
            bytes(&json!("/wire"))
        );
    }
    #[test]
    fn auxiliary_projection_keeps_ordered_raw_and_generated_stage_views() {
        let test = json!({"stages":[
            {"input":{"method":"POST","uri":"/one","data":"é","headers":{"X-A":"1","X-B":"2"},"autocomplete_headers":true},"output":{"retry_once":true}},
            {"input":{"method":"GET","uri":"/two","headers":{"X-A":"3"},"autocomplete_headers":false},"output":{}}
        ]});
        let sidecar = auxiliary_metadata(&json!("ordered"), &test);
        assert_eq!(sidecar.len(), 2);
        assert_eq!(sidecar[0]["stage_id"], "ordered#0:input");
        assert_eq!(sidecar[1]["stage_id"], "ordered#1:input");
        assert_eq!(
            sidecar[0]["projected_transaction"]["request_headers"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
        assert_eq!(
            sidecar[0]["projected_transaction"]["request_body"],
            json!([[195, 169]])
        );
        assert_eq!(sidecar[0]["stage_output"]["retry_once"], true);
        assert!(
            sidecar[0]["stage_output"]["retry_attempt_projection"]
                .as_str()
                .unwrap()
                .contains("not inferred")
        );
        assert_eq!(
            sidecar[1]["projected_transaction"]["request_headers"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }
    #[test]
    fn malformed_raw_request_is_pending_and_conflicting_fields_do_not_override_it() {
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode(b"not http");
        let test = json!({"stages":[{"input":{"encoded_request":encoded,"autocomplete_headers":false},"output":{}}]});
        let case = parse_case(&json!({}), "x.yaml", &test);
        assert_eq!(case["assertions"][0]["projection_status"], "pending");
        assert!(case["transactions"][0]["method"].is_null());
        let raw = b"POST /raw HTTP/1.0\r\n\r\nbody";
        let valid = base64::engine::general_purpose::STANDARD.encode(raw);
        let conflict = json!({"stages":[{"input":{"encoded_request":valid,"method":"GET","uri":"/other","version":"HTTP/1.1","data":"body"},"output":{}}]});
        let conflicting = parse_case(&json!({}), "x.yaml", &conflict);
        assert_eq!(
            conflicting["assertions"][0]["projection_status"],
            "representable"
        );
        assert_eq!(
            conflicting["transactions"][0]["method"],
            bytes(&json!("POST"))
        );
        assert_eq!(conflicting["transactions"][0]["uri"], bytes(&json!("/raw")));
        assert_eq!(
            conflicting["transactions"][0]["version"],
            bytes(&json!("1.0"))
        );
    }
    #[test]
    fn missing_stage_input_is_pending_even_though_compatibility_defaults_are_projected() {
        let case = parse_case(&json!({}), "x.yaml", &json!({"stages":[{"output":{}}]}));
        assert_eq!(case["assertions"][0]["projection_status"], "pending");
        assert_eq!(
            case["assertions"][0]["projection_reason"][0],
            "stage.input is missing or is not a mapping"
        );
        assert_eq!(case["transactions"][0]["method"], bytes(&json!("GET")));
        assert_eq!(case["transactions"][0]["uri"], bytes(&json!("/")));
    }
    #[test]
    fn autocomplete_headers_false_preserves_explicit_header_set() {
        let case = parse_case(
            &json!({}),
            "x.yaml",
            &json!({"stages":[{"input":{"method":"POST","data":"x","headers":{"Host":"local"},"autocomplete_headers":false},"output":{}}]}),
        );
        let headers = case["transactions"][0]["request_headers"]
            .as_array()
            .unwrap();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0][0], bytes(&json!("Host")));
    }
    #[test]
    fn autocomplete_headers_true_adds_body_headers_only_when_missing() {
        let case = parse_case(
            &json!({}),
            "x.yaml",
            &json!({"stages":[{"input":{"method":"POST","data":"abc","headers":{"Host":"local"},"autocomplete_headers":true},"output":{}}]}),
        );
        let headers = case["transactions"][0]["request_headers"]
            .as_array()
            .unwrap();
        assert_eq!(headers.len(), 3);
        assert_eq!(headers[1][0], bytes(&json!("Content-Length")));
        assert_eq!(headers[1][1], bytes(&json!("3")));
        assert_eq!(headers[2][0], bytes(&json!("Content-Type")));
        assert_eq!(
            headers[2][1],
            bytes(&json!("application/x-www-form-urlencoded"))
        );
    }

    #[test]
    fn ftw_autocomplete_defaults_true_and_stop_magic_is_its_inverse() {
        let project = |input| {
            let test = json!({"stages":[{"input":input,"output":{}}]});
            parse_case(&json!({}), "fixture.yaml", &test)["transactions"][0]["request_headers"]
                .clone()
        };
        let defaults = project(json!({"method":"POST", "data":"abc"}));
        assert_eq!(defaults.as_array().map(Vec::len), Some(2));
        assert_eq!(defaults[0][0], bytes(&json!("Content-Length")));
        assert_eq!(defaults[1][0], bytes(&json!("Content-Type")));
        assert!(
            project(json!({"method":"POST", "data":"abc", "stop_magic":true}))
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            project(json!({"method":"POST", "data":"abc", "stop_magic":false}))
                .as_array()
                .map(Vec::len),
            Some(2)
        );
    }
}
