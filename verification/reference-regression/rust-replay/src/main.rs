//! Local source-indexed replay adapter. Input is hex framed by the Python corpus
//! driver; it is deliberately separate from the production engine.
use modsec::{
    DebugObservation, DebugObservationLevel, Engine, Header, Observer, Outcome, PhaseEvent, Request,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct DebugCapture(Arc<Mutex<String>>);
impl Observer for DebugCapture {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, event: DebugObservation<'_>) {
        if let Ok(mut text) = self.0.lock() {
            text.push_str(&format!("[{}] {}\n", event.level, event.event));
        }
    }
}
use std::io::{self, BufRead};

fn decode(s: &str) -> Result<Vec<u8>, &'static str> {
    if !s.len().is_multiple_of(2) {
        return Err("invalid_hex_length");
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "invalid_hex"))
        .collect()
}
fn read_bytes<'a>(it: &mut impl Iterator<Item = &'a str>) -> Result<Vec<u8>, &'static str> {
    decode(it.next().ok_or("missing_frame_field")?)
}
fn read_optional<'a>(
    it: &mut impl Iterator<Item = &'a str>,
) -> Result<Option<Vec<u8>>, &'static str> {
    let value = it.next().ok_or("missing_frame_field")?;
    if value == "-" {
        return Ok(None);
    }
    decode(value.strip_prefix('+').ok_or("invalid_optional_field")?).map(Some)
}
#[derive(Debug)]
enum ReplayError {
    Frame(String),
    Load(String),
    Execution(String),
}

fn process(line: &str) -> String {
    process_with_debug(line, false)
}

fn process_with_debug(line: &str, capture_debug: bool) -> String {
    let capture = DebugCapture::default();
    let result = (|| -> Result<String, ReplayError> {
        let mut it = line.split('\t');
        let rule_count: usize = it
            .next()
            .ok_or_else(|| ReplayError::Frame("missing_rule_count".to_owned()))?
            .parse()
            .map_err(|_| ReplayError::Frame("invalid_rule_count".to_owned()))?;
        let mut rule_source = String::new();
        for index in 0..rule_count {
            let rule = String::from_utf8(
                read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?,
            )
            .map_err(|_| ReplayError::Frame("rule_not_utf8".to_owned()))?;
            if index != 0 {
                rule_source.push('\n');
            }
            rule_source.push_str(&rule);
        }
        if rule_count != 0 {
            rule_source.push('\n');
        }
        let rules = rule_source;
        let method = read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let uri = read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let n: usize = it
            .next()
            .ok_or_else(|| ReplayError::Frame("missing_header_count".to_owned()))?
            .parse()
            .map_err(|_| ReplayError::Frame("invalid_header_count".to_owned()))?;
        let mut names = Vec::new();
        let mut values = Vec::new();
        for _ in 0..n {
            names.push(read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?);
            values.push(read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?);
        }
        let remote_addr = read_optional(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let remote_port = read_optional(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let server_addr = read_optional(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let server_port = read_optional(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let http_version = read_optional(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let body_present = match it.next() {
            Some("0") => false,
            Some("1") => true,
            Some(_) => return Err(ReplayError::Frame("invalid_body_presence".to_owned())),
            None => return Err(ReplayError::Frame("missing_body_presence".to_owned())),
        };
        let body = read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?;
        let status = parse_count(it.next(), "response_status")?;
        let response_protocol = parse_optional_hex(it.next(), "response_protocol")?;
        let response_headers_count = parse_count(it.next(), "response_header_count")?;
        let mut response_names = Vec::new();
        let mut response_values = Vec::new();
        if let Some(count) = response_headers_count {
            for _ in 0..count {
                response_names
                    .push(read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?);
                response_values
                    .push(read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?);
            }
        }
        let response_body_count = parse_count(it.next(), "response_body_count")?;
        let mut response_chunks = Vec::new();
        if let Some(count) = response_body_count {
            for _ in 0..count {
                response_chunks
                    .push(read_bytes(&mut it).map_err(|e| ReplayError::Frame(e.to_owned()))?);
            }
        }
        if it.next().is_some() {
            return Err(ReplayError::Frame("trailing_frame_data".to_owned()));
        }
        let headers: Vec<Header<'_>> = names
            .iter()
            .zip(&values)
            .map(|(name, value)| Header { name, value })
            .collect();
        let response_headers: Vec<Header<'_>> = response_names
            .iter()
            .zip(&response_values)
            .map(|(name, value)| Header { name, value })
            .collect();
        let response_body: Vec<u8> = response_chunks.into_iter().flatten().collect();
        let ruleset = Engine.load(&rules).map_err(|e| {
            ReplayError::Load(format!(
                "attempted=load;completed=;skipped=request_headers,request_body,response_headers,response_body,logging;reason={e}"
            ))
        })?;
        let mut request = Request::with_uri(&method, &uri).with_headers(&headers);
        if let Some(value) = remote_addr.as_deref() {
            request = request.with_remote_addr(value);
        }
        if let Some(value) = remote_port.as_deref() {
            request = request.with_remote_port(value);
        }
        if let Some(value) = server_addr.as_deref() {
            request = request.with_server_addr(value);
        }
        if let Some(value) = server_port.as_deref() {
            request = request.with_server_port(value);
        }
        if let Some(value) = http_version.as_deref() {
            request = request.with_protocol(value);
        }
        if body_present {
            request = request.with_request_body(&body);
        }
        if let Some(status) = status {
            if !(100..=999).contains(&status) {
                return Err(ReplayError::Frame("invalid_response_status".to_owned()));
            }
            request = request.with_response_status(status as u16);
        }
        if let Some(protocol) = response_protocol.as_deref() {
            request = request.with_response_protocol(protocol);
        }
        if response_headers_count.is_some() {
            request = request.with_response_headers(&response_headers);
        }
        if response_body_count.is_some() {
            request = request.with_response_body(&response_body);
        }
        let ruleset = if capture_debug {
            ruleset
                .with_phase_observer(capture.clone())
                .with_debug_observation_level(DebugObservationLevel::RuleProcessing)
        } else {
            ruleset
        };
        let mut tx = ruleset.transaction(request);
        fn describe(outcome: Outcome) -> String {
            match outcome {
                Outcome::Continue => "continue".to_owned(),
                // Keep an outcome atomic: commas are part of the deny payload,
                // never delimiters between stage observations.
                Outcome::Deny { status, rule_id } => {
                    format!("deny(status={status};rule_id={rule_id})")
                }
                Outcome::Redirect {
                    status,
                    rule_id,
                    path,
                } => {
                    format!(
                        "redirect(status={status};rule_id={rule_id};path_hex={})",
                        path.as_bytes()
                            .iter()
                            .map(|byte| format!("{byte:02x}"))
                            .collect::<String>()
                    )
                }
                Outcome::RequestBodyRejected { status } => {
                    format!("request_body_rejected(status={status})")
                }
                Outcome::ResponseBodyRejected { status } => {
                    format!("response_body_rejected(status={status})")
                }
            }
        }
        let mut stages = Vec::new();
        // Invoke stages in order. Do not eagerly build an array of Results:
        // that evaluates every phase even after an earlier phase errored.
        let mut failed_stage = None;
        let mut run_stage = |name: &str, result: Result<Outcome, _>| match result {
            Ok(outcome) => {
                stages.push(format!("{name}={}", describe(outcome)));
                Ok(())
            }
            Err(error) => {
                failed_stage = Some(format!("{name}:{error}"));
                Err(())
            }
        };
        let failed = run_stage("request_headers", tx.process_request_headers()).is_err()
            || run_stage("request_body", tx.process_request_body()).is_err()
            || run_stage("response_headers", tx.process_response_headers()).is_err()
            || run_stage("response_body", tx.process_response_body()).is_err()
            || run_stage("logging", tx.process_logging()).is_err();
        if failed {
            let failed = failed_stage.unwrap_or_else(|| "unknown_stage_error".to_owned());
            let completed = stages.join("|");
            let completed_hex = completed
                .as_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            let attempted = failed.split(':').next().unwrap_or("unknown");
            let remaining = [
                "request_headers",
                "request_body",
                "response_headers",
                "response_body",
                "logging",
            ];
            let skipped = remaining
                .iter()
                .skip_while(|name| **name != attempted)
                .skip(1)
                .copied()
                .collect::<Vec<_>>()
                .join(",");
            return Err(ReplayError::Execution(format!(
                "attempted={attempted};completed_hex={completed_hex};failed={failed};skipped={skipped}"
            )));
        }
        let accepted = !stages.iter().any(|stage| stage.contains("=deny("));
        Ok(format!("accepted={accepted};stages={}", stages.join("|")))
    })();
    let output = match result {
        Ok(s) => format!("observed\t{s}"),
        Err(ReplayError::Frame(e)) => format!("frame_error\t{e}"),
        Err(ReplayError::Load(e)) => format!("load_error\t{e}"),
        Err(ReplayError::Execution(e)) => format!("execution_error\t{e}"),
    };
    if capture_debug {
        match capture.0.lock() {
            Ok(text) => format!(
                "{output}\t{}",
                text.as_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            ),
            Err(_) => "frame_error\tdebug_capture_poisoned\t".to_owned(),
        }
    } else {
        output
    }
}

fn parse_count(value: Option<&str>, field: &str) -> Result<Option<usize>, ReplayError> {
    let value = value.ok_or_else(|| ReplayError::Frame(format!("missing_{field}")))?;
    let signed: i64 = value
        .parse()
        .map_err(|_| ReplayError::Frame(format!("invalid_{field}")))?;
    if signed == -1 {
        Ok(None)
    } else if signed < 0 {
        Err(ReplayError::Frame(format!("invalid_{field}")))
    } else {
        usize::try_from(signed)
            .map(Some)
            .map_err(|_| ReplayError::Frame(format!("invalid_{field}")))
    }
}

fn parse_optional_hex(value: Option<&str>, field: &str) -> Result<Option<Vec<u8>>, ReplayError> {
    let value = value.ok_or_else(|| ReplayError::Frame(format!("missing_{field}")))?;
    if value == "-" {
        Ok(None)
    } else if let Some(hex) = value.strip_prefix('+') {
        decode(hex)
            .map(Some)
            .map_err(|error| ReplayError::Frame(error.to_owned()))
    } else {
        Err(ReplayError::Frame(format!("invalid_{field}")))
    }
}

/// Replay a line-oriented batch without sharing transaction state. Each input line
/// is one independent case; output order and cardinality equal input order.
fn main() {
    let capture_debug = std::env::args().nth(1).as_deref() == Some("--debug-observations");
    for line in io::stdin().lock().lines() {
        match line {
            Ok(s) => println!(
                "{}",
                if capture_debug {
                    process_with_debug(&s, true)
                } else {
                    process(&s)
                }
            ),
            Err(_) => break,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::process;
    fn frame(r: &str, m: &str) -> String {
        format!(
            "1\t{}\t{}\t{}\t0\t-\t-\t-\t-\t-\t0\t\t-1\t-\t-1\t-1",
            r.as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            m.as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "2f"
        )
    }
    #[test]
    fn opt_in_debug_preserves_legacy_and_error_framing() {
        let input = frame("SecRuleEngine On\nSecDebugLogLevel 9", "GET");
        let legacy = process(&input);
        let captured = super::process_with_debug(&input, true);
        let (observed, hex) = captured.rsplit_once('\t').unwrap();
        assert_eq!(observed, legacy);
        let text = String::from_utf8(super::decode(hex).unwrap()).unwrap();
        assert!(!text.is_empty());
        assert!(super::process_with_debug("invalid", true).starts_with("frame_error\t"));
    }

    #[test]
    fn positive_negative_and_reused_rule_identity() {
        let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";
        assert!(
            process(&frame(rules, "GET")).contains("accepted=true;stages=request_headers=continue")
        );
        let out = process(&frame(rules, "POST"));
        assert!(
            out.contains("accepted=false;stages=request_headers=deny(status=403;rule_id=1001)")
        );
        assert!(
            process(&frame(rules, "GET")).contains("accepted=true;stages=request_headers=continue")
        );
    }
    #[test]
    fn malformed_and_bad_frame_are_errors() {
        assert!(process("1\tzz\t47\t2f\t0").starts_with("frame_error\tinvalid_hex"));
        assert!(
            process(
                "1\t53656352756c65456e67696e65204f6e\t47\t2f\t0\t-\t-\t-\t-\t-\t0\t\t-1\t-\t-1\t-1"
            )
            .starts_with("observed\t")
        );
        assert!(
            process("1\t00\t47\t2f\t0\t-\t-\t-\t-\t-\t0\t\t-1\t-\t-1\t-1")
                .starts_with("load_error\t")
        );
    }
    #[test]
    fn multiline_rules_and_separate_records_keep_framing() {
        let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"";
        let first = process(&frame(rules, "POST"));
        let second = process(&frame(rules, "GET"));
        assert!(
            first.contains("accepted=false;stages=request_headers=deny(status=403;rule_id=1001)")
        );
        assert!(second.contains("accepted=true;stages=request_headers=continue"));
    }

    #[test]
    fn synthetic_response_status_is_consumed_in_phase_three_and_result_is_effective() {
        let rules = "SecRuleEngine On\nSecRule RESPONSE_STATUS \"@streq 201\" \"id:77,phase:3,deny,status:418\"";
        let input = frame(rules, "GET")
            .split('\t')
            .take(12)
            .collect::<Vec<_>>()
            .join("\t");
        let mut input = input;
        input.push_str("\t201\t+485454502f322e30\t1\t582d436f6e74726f6c\t796573\t2\t61\t62");
        let output = process(&input);
        assert!(
            output.contains("response_headers=deny(status=418;rule_id=77)"),
            "{output}"
        );
        assert!(output.contains("response_body=continue"), "{output}");
        assert!(output.contains("accepted=false"), "{output}");
    }

    #[test]
    fn independently_absent_response_parts_are_allowed_and_truncation_is_rejected() {
        let base = frame("SecRuleEngine On", "GET")
            .split('\t')
            .take(12)
            .collect::<Vec<_>>()
            .join("\t");
        assert!(process(&format!("{base}\t200\t-\t-1\t-1")).starts_with("observed\t"));
        assert!(process(&format!("{base}\t-1\t-\t0\t-1")).starts_with("observed\t"));
        assert!(
            process(&format!("{base}\t200\t-\t0\t1"))
                .starts_with("frame_error\tmissing_frame_field")
        );
        assert!(
            process(&format!("{base}\t-1\tbad\t-1\t-1"))
                .starts_with("frame_error\tinvalid_response_protocol")
        );
    }
}
