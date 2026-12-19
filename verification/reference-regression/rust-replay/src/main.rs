//! Local source-indexed replay adapter. Input is hex framed by the Python corpus
//! driver; it is deliberately separate from the production engine.
use modsec::{
    DebugObservation, DebugObservationLevel, Engine, Header, LogDeliveryObservation, Observer,
    Outcome, PhaseEvent, Request, RuleMessage,
};
use std::sync::{Arc, Mutex};

// Match public variants rather than interpreting Display text. Nested typed causes
// remain intact in the separately hex-framed Debug observation.
fn severity_number(severity: modsec::Severity) -> i32 {
    use modsec::Severity;
    match severity {
        Severity::Emergency => 0,
        Severity::Alert => 1,
        Severity::Critical => 2,
        Severity::Error => 3,
        Severity::Warning => 4,
        Severity::Notice => 5,
        Severity::Info => 6,
        Severity::Debug => 7,
        Severity::Numeric(number) => number,
    }
}

fn transaction_error_type(error: &modsec::TransactionError) -> &'static str {
    use modsec::TransactionError;
    match error {
        TransactionError::UploadedFile(..) => "TransactionError::UploadedFile",
        TransactionError::DebugLog(..) => "TransactionError::DebugLog",
        TransactionError::Geo(..) => "TransactionError::Geo",
        TransactionError::ConfiguredAudit(..) => "TransactionError::ConfiguredAudit",
        TransactionError::RequestBodyUnavailable(..) => "TransactionError::RequestBodyUnavailable",
        TransactionError::RequestBodyBuffer(..) => "TransactionError::RequestBodyBuffer",
        TransactionError::State(..) => "TransactionError::State",
        TransactionError::Regex(..) => "TransactionError::Regex",
        TransactionError::InvalidTxSelector(..) => "TransactionError::InvalidTxSelector",
        TransactionError::InvalidAuditRelevantStatus(..) => {
            "TransactionError::InvalidAuditRelevantStatus"
        }
        TransactionError::RequestBodyProcessing(..) => "TransactionError::RequestBodyProcessing",
        TransactionError::Operator(..) => "TransactionError::Operator",
        TransactionError::OperatorFailure(..) => "TransactionError::OperatorFailure",
        TransactionError::Transformation(..) => "TransactionError::Transformation",
        TransactionError::TransformationFailure(..) => "TransactionError::TransformationFailure",
        TransactionError::Variable(..) => "TransactionError::Variable",
        TransactionError::Action(..) => "TransactionError::Action",
        TransactionError::ActionFailure(..) => "TransactionError::ActionFailure",
        TransactionError::DetectorBackend(..) => "TransactionError::DetectorBackend",
        TransactionError::VariableResolution(..) => "TransactionError::VariableResolution",
        TransactionError::ProcessClock(..) => "TransactionError::ProcessClock",
    }
}

#[derive(Clone, Debug, Default)]
struct DebugCapture(
    Arc<Mutex<String>>,
    Arc<Mutex<String>>,
    Arc<Mutex<Vec<(u8, RuleMessage)>>>,
    Arc<Mutex<String>>,
    Arc<Mutex<String>>,
    bool,
);
impl Observer for DebugCapture {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        if self.5
            && let Ok(mut host) = self.4.lock()
        {
            host.push_str(&format!(
                "log_delivery\t{}\t{}\n",
                event.phase,
                encode(format!("{event:?}").as_bytes())
            ));
        }
        if let Ok(mut deliveries) = self.2.lock() {
            deliveries.push((event.phase, event.message.clone()));
        }
    }
    fn on_tx_assignment(&self, event: modsec::TxAssignment<'_>) {
        if self.5
            && let Ok(mut host) = self.4.lock()
        {
            host.push_str(&format!(
                "tx_assignment\t{}\t{}\t{}\t{}\n",
                event.phase,
                event.rule_id.map_or_else(String::new, |id| id.to_string()),
                encode(event.name.as_bytes()),
                encode(event.value)
            ));
        }
    }
    fn on_tx_deletion(&self, event: modsec::TxDeletion<'_>) {
        if self.5
            && let Ok(mut host) = self.4.lock()
        {
            host.push_str(&format!(
                "tx_deletion\t{}\n",
                encode(format!("{event:?}").as_bytes())
            ));
        }
    }
    fn on_debug(&self, event: DebugObservation<'_>) {
        if let Ok(mut text) = self.0.lock() {
            text.push_str(&format!("[{}] {}\n", event.level, event.event));
        }
    }
}
use std::io::{self, BufRead};

// Missing per-occurrence evidence must remain unknown, not ordinary.
fn classify_disruptive(marker: Option<bool>) -> &'static str {
    match marker {
        Some(true) => "1\n",
        Some(false) => "0\n",
        None => "?\n",
    }
}

fn encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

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

fn request_protocol_bytes(version: Vec<u8>, regression_host: bool) -> Vec<u8> {
    if regression_host {
        [b"HTTP/".as_slice(), version.as_slice()].concat()
    } else {
        version
    }
}

fn process(line: &str) -> String {
    process_with_debug(line, false)
}

fn process_with_debug(line: &str, capture_debug: bool) -> String {
    process_with_options(line, capture_debug, false)
}

fn process_with_options(line: &str, capture_debug: bool, regression_host: bool) -> String {
    process_with_contract(line, capture_debug, regression_host, false)
}

fn process_with_contract(
    line: &str,
    capture_debug: bool,
    regression_host: bool,
    observation_contract: bool,
) -> String {
    process_with_full_observations(
        line,
        capture_debug,
        regression_host,
        observation_contract,
        false,
        false,
    )
}

fn process_with_full_observations(
    line: &str,
    capture_debug: bool,
    regression_host: bool,
    observation_contract: bool,
    full: bool,
    configured_audit: bool,
) -> String {
    let capture = DebugCapture {
        5: full,
        ..DebugCapture::default()
    };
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
        // REG passes a version token to processURI; native exposes HTTP/<token>
        // as REQUEST_PROTOCOL and uses it for Native audit B/F. An absent token
        // stays absent here; a supplied empty token becomes the known HTTP/.
        // Other bridge modes already supply complete protocol bytes.
        let http_version =
            http_version.map(|version| request_protocol_bytes(version, regression_host));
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
        let source_name = std::env::args()
            .skip_while(|arg| arg != "--regression-source-name")
            .nth(1);
        let loaded = if let Some(source_name) = source_name {
            // The upstream harness loads the debug prelude separately. Preserve
            // its actual unit boundary and the original rule source line numbers.
            let (prelude, original) = rules
                .split_once('\n')
                .ok_or_else(|| ReplayError::Frame("missing_regression_prelude".to_owned()))?;
            if prelude != "SecDebugLogLevel 9" {
                return Err(ReplayError::Frame(
                    "unexpected_regression_prelude".to_owned(),
                ));
            }
            Engine
                .load_sources(&[
                    modsec::ConfigSource::new("<regression-prelude>", prelude),
                    modsec::ConfigSource::new(source_name, original),
                ])
                .map_err(|error| error.to_string())
        } else {
            Engine.load(&rules).map_err(|error| error.to_string())
        };
        let ruleset = loaded.map_err(|e| {
            ReplayError::Load(format!(
                "attempted=load;completed=;skipped=request_headers,request_body,response_headers,response_body,logging;reason={e}"
            ))
        })?;
        // Only the explicit isolated REG mode authorizes filesystem output.
        // The host supplies a disposable /tmp tree; no production defaults change.
        let ruleset = if configured_audit {
            if !full {
                return Err(ReplayError::Frame(
                    "configured_audit_requires_full".to_owned(),
                ));
            }
            if let Some(destination) = ruleset.audit_destination() {
                if let Ok(mut host) = capture.4.lock() {
                    host.push_str(&format!(
                        "audit_destination\t{}\n",
                        encode(destination.path.as_bytes())
                    ));
                }
                let ruleset = ruleset.with_configured_audit("/tmp").map_err(|error| {
                    ReplayError::Frame(format!("configured_audit_authorization:{error}"))
                })?;
                if let Ok(mut host) = capture.4.lock() {
                    for diagnostic in ruleset.configured_audit_diagnostics() {
                        host.push_str(&format!(
                            "audit_init_diagnostic\t{}\n",
                            encode(format!("{diagnostic:?}").as_bytes())
                        ));
                    }
                }
                ruleset
            } else {
                ruleset
            }
        } else {
            ruleset
        };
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
        if body_present && !regression_host {
            request = request.with_request_body(&body);
        }
        if let Some(status) = status {
            if !(100..=999).contains(&status) {
                return Err(ReplayError::Frame("invalid_response_status".to_owned()));
            }
            if !regression_host {
                request = request.with_response_status(status as u16);
            }
        }
        if let Some(protocol) = response_protocol.as_deref().filter(|_| !regression_host) {
            request = request.with_response_protocol(protocol);
        }
        if response_headers_count.is_some() && !regression_host {
            request = request.with_response_headers(&response_headers);
        }
        if response_body_count.is_some() && !regression_host {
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
        let mut run_stage = |name: &str, result: Result<Outcome, modsec::TransactionError>| {
            match result {
                Ok(outcome) => {
                    stages.push(format!("{name}={}", describe(outcome)));
                    Ok(())
                }
                Err(error) => {
                    failed_stage = Some(format!(
                        "{name}:{error};failure_origin=engine_phase;error_type={};error_debug_hex={}",
                        transaction_error_type(&error),
                        encode(format!("{error:?}").as_bytes())
                    ));
                    Err(())
                }
            }
        };
        let mut ordinary_seen = 0;
        let mut host_status = status.unwrap_or(200) as u16;
        let mut failed = false;
        for name in [
            "request_headers",
            "request_body",
            "response_headers",
            "response_body",
            "logging",
        ] {
            if regression_host {
                let attachment = if name == "request_body" && body_present {
                    tx.attach_request_body(&body).map_err(|e| e.to_string())
                } else if name == "response_headers" {
                    tx.attach_response_status(host_status)
                        .map_err(|e| e.to_string())
                        .and_then(|()| {
                            if let Some(protocol) = response_protocol.as_deref() {
                                tx.attach_response_protocol(protocol)
                                    .map_err(|e| e.to_string())?;
                            }
                            if response_headers_count.is_some() {
                                tx.attach_response_headers(&response_headers)
                                    .map_err(|e| e.to_string())?;
                            }
                            Ok(())
                        })
                } else if name == "response_body" && response_body_count.is_some() {
                    tx.attach_response_body(&response_body)
                        .map_err(|e| e.to_string())
                } else {
                    Ok(())
                };
                if let Err(error) = attachment {
                    drop(run_stage);
                    failed_stage = Some(format!(
                        "{name}:host_attachment:{error};failure_origin=host_attachment;error_display_hex={}",
                        encode(error.as_bytes())
                    ));
                    failed = true;
                    break;
                }
            }
            let result = match name {
                "request_headers" => tx.process_request_headers(),
                "request_body" => tx.process_request_body(),
                "response_headers" => tx.process_response_headers(),
                "response_body" => tx.process_response_body(),
                _ => tx.process_logging(),
            };
            if regression_host {
                let phase = match name {
                    "request_headers" => 1,
                    "request_body" => 2,
                    "response_headers" => 3,
                    "response_body" => 4,
                    _ => 5,
                };
                if let Ok(mut messages) = capture.1.lock() {
                    for (index, message) in tx
                        .retained_messages()
                        .iter()
                        .enumerate()
                        .skip(ordinary_seen)
                    {
                        // Retained occurrences have their own public marker, including
                        // audit-only and canceled-intervention records. Never infer it
                        // from duplicate payloads or callback delivery.
                        let classification =
                            classify_disruptive(tx.retained_message_is_disruptive(index));
                        if let Ok(mut classifications) = capture.3.lock() {
                            classifications.push_str(classification);
                        }
                        let hex = |value: &str| {
                            value
                                .as_bytes()
                                .iter()
                                .map(|b| format!("{b:02x}"))
                                .collect::<String>()
                        };
                        messages.push_str(&format!(
                            "{phase}:{}:{}:{}:{}\n",
                            message.rule_id,
                            hex(message.message.as_deref().unwrap_or("")),
                            hex(message.logdata.as_deref().unwrap_or("")),
                            message
                                .tags
                                .iter()
                                .map(|tag| hex(tag))
                                .collect::<Vec<_>>()
                                .join(",")
                        ));
                    }
                }
                ordinary_seen = tx.retained_messages().len();
            }
            if full && let Ok(mut host) = capture.4.lock() {
                for (side, body) in [
                    ("request", tx.request_body()),
                    ("response", tx.response_body()),
                ] {
                    host.push_str(&format!(
                        "host_body\t{name}\t{side}\t{}\n",
                        body.map_or_else(|| "-".to_owned(), encode)
                    ));
                }
                for (side, headers) in [
                    ("request", Some(tx.request_headers())),
                    ("response", tx.response_headers()),
                ] {
                    if let Some(headers) = headers {
                        for header in headers {
                            host.push_str(&format!(
                                "host_header\t{name}\t{side}\t{}\t{}\n",
                                encode(header.name),
                                encode(header.value)
                            ));
                        }
                    }
                }
                host.push_str(&format!("metadata_snapshot\t{name}\n"));
                for message in tx.retained_messages() {
                    host.push_str(&format!(
                        "message_metadata\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                        message.rule_id,
                        severity_number(message.message_severity()),
                        encode(message.version.as_deref().unwrap_or("").as_bytes()),
                        encode(message.revision.as_deref().unwrap_or("").as_bytes()),
                        message.accuracy.unwrap_or(0),
                        message.maturity.unwrap_or(0),
                    ));
                    host.push_str(&format!(
                        "retained_metadata\t{name}\t{}\n",
                        encode(format!("{message:?}").as_bytes())
                    ));
                }
            }
            if let Ok(ref outcome) = result {
                match outcome {
                    Outcome::Deny { status, .. }
                    | Outcome::Redirect { status, .. }
                    | Outcome::RequestBodyRejected { status }
                    | Outcome::ResponseBodyRejected { status } => host_status = *status,
                    Outcome::Continue => {}
                }
            }
            if run_stage(name, result).is_err() {
                failed = true;
                break;
            }
        }
        if full && let Ok(mut host) = capture.4.lock() {
            if failed {
                host.push_str("server_error_unavailable\tincomplete_execution\n");
            } else {
                match tx.ordinary_server_log_text() {
                    Ok(bytes) => host.push_str(&format!("server_error\t{}\n", encode(&bytes))),
                    Err(error) => host.push_str(&format!(
                        "server_error_unavailable\t{}\n",
                        encode(error.to_string().as_bytes())
                    )),
                }
            }
            if configured_audit {
                for diagnostic in tx.configured_audit_runtime_diagnostics() {
                    host.push_str(&format!(
                        "audit_runtime_diagnostic\t{}\n",
                        encode(format!("{diagnostic:?}").as_bytes())
                    ));
                }
            }
            // Preserve the actual public ordinary-channel occurrences as a
            // distinct byte-framed observation. `None` is not an empty value.
            for record in tx.ordinary_log_records() {
                let origin = record.origin.map_or_else(String::new, |o| format!("{o:?}"));
                host.push_str(&format!(
                    "ordinary_log_record\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    record.transaction_id,
                    record.phase,
                    record.rule_id,
                    encode(origin.as_bytes()),
                    record
                        .message
                        .map_or_else(|| "-".to_owned(), |v| format!("+{}", encode(v))),
                    record
                        .data
                        .map_or_else(|| "-".to_owned(), |v| format!("+{}", encode(v))),
                ));
            }
            let context = modsec::AuditTextContext {
                transaction_id: "reg-observed-1",
                boundary: "regboundary",
                timestamp: "20261218-000000",
            };
            let audit = if ruleset.audit_log_format() == modsec::AuditLogFormat::Json {
                tx.serialize_audit_json(context)
            } else {
                tx.serialize_audit_text_native(context)
            };
            // These are actual public serializer results, not reference text
            // reconstructed from expected predicates. Context is explicitly synthetic.
            host.push_str(
                "audit_context\tsynthetic 20261218-000000; reg-observed-1; regboundary\n",
            );
            match audit {
                Ok(bytes) => {
                    host.push_str(&format!(
                        "audit_candidate\t{}\n",
                        encode(bytes.as_deref().unwrap_or_default())
                    ));
                    if ruleset.audit_destination().is_some() {
                        host.push_str(&format!(
                            "audit\t{}\n",
                            encode(bytes.as_deref().unwrap_or_default())
                        ));
                    } else {
                        host.push_str("audit\t\n");
                    }
                }
                Err(error) => host.push_str(&format!(
                    "audit_error\t{}\n",
                    encode(error.to_string().as_bytes())
                )),
            }
        }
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
            Ok(text) => {
                let output = format!(
                    "{output}\t{}",
                    text.as_bytes()
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                );
                if regression_host {
                    match capture.1.lock() {
                        Ok(messages) => {
                            let output = format!("{output}\t{}", encode(messages.as_bytes()));
                            if observation_contract {
                                match capture.3.lock() {
                                    Ok(classes) => {
                                        let output =
                                            format!("{output}\t{}", encode(classes.as_bytes()));
                                        if full {
                                            match capture.4.lock() {
                                                Ok(host) => {
                                                    format!("{output}\t{}", encode(host.as_bytes()))
                                                }
                                                Err(_) => {
                                                    "frame_error\thost_capture_poisoned".to_owned()
                                                }
                                            }
                                        } else {
                                            output
                                        }
                                    }
                                    Err(_) => {
                                        "frame_error\tclassification_capture_poisoned".to_owned()
                                    }
                                }
                            } else {
                                output
                            }
                        }
                        Err(_) => "frame_error\tmessage_capture_poisoned\t\t".to_owned(),
                    }
                } else {
                    output
                }
            }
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
    let full = std::env::args().any(|arg| arg == "--regression-full-observations");
    let configured_audit = std::env::args().any(|arg| arg == "--regression-configured-audit");
    if configured_audit && !full {
        eprintln!("configured audit requires isolated full observations");
        std::process::exit(2);
    }
    let observation_contract =
        full || std::env::args().any(|arg| arg == "--regression-observation-contract");
    let regression_host =
        observation_contract || std::env::args().any(|arg| arg == "--regression-host-feedback");
    let capture_debug =
        regression_host || std::env::args().any(|arg| arg == "--debug-observations");
    for line in io::stdin().lock().lines() {
        match line {
            Ok(s) => println!(
                "{}",
                if capture_debug {
                    process_with_full_observations(
                        &s,
                        true,
                        regression_host,
                        observation_contract,
                        full,
                        configured_audit,
                    )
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
    fn regression_version_tokens_are_delivered_as_native_request_protocol_facts() {
        for (token, protocol) in [("1.0", "HTTP/1.0"), ("", "HTTP/")] {
            let rules = format!(
                "SecRuleEngine On\nSecRule REQUEST_PROTOCOL \"@streq {protocol}\" \"id:897,phase:1,deny,status:418\""
            );
            let input = frame(&rules, "GET");
            let mut fields: Vec<_> = input.split('\t').map(str::to_owned).collect();
            fields[9] = format!("+{}", super::encode(token.as_bytes()));
            let input = fields.join("\t");
            assert!(
                super::process_with_options(&input, false, true)
                    .contains("deny(status=418;rule_id=897)")
            );
            assert_eq!(
                super::request_protocol_bytes(token.as_bytes().to_vec(), true),
                protocol.as_bytes()
            );
            assert_eq!(
                super::request_protocol_bytes(token.as_bytes().to_vec(), false),
                token.as_bytes()
            );
        }
        let rules = "SecRuleEngine On\nSecRule REQUEST_PROTOCOL \"@streq HTTP/\" \"id:898,phase:1,deny,status:418\"";
        // Missing is not silently replaced with a host default.
        assert!(
            super::process_with_options(&frame(rules, "GET"), false, true)
                .contains("request_headers=continue")
        );
    }
    #[test]
    fn observation_contract_preserves_legacy_and_unknown_markers() {
        assert_eq!(super::classify_disruptive(None), "?\n");
        assert_eq!(super::classify_disruptive(Some(true)), "1\n");
        assert_eq!(super::classify_disruptive(Some(false)), "0\n");
        let input = frame(
            "SecRuleEngine On\nSecDebugLogLevel 9\nSecRule REQUEST_METHOD \"@streq GET\" \"id:71,phase:1,pass,log,msg:'pear'\"",
            "GET",
        );
        let legacy = super::process_with_options(&input, true, true);
        let contracted = super::process_with_contract(&input, true, true, true);
        let (prefix, classes) = contracted.rsplit_once('\t').unwrap();
        assert_eq!(prefix, legacy);
        assert_eq!(super::decode(classes).unwrap(), b"0\n");
        let denied = input.replace(
            &super::encode(b"phase:1,pass"),
            &super::encode(b"phase:1,deny"),
        );
        let result = super::process_with_contract(&denied, true, true, true);
        let classes = result.rsplit_once('\t').unwrap().1;
        assert_eq!(super::decode(classes).unwrap(), b"1\n");
    }

    #[test]
    fn canceled_redirect_classification_includes_audit_only_records() {
        for logging in ["log", "nolog,auditlog"] {
            let source = format!(
                concat!(
                    "SecRuleEngine On\nSecRuleUpdateActionById 286621 \"redirect:'/fruit/pear',pass\"\n",
                    "SecRule REQUEST_METHOD \"@streq GET\" \"id:286621,phase:1,deny,{},msg:'pear'\"\n",
                    "SecAction \"id:286622,phase:1,pass,log,msg:'pear'\"\n",
                ),
                logging
            );
            let input = frame(&source, "GET");
            let result = super::process_with_contract(&input, true, true, true);
            assert!(result.starts_with("observed\taccepted=true;stages=request_headers=continue"));
            let classes = result.rsplit_once('\t').unwrap().1;
            assert_eq!(super::decode(classes).unwrap(), b"1\n0\n");
        }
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
    fn typed_phase_error_retains_cause_and_never_calls_later_phases() {
        // Preserve both independent state-error paths: unbound RESOURCE expiry
        // and overflowing transaction arithmetic. Unbound session writes succeed.
        for rules in [
            "SecRuleEngine On\nSecAction \"id:851,phase:1,pass,expirevar:resource.score=1\"",
            "SecRuleEngine On\nSecAction \"id:851,phase:1,pass,setvar:tx.score=9223372036854775807,setvar:tx.score=+1\"",
        ] {
            let input = frame(rules, "GET");
            let output = super::process_with_contract(&input, true, true, true);
            assert!(
                output.starts_with("execution_error\tattempted=request_headers;"),
                "{output}"
            );
            assert!(
                output.contains("failure_origin=engine_phase;error_type=TransactionError::State;"),
                "{output}"
            );
            assert!(
                output.contains("skipped=request_body,response_headers,response_body,logging"),
                "{output}"
            );
            let diagnostic = output.split('\t').nth(1).unwrap();
            let debug = diagnostic
                .split("error_debug_hex=")
                .nth(1)
                .unwrap()
                .split(';')
                .next()
                .unwrap();
            let debug = String::from_utf8(super::decode(debug).unwrap()).unwrap();
            assert!(debug.starts_with("State("), "{debug}");
        }
        // A fresh, ordinary successful transaction must not inherit the error.
        assert!(process(&frame("SecRuleEngine On", "GET")).starts_with("observed\t"));
    }

    #[test]
    fn unbound_collection_assignment_is_not_a_phase_error() {
        let input = frame(
            "SecRuleEngine On\nSecAction \"id:852,phase:1,pass,setvar:session.score=+1\"",
            "GET",
        );
        let output = super::process_with_contract(&input, true, true, true);
        assert!(output.starts_with("observed\taccepted=true;"), "{output}");
        assert!(output.contains("logging=continue"), "{output}");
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
    #[test]
    fn regression_host_feedback_precedes_phase_three_and_keeps_legacy() {
        let rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:901,phase:1,deny,status:403\"\nSecRule RESPONSE_STATUS \"@streq 403\" \"id:902,phase:3,deny,status:418\"";
        let input = frame(rules, "POST");
        let output = super::process_with_options(&input, true, true);
        assert!(
            output.contains("response_headers=deny(status=418;rule_id=902)"),
            "{output}"
        );
        assert_eq!(output.split('\t').count(), 4);
        assert!(process(&input).contains("response_headers=continue"));
        let independent = super::process_with_options(&frame(rules, "GET"), true, true);
        assert!(independent.contains("accepted=true"), "{independent}");
    }
}
