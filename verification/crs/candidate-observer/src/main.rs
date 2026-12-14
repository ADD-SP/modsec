//! Runs bounded v1 synthetic records against a source-built engine.
use modsec::error::EngineError;
use modsec::{
    Engine,
    compile::ir::Phase,
    input::{Header, RequestInput, ResponseInput, TransactionInput},
};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, BufRead},
    process::ExitCode,
};
fn octets(v: &Value) -> Option<Vec<u8>> {
    v.as_array()?
        .iter()
        .map(|x| u8::try_from(x.as_u64()?).ok())
        .collect::<Option<Vec<_>>>()
}
/// Validate the complete public v1 transaction shape before the engine is called.
fn validate_transaction(t: &Value, index: usize) -> Result<(), String> {
    let fail = |field: &str| format!("transaction {index}: invalid or unsupported {field}");
    if !t.is_object() {
        return Err(fail("object"));
    }
    let allowed = [
        "client_ip",
        "server_ip",
        "method",
        "uri",
        "version",
        "protocol",
        "request_body",
        "response_body",
        "request_headers",
        "response_headers",
        "client_port",
        "server_port",
        "status",
        "wait_ms",
    ];
    if t.as_object()
        .is_some_and(|o| o.keys().any(|k| !allowed.contains(&k.as_str())))
    {
        return Err(fail("unknown field"));
    }
    for key in [
        "client_ip",
        "server_ip",
        "method",
        "uri",
        "version",
        "protocol",
    ] {
        if t[key].as_str().is_none_or(str::is_empty) {
            return Err(fail(key));
        }
    }
    if t["version"].as_str() != Some("1.1") || t["protocol"].as_str() != Some("http") {
        return Err(fail("version/protocol"));
    }
    for key in ["request_body", "response_body"] {
        if octets(&t[key]).is_none() {
            return Err(fail(key));
        }
    }
    for key in ["request_headers", "response_headers"] {
        let Some(headers) = t[key].as_array() else {
            return Err(fail(key));
        };
        for pair in headers {
            let Some(pair) = pair.as_array() else {
                return Err(fail(key));
            };
            if pair.len() != 2 || octets(&pair[0]).is_none() || octets(&pair[1]).is_none() {
                return Err(fail(key));
            }
        }
    }
    for key in ["client_port", "server_port"] {
        if t[key]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .is_none()
        {
            return Err(fail(key));
        }
    }
    if t["status"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .is_none()
    {
        return Err(fail("status"));
    }
    if t["wait_ms"].as_u64().is_none() {
        return Err(fail("wait_ms"));
    }
    Ok(())
}
enum Failure {
    Load(EngineError),
    Other(String),
}
impl From<String> for Failure {
    fn from(value: String) -> Self {
        Self::Other(value)
    }
}
impl From<&str> for Failure {
    fn from(value: &str) -> Self {
        Self::Other(value.to_owned())
    }
}
fn run(v: Value, trusted: &str) -> Value {
    let id = v.get("id").cloned().unwrap_or(Value::Null);
    let result = (|| -> Result<Value, Failure> {
        if !v.is_object()
            || v.as_object().is_some_and(|o| {
                o.keys()
                    .any(|k| !["v", "id", "rules", "probes", "transactions"].contains(&k.as_str()))
            })
        {
            return Err("unknown envelope field".into());
        }
        if v["id"].as_str().is_none_or(str::is_empty) {
            return Err("id must be a nonempty string".into());
        }
        if v["v"].as_u64() != Some(1)
            || v["rules"].as_str() != Some(trusted)
            || v["probes"].as_array().is_none_or(|a| !a.is_empty())
        {
            return Err("unsupported envelope or rules mismatch".into());
        }
        let ts = v["transactions"].as_array().ok_or("transactions missing")?;
        if ts.is_empty() {
            return Err("empty transactions unsupported".into());
        }
        for (index, transaction) in ts.iter().enumerate() {
            validate_transaction(transaction, index)?;
            if transaction["wait_ms"].as_u64() != Some(0) {
                return Err(format!("transaction {index}: nonzero wait_ms unsupported").into());
            }
        }
        let engine = Engine::compile_source(0, trusted.as_bytes()).map_err(Failure::Load)?;
        let mut outs = Vec::new();
        for (i, t) in ts.iter().enumerate() {
            let field = |k: &str| {
                t[k].as_str()
                    .ok_or_else(|| format!("transaction {i}: {k} unsupported"))
            };
            let method = field("method")?.as_bytes();
            let uri = field("uri")?.as_bytes();
            let proto = field("protocol")?.as_bytes();
            if field("version")? != "1.1" || proto != b"http" {
                return Err(format!("transaction {i}: version/protocol unsupported").into());
            }
            let rb = octets(&t["request_body"]).ok_or("invalid request_body octets")?;
            let sb = octets(&t["response_body"]).ok_or("invalid response_body octets")?;
            // Header byte buffers must outlive the engine input; construct owned headers.
            let howned = |key: &str| -> Result<Vec<Header<'static>>, String> {
                t[key]
                    .as_array()
                    .ok_or("headers invalid")?
                    .iter()
                    .map(|p| {
                        let a = p.as_array().ok_or("header pair invalid")?;
                        if a.len() != 2 {
                            return Err("header pair invalid".into());
                        }
                        Ok(Header::owned(
                            octets(&a[0]).ok_or("header name invalid")?,
                            octets(&a[1]).ok_or("header value invalid")?,
                        ))
                    })
                    .collect()
            };
            let mut req = RequestInput::owned(method.to_vec(), uri.to_vec(), rb);
            req.protocol = std::borrow::Cow::Borrowed(b"1.1");
            req.headers = howned("request_headers")?;
            let ci = field("client_ip")?.as_bytes().to_vec();
            let si = field("server_ip")?.as_bytes().to_vec();
            req.set_endpoints(
                &ci,
                u16::try_from(t["client_port"].as_u64().ok_or("client_port invalid")?)
                    .map_err(|_| "client_port range")?,
                &si,
                u16::try_from(t["server_port"].as_u64().ok_or("server_port invalid")?)
                    .map_err(|_| "server_port range")?,
            );
            let mut inp = TransactionInput {
                request: req,
                ..Default::default()
            };
            inp.response = ResponseInput {
                status: Some(
                    u16::try_from(t["status"].as_u64().ok_or("status invalid")?)
                        .map_err(|_| "status range")?,
                ),
                protocol: std::borrow::Cow::Borrowed(b"HTTP/1.1"),
                headers: howned("response_headers")?,
                body: std::borrow::Cow::Owned(sb),
            };
            let mut tx = engine.transaction(&inp);
            let mut stages = Vec::new();
            let mut intercepted = false;
            let mut phase_failure = None;
            for (phase, name) in [
                (Phase::Connection, "connection"),
                (Phase::Uri, "uri"),
                (Phase::RequestHeaders, "request_headers"),
                (Phase::RequestBody, "request_body"),
                (Phase::ResponseHeaders, "response_headers"),
                (Phase::ResponseBody, "response_body"),
                (Phase::Logging, "logging"),
            ] {
                if let Err(e) = tx.process_phase(phase) {
                    phase_failure = Some(
                        json!({"kind":format!("{:?}",e.kind),"context":e.context,"raw_detail":e.to_string(),"phase":name,"transaction":i}),
                    );
                    stages.push(json!({"phase":name,"status":"failed"}));
                    let failed_at = stages.len();
                    for (_, later) in [
                        (Phase::Connection, "connection"),
                        (Phase::Uri, "uri"),
                        (Phase::RequestHeaders, "request_headers"),
                        (Phase::RequestBody, "request_body"),
                        (Phase::ResponseHeaders, "response_headers"),
                        (Phase::ResponseBody, "response_body"),
                        (Phase::Logging, "logging"),
                    ]
                    .iter()
                    .skip(failed_at)
                    {
                        stages.push(json!({"phase":later,"status":"not_executed"}));
                    }
                    break;
                }
                let iv = tx.take_intervention();
                intercepted |= iv.is_some();
                stages.push(json!({"phase":name,"intervention":iv.map(|x|format!("{x:?}"))}));
                if intercepted && name != "logging" {
                    break;
                }
            }
            let logs:Vec<_>=tx.state().server_logs().map(|l|json!({"id":l.id,"message":String::from_utf8_lossy(&l.message),"message_bytes":l.message,"disruptive":l.disruptive,"audit_log":l.audit_log,"data":l.data.as_ref().map(|x|String::from_utf8_lossy(x).to_string()),"data_bytes":l.data,"severity":l.severity,"tags":l.tags})).collect();
            outs.push(json!({"stage_id":format!("{}#{i}:derived",id.as_str().unwrap_or("scenario")),"stage_id_provenance":"derived from scenario id and transaction index; input has no stage_id","ordinal":i,"status":inp.response.status,"status_provenance":"input response status; not host response status","intercepted":intercepted,"stages":stages,"server_logs":logs,"audit_messages":[],"audit_messages_status":"pending","execution_error":phase_failure.clone()}));
            if let Some(error) = phase_failure {
                for (j, _) in ts.iter().enumerate().skip(i + 1) {
                    outs.push(json!({"stage_id":format!("{}#{j}:derived",id.as_str().unwrap_or("scenario")),"stage_id_provenance":"derived from scenario id and transaction index; input has no stage_id","ordinal":j,"execution_status":"not_executed","reason":"prior transaction phase failed"}));
                }
                return Ok(
                    json!({"id":id,"load":{"status":"accepted"},"transaction_count":outs.len(),"transactions":outs,"execution_error":error,"observer_status":"partial_engine_execution"}),
                );
            }
        }
        Ok(
            json!({"id":id,"load":{"status":"accepted"},"transaction_count":outs.len(),"transactions":outs,"observer_status":"partial_engine_execution"}),
        )
    })();
    result.unwrap_or_else(|failure| {
        let (status, detail) = match failure {
            Failure::Load(e) => ("rejected", json!({"kind":format!("{:?}",e.kind),"display":e.to_string(),"context":e.context,"span":e.span.map(|s|json!({"source":s.source,"start":s.start,"end":s.end})),"source":std::error::Error::source(&e).map(ToString::to_string)})),
            Failure::Other(e) => ("unsupported", json!(e)),
        };
        json!({"id":id,"load":{"status":status,"outcome":"execution_or_preflight_not_completed","detail":detail},"transaction_count":0,"transactions":[],"observer_status":"partial_engine_execution"})
    })
}
fn main() -> ExitCode {
    let mut a = env::args_os().skip(1);
    let Some(path) = a.next() else {
        eprintln!("usage: candidate-observer TRUSTED_RULE_FILE");
        return ExitCode::FAILURE;
    };
    let rules = path;
    if a.next().is_some() {
        eprintln!("unexpected argument");
        return ExitCode::FAILURE;
    }
    let s = match fs::read_to_string(rules) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rules: {e}");
            return ExitCode::FAILURE;
        }
    };
    for (line_index, line) in io::stdin().lock().lines().enumerate() {
        let out=line.ok().and_then(|x|serde_json::from_str::<Value>(&x).ok()).map_or_else(||json!({"id":null,"input_line":line_index+1,"load":{"status":"unsupported","outcome":"invalid_json","detail":{"kind":"json_syntax","message":"input row is not valid JSON"}},"transaction_count":0,"transactions":[],"observer_status":"not_processed"}),|v| run(v,&s));
        println!("{out}")
    }
    ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
    fn synthetic(method: &str) -> Value {
        json!({"v":1,"id":"scenario","rules":"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:41,phase:1,pass,log,msg:'post'\"","probes":[],"transactions":[{"client_ip":"127.0.0.1","server_ip":"127.0.0.1","method":method,"uri":"/","version":"1.1","protocol":"http","request_body":[],"response_body":[],"request_headers":[],"response_headers":[],"client_port":1234,"server_port":80,"status":200,"wait_ms":0}]})
    }
    #[test]
    fn batch_valid_malformed_and_fresh_scenario_isolated() {
        let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:41,phase:1,pass,log,msg:'post'\"";
        let mut first = synthetic("POST");
        let mut second_tx = first["transactions"][0].clone();
        second_tx["method"] = json!("GET");
        first["transactions"]
            .as_array_mut()
            .unwrap()
            .push(second_tx);
        let first_out = run(first, rules);
        assert_eq!(first_out["load"]["status"], "accepted");
        assert_eq!(first_out["transactions"].as_array().unwrap().len(), 2);
        assert_eq!(
            first_out["transactions"][0]["server_logs"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(
            first_out["transactions"][1]["server_logs"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        let mut malformed = synthetic("POST");
        malformed["transactions"][0]["request_body"] = json!([256]);
        assert_eq!(run(malformed, rules)["load"]["status"], "unsupported");
        let fresh = run(synthetic("POST"), rules);
        assert_eq!(fresh["load"]["status"], "accepted");
        assert_eq!(
            fresh["transactions"][0]["server_logs"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }
    #[test]
    fn source_engine_runs_headers_and_logging() {
        let e=Engine::compile_source(0,b"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,pass,log,msg:'post'\"").unwrap();
        let i = TransactionInput {
            request: RequestInput::borrowed(b"POST", b"/", b""),
            ..Default::default()
        };
        let mut t = e.transaction(&i);
        t.process_phase(Phase::RequestHeaders).unwrap();
        t.process_phase(Phase::Logging).unwrap();
        assert_eq!(t.state().server_logs().count(), 1);
    }
    #[test]
    fn disruptive_intervention_is_taken_before_logs_and_control_continues() {
        let make = |action: &str| {
            let source = format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:2,phase:1,{action},log,msg:'synthetic'\""
            );
            Engine::compile_source(0, source.as_bytes()).unwrap()
        };
        let denied = make("deny,status:403");
        let input = TransactionInput {
            request: RequestInput::borrowed(b"POST", b"/safe", b""),
            ..Default::default()
        };
        let mut tx = denied.transaction(&input);
        tx.process_phase(Phase::RequestHeaders).unwrap();
        let intervention = tx.take_intervention();
        assert!(intervention.is_some());
        assert_eq!(tx.state().status, Some(403));
        assert_eq!(tx.state().server_logs().count(), 0);
        let control = make("pass");
        let mut tx = control.transaction(&input);
        tx.process_phase(Phase::RequestHeaders).unwrap();
        assert!(tx.take_intervention().is_none());
        assert_eq!(tx.state().server_logs().count(), 1);
    }
    #[test]
    fn rejects_bad_required_fields_and_octet_ranges_before_execution() {
        let good = json!({"client_ip":"127.0.0.1","server_ip":"127.0.0.1","method":"GET","uri":"/","version":"1.1","protocol":"http","request_body":[],"response_body":[],"request_headers":[],"response_headers":[],"client_port":80,"server_port":80,"status":200,"wait_ms":0});
        assert!(validate_transaction(&good, 0).is_ok());
        let mut bad = good.clone();
        bad["status"] = json!(70000);
        assert!(
            validate_transaction(&bad, 1)
                .unwrap_err()
                .contains("status")
        );
        let mut bad = good.clone();
        bad["request_body"] = json!([256]);
        assert!(
            validate_transaction(&bad, 2)
                .unwrap_err()
                .contains("request_body")
        );
        let mut bad = good;
        bad["wait_ms"] = json!(-1);
        assert!(
            validate_transaction(&bad, 3)
                .unwrap_err()
                .contains("wait_ms")
        );
    }

    #[test]
    fn preflights_id_unknown_fields_and_wait_before_any_execution() {
        let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:41,phase:1,pass,log,msg:'post'\"";
        let mut no_id = synthetic("POST");
        no_id.as_object_mut().unwrap().remove("id");
        assert_eq!(run(no_id, rules)["load"]["status"], "unsupported");
        let mut unknown = synthetic("POST");
        unknown["transactions"][0]["surprise"] = json!(true);
        assert_eq!(run(unknown, rules)["load"]["status"], "unsupported");
        let mut delayed = synthetic("POST");
        let second = delayed["transactions"][0].clone();
        delayed["transactions"].as_array_mut().unwrap().push(second);
        delayed["transactions"][1]["wait_ms"] = json!(1);
        delayed["transactions"][0]["method"] = json!("GET");
        let result = run(delayed, rules);
        assert_eq!(result["load"]["status"], "unsupported");
        assert_eq!(result["transaction_count"], 0);
    }

    #[test]
    fn phase_error_preserves_completed_observations_and_marks_remaining_work() {
        let rules = concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:51,phase:5,pass,log,msg:'first complete'\"\n",
            "SecRule REQUEST_HEADERS:X-Offline \"@rbl offline.test\" \"id:52,phase:2,pass,log,msg:'offline lookup'\"\n",
        );
        let mut scenario = synthetic("GET");
        scenario["rules"] = json!(rules);
        let mut failing = scenario["transactions"][0].clone();
        failing["method"] = json!("POST");
        failing["request_headers"] = json!([[b"X-Offline".to_vec(), b"mail.example".to_vec()]]);
        let later = scenario["transactions"][0].clone();
        scenario["transactions"] = json!([scenario["transactions"][0].clone(), failing, later]);

        let observed = run(scenario, rules);
        assert_eq!(observed["load"]["status"], "accepted");
        assert_eq!(observed["transactions"].as_array().unwrap().len(), 3);

        let completed = &observed["transactions"][0];
        assert_eq!(completed["ordinal"], 0);
        assert_eq!(completed["stages"][6]["phase"], "logging");
        assert_eq!(completed["server_logs"][0]["message"], "first complete");

        let failed = &observed["transactions"][1];
        assert_eq!(failed["ordinal"], 1);
        assert_eq!(failed["execution_error"]["transaction"], 1);
        assert_eq!(failed["execution_error"]["phase"], "request_body");
        assert_eq!(failed["execution_error"]["kind"], "Capability");
        assert!(
            failed["execution_error"]["raw_detail"]
                .as_str()
                .unwrap()
                .contains("offline record snapshot")
        );
        assert_eq!(failed["stages"][3]["status"], "failed");
        for later_phase in 4..7 {
            assert_eq!(failed["stages"][later_phase]["status"], "not_executed");
        }
        assert!(failed["server_logs"].as_array().unwrap().is_empty());

        let not_run = &observed["transactions"][2];
        assert_eq!(not_run["ordinal"], 2);
        assert_eq!(not_run["execution_status"], "not_executed");
        assert!(not_run.get("server_logs").is_none());
        assert!(not_run.get("stages").is_none());
    }
}
