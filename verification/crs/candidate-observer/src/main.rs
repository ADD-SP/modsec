//! Runs bounded v1 synthetic records against a source-built engine.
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
    Some(
        v.as_array()?
            .iter()
            .map(|x| u8::try_from(x.as_u64()?).ok())
            .collect::<Option<Vec<_>>>()?,
    )
}
fn run(v: Value, trusted: &str) -> Value {
    let id = v.get("id").cloned().unwrap_or(Value::Null);
    let result = (|| -> Result<Value, String> {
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
        let engine =
            Engine::compile_source(0, trusted.as_bytes()).map_err(|e| format!("rejected: {e}"))?;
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
                return Err(format!("transaction {i}: version/protocol unsupported"));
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
            req.protocol = std::borrow::Cow::Owned(proto.to_vec());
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
                protocol: std::borrow::Cow::Owned(proto.to_vec()),
                headers: howned("response_headers")?,
                body: std::borrow::Cow::Owned(sb),
            };
            let mut tx = engine.transaction(&inp);
            let mut stages = Vec::new();
            let mut intercepted = false;
            for (phase, name) in [
                (Phase::RequestHeaders, "request_headers"),
                (Phase::RequestBody, "request_body"),
                (Phase::ResponseHeaders, "response_headers"),
                (Phase::ResponseBody, "response_body"),
                (Phase::Logging, "logging"),
            ] {
                tx.process_phase(phase).map_err(|e| e.to_string())?;
                let iv = tx.take_intervention();
                intercepted |= iv.is_some();
                stages.push(json!({"phase":name,"intervention":iv.map(|x|format!("{x:?}"))}));
                if intercepted && name != "logging" {
                    break;
                }
            }
            let logs:Vec<_>=tx.state().server_logs().map(|l|json!({"id":l.id,"message":String::from_utf8_lossy(&l.message),"disruptive":l.disruptive,"audit_log":l.audit_log,"data":l.data.as_ref().map(|x|String::from_utf8_lossy(x).to_string()),"severity":l.severity,"tags":l.tags})).collect();
            outs.push(json!({"stage_id":format!("{}#{i}:derived",id.as_str().unwrap_or("scenario")),"status":inp.response.status,"intercepted":intercepted,"stages":stages,"server_logs":logs,"audit_messages":[],"audit_messages_status":"pending"}));
        }
        Ok(
            json!({"id":id,"load":{"status":"accepted"},"transactions":outs,"observer_status":"partial_engine_execution"}),
        )
    })();
    result.unwrap_or_else(|e|json!({"id":id,"load":{"status":"unsupported","reason":e},"transactions":[],"observer_status":"partial_engine_execution"}))
}
fn main() -> ExitCode {
    let mut a = env::args_os().skip(1);
    let Some(path) = a.next() else {
        eprintln!("usage: candidate-observer ENGINE_WORKSPACE TRUSTED_RULE_FILE");
        return ExitCode::FAILURE;
    };
    let Some(rules) = a.next() else {
        eprintln!("trusted rule file required");
        return ExitCode::FAILURE;
    };
    if a.next().is_some() {
        return ExitCode::FAILURE;
    }
    let root = path;
    let _ = root;
    let s = match fs::read_to_string(rules) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("rules: {e}");
            return ExitCode::FAILURE;
        }
    };
    for line in io::stdin().lock().lines() {
        let out=line.ok().and_then(|x|serde_json::from_str(&x).ok()).map_or_else(||json!({"load":{"status":"unsupported","reason":"invalid JSON"},"transactions":[]}),|v|run(v,&s));
        println!("{out}")
    }
    ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
