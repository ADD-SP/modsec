//! Candidate-side runner for the explicitly supported regression subset.
//! Unsupported official fields remain in the source record and are not asserted.
use modsec::{
    Engine,
    compile::ir::Phase,
    input::{Header, RequestInput, ResponseInput, TransactionInput},
    runtime::Intervention,
};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn required_bytes<'a>(value: &'a Value, key: &str) -> Result<&'a [u8], String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::as_bytes)
        .ok_or_else(|| format!("transaction field {key:?} must be a string"))
}

fn required_port(value: &Value, key: &str) -> Result<u16, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .ok_or_else(|| format!("transaction field {key:?} must be a u16"))
}

fn required_headers<'a>(value: &'a Value, key: &str) -> Result<Vec<Header<'a>>, String> {
    let headers = value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("transaction field {key:?} must be an array"))?;
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let pair = header
                .as_array()
                .filter(|pair| pair.len() == 2)
                .ok_or_else(|| format!("transaction field {key:?}[{index}] must be a pair"))?;
            let name = pair[0]
                .as_str()
                .ok_or_else(|| format!("transaction field {key:?}[{index}][0] must be a string"))?;
            let value = pair[1]
                .as_str()
                .ok_or_else(|| format!("transaction field {key:?}[{index}][1] must be a string"))?;
            Ok(Header::borrowed(name.as_bytes(), value.as_bytes()))
        })
        .collect()
}

fn run_transaction(
    engine: &Engine,
    case_id: &str,
    index: usize,
    tx: &Value,
) -> Result<Value, String> {
    let (transaction_id, transaction_id_source) = match tx.get("id").and_then(Value::as_str) {
        Some(transaction_id) => (transaction_id.to_owned(), "input"),
        None => (format!("{case_id}#transaction-{index}"), "case_index"),
    };
    let method = required_bytes(tx, "method")?;
    let uri = required_bytes(tx, "uri")?;
    let version = required_bytes(tx, "version")?;
    let request_body = required_bytes(tx, "request_body")?;
    let response_body = required_bytes(tx, "response_body")?;
    let client_ip = required_bytes(tx, "client_ip")?;
    let server_ip = required_bytes(tx, "server_ip")?;
    let protocol = required_bytes(tx, "protocol")?;
    let response_status = tx
        .get("status")
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .filter(|value| (100..=999).contains(value))
        .ok_or_else(|| "transaction field \"status\" must be an HTTP status integer".to_owned())?;
    let client_port = required_port(tx, "client_port")?;
    let server_port = required_port(tx, "server_port")?;
    let request_headers = required_headers(tx, "request_headers")?;
    let response_headers = required_headers(tx, "response_headers")?;
    let mut request = RequestInput {
        method: std::borrow::Cow::Borrowed(method),
        uri: std::borrow::Cow::Borrowed(uri),
        protocol: std::borrow::Cow::Borrowed(version),
        headers: request_headers,
        body: std::borrow::Cow::Borrowed(request_body),
        ..Default::default()
    };
    request.set_endpoints(client_ip, client_port, server_ip, server_port);
    let input = TransactionInput {
        request,
        response: ResponseInput {
            status: Some(response_status),
            protocol: std::borrow::Cow::Borrowed(protocol),
            headers: response_headers,
            body: std::borrow::Cow::Borrowed(response_body),
        },
    };

    let mut transaction = engine.transaction_with_id(&input, transaction_id.as_bytes());
    let mut stages = Vec::new();
    let mut logged_count = 0;
    let mut phase_errors = Vec::new();
    for phase in [
        Phase::RequestHeaders,
        Phase::RequestBody,
        Phase::ResponseHeaders,
        Phase::ResponseBody,
    ] {
        let phase_error = transaction.process_phase(phase).err().map(|error| error.to_string());
        let intervention = transaction
            .take_intervention()
            .map(|intervention| match intervention {
                Intervention::Deny(status) => json!({"type":"deny","status":status}),
                Intervention::Redirect(target) => json!({
                    "type":"redirect",
                    "target_bytes":target,
                    "target_display":String::from_utf8_lossy(&target)
                }),
            });
        let all_logs: Vec<Value> = transaction
            .state()
            .server_logs()
            .map(|log| {
                json!({
                    "message": String::from_utf8_lossy(&log.message),
                    "rule_id": log.id,
                    "disruptive": log.disruptive
                })
            })
            .collect();
        let server_logs = all_logs.into_iter().skip(logged_count).collect::<Vec<_>>();
        logged_count += server_logs.len();
        stages.push(json!({
            "stage": format!("{phase:?}"),
            "intervention": intervention,
            "status": transaction.state().status,
            "server_logs": server_logs,
            "error": phase_error
        }));
        if let Some(error) = phase_error {
            phase_errors.push(json!({"phase": format!("{phase:?}"), "display": error}));
            break;
        }
        if intervention.is_some() {
            break;
        }
    }
    Ok(json!({
        "id": transaction_id,
        "id_source": transaction_id_source,
        "status": if phase_errors.is_empty() { "observed" } else { "execution_error" },
        "stages": stages,
        "errors": phase_errors,
        "unsupported": ["audit_expected", "debug_log", "error_log", "other expected fields"]
    }))
}

fn run(row: &Value) -> Value {
    let id = row.get("id").and_then(Value::as_str);
    let result = (|| -> Result<Value, String> {
        let id = id.ok_or("case field \"id\" must be a string")?;
        let rules = row
            .get("rules")
            .and_then(Value::as_str)
            .ok_or("case field \"rules\" must be a string")?;
        let txs = row
            .get("transactions")
            .and_then(Value::as_array)
            .ok_or("missing transactions")?;
        if txs.is_empty() {
            return Err("empty transactions".to_owned());
        }
        // One immutable engine/configuration is shared by every ordered transaction.
        let engine =
            Engine::compile_source(1, rules.as_bytes()).map_err(|error| error.to_string())?;
        let observations = txs
            .iter()
            .enumerate()
            .map(|(index, tx)| {
                run_transaction(&engine, id, index, tx)
                    .map_err(|error| format!("transaction[{index}]: {error}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({
            "status": "observed",
            "provenance": {
                "executor": "candidate-regression-runner",
                "transport": "jsonl-stdin-stdout",
                "transaction_count": observations.len()
            },
            "transactions": observations,
            "unsupported": ["audit_expected", "debug_log", "error_log", "other expected fields"]
        }))
    })();
    match result {
        Ok(observation) => {
            json!({"id":id,"observation":observation,"original":row.get("original")})
        }
        Err(error) => {
            json!({"id":id,"observation":{"status":"execution_error","errors":[{"display":error}]},"original":row.get("original")})
        }
    }
}

fn failure(index: usize, message: impl std::fmt::Display) -> Value {
    json!({"observation":{"status":"execution_error","errors":[{"display":format!("JSONL line[{index}]: {message}")}]}})
}

fn run_reader<R: BufRead, W: Write>(reader: R, mut output: W) -> io::Result<()> {
    let mut lines = reader.lines();
    let mut index = 0;
    loop {
        let line = match lines.next() {
            None => return Ok(()),
            Some(Ok(line)) => line,
            Some(Err(error)) => {
                writeln!(output, "{}", failure(index, format!("read error: {error}")))?;
                return Err(error);
            }
        };
        let result =
            std::panic::catch_unwind(|| serde_json::from_str::<Value>(&line).map(|row| run(&row)));
        let out = match result {
            Ok(Ok(out)) => out,
            Ok(Err(error)) => failure(index, format!("invalid JSON: {error}")),
            Err(_) => failure(index, "runner panic"),
        };
        writeln!(output, "{out}")?;
        index += 1;
    }
}

fn main() {
    if let Err(error) = run_reader(io::stdin().lock(), io::stdout().lock()) {
        eprintln!("candidate regression JSONL input failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    use modsec::{
        ast::RuleSetAst,
        extension::{Action, ActionFactory, ExtensionError, MutationContext},
        registry::RegistryBuilder,
        seclang,
    };

    struct FailureActionFactory;
    impl ActionFactory for FailureActionFactory {
        fn compile(&self, _: &[u8]) -> Result<Box<dyn Action>, ExtensionError> {
            Ok(Box::new(FailureAction))
        }
    }
    struct FailureAction;
    impl Action for FailureAction {
        fn execute(&self, _: &mut dyn MutationContext) -> Result<(), ExtensionError> {
            Err(ExtensionError::new("synthetic action failure"))
        }
    }

    #[test]
    fn real_phase_failure_retains_observations_from_actual_transaction() {
        let source = b"SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:701,phase:1,pass,log,msg:'prior request headers'\"\nSecRule REQUEST_BODY \"@streq payload\" \"id:702,phase:2,pass,failaction\"\nSecRule RESPONSE_BODY \"@streq later\" \"id:703,phase:4,pass,log,msg:'must not run'\"";
        let ast: RuleSetAst = seclang::parse(1, source).expect("synthetic rules parse");
        let mut builder = RegistryBuilder::new();
        builder.action("failaction", FailureActionFactory).expect("register action");
        let engine = Engine::compile_with(&ast, builder.build()).expect("synthetic engine compiles");
        let tx = json!({
            "id":"phase-failure", "method":"GET", "uri":"/synthetic", "version":"1.1",
            "request_body":"payload", "response_body":"later", "client_ip":"127.0.0.1",
            "server_ip":"127.0.0.1", "protocol":"HTTP/1.1", "status":200,
            "client_port":1234, "server_port":80, "request_headers":[], "response_headers":[]
        });

        let observation = run_transaction(&engine, "phase-failure", 0, &tx).expect("valid transaction");
        assert_eq!(observation["status"], "execution_error");
        assert_eq!(observation["errors"].as_array().unwrap().len(), 1);
        assert_eq!(observation["errors"][0]["phase"], "RequestBody");
        assert!(observation["errors"][0]["display"].as_str().unwrap().contains("synthetic action failure"));
        let stages = observation["stages"].as_array().unwrap();
        assert_eq!(stages.len(), 2);
        assert_eq!(stages[0]["stage"], "RequestHeaders");
        assert_eq!(stages[1]["stage"], "RequestBody");
        assert!(stages[1]["error"].as_str().unwrap().contains("synthetic action failure"));
        let logs = stages[0]["server_logs"].as_array().unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0]["message"], "prior request headers");
        assert_eq!(logs[0]["rule_id"], json!(b"701"));
        assert!(stages[1]["server_logs"].as_array().unwrap().is_empty());
        assert!(stages.iter().all(|stage| stage["stage"] != "ResponseBody"));
    }

    struct BrokenReader {
        sent: bool,
    }
    impl Read for BrokenReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.sent {
                Err(io::Error::other("injected failure"))
            } else {
                self.sent = true;
                buf[0] = b' ';
                Ok(1)
            }
        }
    }
    impl BufRead for BrokenReader {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            if self.sent {
                Err(io::Error::other("injected failure"))
            } else {
                self.sent = true;
                Ok(b"\n")
            }
        }
        fn consume(&mut self, _: usize) {}
    }

    #[test]
    fn accounts_for_invalid_and_empty_lines_then_processes_valid_line() {
        let mut output = Vec::new();
        let valid = r#"{"id":"synthetic-valid","rules":"SecRuleEngine On","transactions":[{"method":"GET","uri":"/","version":"1.1","request_body":"","response_body":"","client_ip":"127.0.0.1","server_ip":"127.0.0.1","protocol":"HTTP/1.1","status":200,"client_port":1234,"server_port":80,"request_headers":[],"response_headers":[]}]}"#;
        let input = format!("not-json\n\n{valid}\n");
        run_reader(input.as_bytes(), &mut output).unwrap();
        let rows: Vec<Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(rows.len(), 3);
        for (index, row) in rows[..2].iter().enumerate() {
            assert_eq!(row["observation"]["status"], "execution_error");
            assert!(
                row["observation"]["errors"][0]["display"]
                    .as_str()
                    .unwrap()
                    .contains(&format!("line[{index}]"))
            );
        }
        assert_eq!(rows[2]["id"], "synthetic-valid");
        assert_eq!(rows[2]["observation"]["status"], "observed");
    }

    #[test]
    fn reports_injected_read_error_instead_of_treating_it_as_eof() {
        let mut output = Vec::new();
        let result = run_reader(BrokenReader { sent: false }, &mut output);
        assert!(result.is_err());
        let rows: Vec<Value> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let row = rows.last().unwrap();
        assert!(
            row["observation"]["errors"][0]["display"]
                .as_str()
                .unwrap()
                .contains("read error")
        );
    }
}
