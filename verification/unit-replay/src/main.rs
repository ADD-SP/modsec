use modsec::operators::IpMatch;
use modsec::{Transformation, apply_transformations};
use std::io::{self, BufRead};

#[path = "factory_binding.rs"]
mod factory_binding;
mod file_profile;
mod operators;
mod paired_operators;

fn decode(hex: &str) -> Result<Vec<u8>, &'static str> {
    if !hex.len().is_multiple_of(2) {
        return Err("invalid_hex_length");
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |b: u8| (b as char).to_digit(16).ok_or("invalid_hex");
            let high = digit(pair[0])?;
            let low = digit(pair[1])?;
            Ok(((high << 4) | low) as u8)
        })
        .collect()
}

fn process_line(line: &str) -> String {
    let fields: Vec<_> = line.split('\t').collect();
    if fields.first() == Some(&"paired-operator") {
        return paired_operators::process(&fields);
    }
    if fields.len() == 3 && fields[0] == "component-ipMatch" {
        return match decode(fields[1]).and_then(|input| {
            let parameter = decode(fields[2])?;
            let parameter =
                std::str::from_utf8(&parameter).map_err(|_| "invalid_ipmatch_parameter")?;
            let (matcher, initialization) = IpMatch::initialize_component(parameter);
            Ok(format!(
                "initialized\t{}\tobserved\t{}",
                u8::from(initialization.is_ok()),
                u8::from(matcher.evaluate(&input))
            ))
        }) {
            Ok(observation) => observation,
            Err(error) => error.to_owned(),
        };
    }
    if fields.len() == 2
        && let Some(name) = fields[0].strip_prefix("factory-transform-")
    {
        return match decode(fields[1]).and_then(|input| {
            factory_binding::apply(name, &input).map_err(|_| "missing_factory_binding")
        }) {
            Ok(output) => output.iter().map(|b| format!("{b:02x}")).collect(),
            Err(error) => error.to_owned(),
        };
    }
    if fields.len() == 2 && fields[0].starts_with("transform-") {
        let transform = match &fields[0][10..] {
            "none" => Some(Transformation::None),
            "lowercase" => Some(Transformation::Lowercase),
            "uppercase" => Some(Transformation::Uppercase),
            "utf8toUnicode" => Some(Transformation::Utf8ToUnicode),
            "trim" => Some(Transformation::Trim),
            "trimLeft" => Some(Transformation::TrimLeft),
            "trimRight" => Some(Transformation::TrimRight),
            "compressWhitespace" => Some(Transformation::CompressWhitespace),
            "cmdLine" => Some(Transformation::CmdLine),
            "removeWhitespace" => Some(Transformation::RemoveWhitespace),
            "removeNulls" => Some(Transformation::RemoveNulls),
            "replaceNulls" => Some(Transformation::ReplaceNulls),
            "urlDecode" => Some(Transformation::UrlDecode),
            "urlDecodeUni" => Some(Transformation::UrlDecodeUni),
            "hexEncode" => Some(Transformation::HexEncode),
            "sha1" => Some(Transformation::Sha1),
            "md5" => Some(Transformation::Md5),
            "htmlEntityDecode" => Some(Transformation::HtmlEntityDecode),
            "jsDecode" => Some(Transformation::JsDecode),
            "escapeSeqDecode" => Some(Transformation::EscapeSeqDecode),
            "cssDecode" => Some(Transformation::CssDecode),
            "normalizePath" => Some(Transformation::NormalizePath),
            "normalisePath" => Some(Transformation::NormalizePath),
            "normalizePathWin" => Some(Transformation::NormalizePathWin),
            "normalisePathWin" => Some(Transformation::NormalizePathWin),
            "cmd_line" => Some(Transformation::CmdLine),
            "base64Decode" => Some(Transformation::Base64Decode),
            "length" => Some(Transformation::Length),
            "parityEven7bit" => Some(Transformation::ParityEven7bit),
            "parityOdd7bit" => Some(Transformation::ParityOdd7bit),
            "parityZero7bit" => Some(Transformation::ParityZero7bit),
            "replaceComments" => Some(Transformation::ReplaceComments),
            "removeComments" => Some(Transformation::RemoveComments),
            "removeCommentsChar" => Some(Transformation::RemoveCommentsChar),
            "base64DecodeExt" => Some(Transformation::Base64DecodeExt),
            "base64Encode" => Some(Transformation::Base64Encode),
            "hexDecode" => Some(Transformation::HexDecode),
            _ => None,
        };
        return match (transform, decode(fields[1])) {
            (Some(transform), Ok(input)) => apply_transformations(&input, &[transform])
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
            (_, Err(error)) => error.to_owned(),
            (None, _) => "unsupported_transformation".to_owned(),
        };
    }
    if fields.len() == 2 && fields[0] == "transform-chain" {
        let Ok(input) = decode(fields[1]) else {
            return "invalid_hex".to_owned();
        };
        return apply_transformations(&input, &[])
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
    }
    operators::process(&fields)
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--stage") {
        let (profile, evidence, retained_v1, load_receipts_v1, ftw_host) = match args.as_slice() {
            [_] => (None, false, false, false, false),
            [_, host] if host == "--ftw-host" => (None, false, false, false, true),
            [_, flag] if flag == "--retain-v1" => (None, false, true, false, false),
            [_, flag, receipts] if flag == "--retain-v1" && receipts == "--load-receipts-v1" => {
                (None, false, true, true, false)
            }
            [_, flag, root] if flag == "--file-profile" => (
                Some(std::path::PathBuf::from(root)),
                true,
                false,
                false,
                false,
            ),
            [_, flag, root, receipt]
                if flag == "--file-profile" && receipt == "--load-receipts-v1" =>
            {
                (
                    Some(std::path::PathBuf::from(root)),
                    true,
                    false,
                    true,
                    false,
                )
            }
            [_, flag, root] if flag == "--file-evidence" => (
                Some(std::path::PathBuf::from(root)),
                true,
                false,
                false,
                false,
            ),
            [_, flag, root, receipt]
                if flag == "--file-evidence" && receipt == "--load-receipts-v1" =>
            {
                (
                    Some(std::path::PathBuf::from(root)),
                    true,
                    false,
                    true,
                    false,
                )
            }
            [_, flag, root, host] if flag == "--file-profile" && host == "--ftw-host" => (
                Some(std::path::PathBuf::from(root)),
                true,
                false,
                false,
                true,
            ),
            [_, host, flag, root] if host == "--ftw-host" && flag == "--file-profile" => (
                Some(std::path::PathBuf::from(root)),
                true,
                false,
                false,
                true,
            ),
            _ => {
                eprintln!(
                    "usage: modsec-unit-replay --stage [--ftw-host] [--retain-v1 [--load-receipts-v1] | --file-profile LOCAL_ROOT [--load-receipts-v1] [--ftw-host] | --file-evidence LOCAL_ROOT [--load-receipts-v1]]"
                );
                std::process::exit(2);
            }
        };
        if !run_stage_stream(profile, evidence, retained_v1, load_receipts_v1, ftw_host) {
            std::process::exit(2);
        }
        return;
    }
    for line in io::stdin().lock().lines() {
        match line {
            Ok(line) => {
                if let Some((identity, request)) = line.split_once('\t')
                    && identity.starts_with("id:")
                {
                    println!("{}\t{}", identity, process_line(request));
                    continue;
                }
                println!("{}", process_line(&line));
            }
            Err(_) => break,
        }
    }
}

// Stage stream is byte preserving: RULES <hex>, then STAGE <id> <method-hex>\n.
// Responses are deliberately explicit: this first bridge supports request-header
// lifecycle observations only and refuses rather than fabricating other stages.
struct StageFrame {
    id: String,
    method: Vec<u8>,
    uri: Vec<u8>,
    version: Vec<u8>,
    headers: Vec<(Vec<u8>, Vec<u8>)>,
    body: Option<Vec<u8>>,
    body_seen: bool,
    response_status: Option<u16>,
    response_headers: Vec<(Vec<u8>, Vec<u8>)>,
    response_body: Option<Vec<u8>>,
}

fn run_stage_stream(
    profile: Option<std::path::PathBuf>,
    evidence: bool,
    retained_v1: bool,
    load_receipts_v1: bool,
    ftw_host: bool,
) -> bool {
    use modsec::{Engine, Header, Request};
    if retained_v1 {
        println!("MODE\tretained-v1");
    }
    let stdin = io::stdin();
    let mut rules = None;
    let mut stages: Vec<StageFrame> = Vec::new();
    let mut framing_failed = false;
    let mut measured_load = false;
    let mut measured_load_input: Option<Vec<u8>> = None;
    let mut measured_transactions: Vec<(usize, String)> = Vec::new();
    let mut measured_startup: Option<(String, String)> = None;
    // Preserve every field returned by the successful loader read receipt.
    let mut measured_file_reads: Vec<(String, String, String, usize, String, String)> = Vec::new();
    let mut rules_seen = profile.is_some();
    if let Some(root) = profile.as_ref() {
        eprintln!("file_profile\t{}", root.display());
        let loaded = if evidence {
            Engine.load_file_with_receipt(root).map(|(set, reads)| {
                for (index, read) in reads.iter().enumerate() {
                    let requested = file_profile::path_hex(&read.requested_path);
                    let path = file_profile::path_hex(&read.resolved_path);
                    let ancestry = read
                        .ancestry
                        .iter()
                        .map(|p| file_profile::path_hex(p))
                        .collect::<Vec<_>>()
                        .join(",");
                    // FNV-1a is a compact, deterministic byte identity, not a
                    // cryptographic integrity claim. It is computed from the
                    // exact successful read retained by the loader.
                    let digest = file_profile::fnv1a64(&read.bytes);
                    measured_file_reads.push((
                        requested.clone(),
                        path.clone(),
                        ancestry.clone(),
                        read.bytes.len(),
                        format!("{digest:016x}"),
                        read.bytes.iter().map(|b| format!("{b:02x}")).collect(),
                    ));
                    println!(
                        "SOURCE\t{index}\t{requested}\t{path}\t{ancestry}\t{}\t{digest:016x}",
                        read.bytes.len()
                    );
                }
                set
            })
        } else {
            Engine.load_file(root)
        };
        match loaded {
            Ok(set) => {
                println!("LOAD\tok\t1");
                if load_receipts_v1 && evidence {
                    measured_load = true;
                }
                rules = Some(set);
            }
            Err(error) => {
                println!("LOAD\terror\t{error}");
                framing_failed = true;
            }
        }
    }
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            println!("FRAME\terror\tstdin_read_error");
            framing_failed = true;
            break;
        };
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() == 2 && fields[0] == "RULES" {
            if profile.is_some() {
                println!("FRAME\terror\trules_frame_forbidden_in_file_profile");
                framing_failed = true;
                continue;
            }
            if rules_seen {
                println!("FRAME\terror\tduplicate_rules_frame");
                framing_failed = true;
                continue;
            }
            rules_seen = true;
            rules = match decode(fields[1]) {
                Ok(bytes) => match std::str::from_utf8(&bytes) {
                    Ok(source) => match Engine.load(source) {
                        Ok(set) => {
                            println!("LOAD\tok\t1");
                            measured_load = load_receipts_v1;
                            if load_receipts_v1 {
                                measured_load_input = Some(bytes);
                            }
                            Some(set)
                        }
                        Err(error) => {
                            println!("LOAD\terror\t{}", error);
                            framing_failed = true;
                            None
                        }
                    },
                    Err(_) => {
                        println!("LOAD\terror\tinvalid_rules_utf8");
                        framing_failed = true;
                        None
                    }
                },
                Err(error) => {
                    println!("LOAD\terror\t{error}");
                    framing_failed = true;
                    None
                }
            };
        } else if fields.len() == 5 && fields[0] == "STAGE" {
            let (Ok(method), Ok(uri), Ok(version)) =
                (decode(fields[2]), decode(fields[3]), decode(fields[4]))
            else {
                println!("STAGE\t{}\terror\tinvalid_hex", fields[1]);
                framing_failed = true;
                continue;
            };
            stages.push(StageFrame {
                id: fields[1].to_owned(),
                method,
                uri,
                version,
                headers: Vec::new(),
                body: None,
                body_seen: false,
                response_status: None,
                response_headers: Vec::new(),
                response_body: None,
            });
        } else if fields.len() == 4 && fields[0] == "HEADER" {
            let Some(stage) = stages.last_mut().filter(|s| s.id == fields[1]) else {
                println!("FRAME\terror\theader_without_stage");
                framing_failed = true;
                continue;
            };
            match (decode(fields[2]), decode(fields[3])) {
                (Ok(n), Ok(v)) => stage.headers.push((n, v)),
                _ => {
                    println!("FRAME\terror\tinvalid_header_hex");
                    framing_failed = true;
                }
            }
        } else if fields.len() == 3 && fields[0] == "BODY" {
            let Some(stage) = stages.last_mut().filter(|s| s.id == fields[1]) else {
                println!("FRAME\terror\tbody_without_stage");
                framing_failed = true;
                continue;
            };
            if stage.body_seen {
                println!("FRAME\terror\tduplicate_body_frame");
                framing_failed = true;
                continue;
            }
            stage.body_seen = true;
            match decode(fields[2]) {
                Ok(b) => stage.body = Some(b),
                Err(e) => {
                    println!("FRAME\terror\t{e}");
                    framing_failed = true;
                }
            }
        } else if fields.len() == 3 && fields[0] == "RESPONSE_STATUS" {
            let Some(stage) = stages.last_mut().filter(|s| s.id == fields[1]) else {
                println!("FRAME\terror\tresponse_status_without_stage");
                framing_failed = true;
                continue;
            };
            match fields[2].parse::<u16>() {
                Ok(status) if (100..=599).contains(&status) => stage.response_status = Some(status),
                _ => {
                    println!("FRAME\terror\tinvalid_response_status");
                    framing_failed = true;
                }
            }
        } else if fields.len() == 4 && fields[0] == "RESPONSE_HEADER" {
            let Some(stage) = stages.last_mut().filter(|s| s.id == fields[1]) else {
                println!("FRAME\terror\tresponse_header_without_stage");
                framing_failed = true;
                continue;
            };
            match (decode(fields[2]), decode(fields[3])) {
                (Ok(n), Ok(v)) => stage.response_headers.push((n, v)),
                _ => {
                    println!("FRAME\terror\tinvalid_response_header_hex");
                    framing_failed = true;
                }
            }
        } else if fields.len() == 3 && fields[0] == "RESPONSE_BODY" {
            let Some(stage) = stages.last_mut().filter(|s| s.id == fields[1]) else {
                println!("FRAME\terror\tresponse_body_without_stage");
                framing_failed = true;
                continue;
            };
            match decode(fields[2]) {
                Ok(body) => stage.response_body = Some(body),
                Err(error) => {
                    println!("FRAME\terror\t{error}");
                    framing_failed = true;
                }
            }
        } else {
            println!("FRAME\terror\tmalformed_or_unsupported");
            framing_failed = true;
        }
    }
    if !rules_seen {
        println!("LOAD\terror\trules_frame_missing");
        framing_failed = true;
    }
    // A bad/incomplete frame invalidates this whole replay. Do not run valid
    // queued stages and let their output resemble a successful partial replay.
    if framing_failed {
        return false;
    }
    if load_receipts_v1 && stages.len() != 2 {
        println!("FRAME\terror\tmeasured_pair_requires_two_transactions");
        return false;
    }
    for stage in &stages {
        if (stage.response_body.is_some() || !stage.response_headers.is_empty())
            && stage.response_status.is_none()
        {
            println!("FRAME\terror\tresponse_fields_require_status");
            framing_failed = true;
        }
    }
    if framing_failed {
        return false;
    }
    let mut stage_failed = false;
    for (stage_ordinal, stage) in stages.into_iter().enumerate() {
        let StageFrame {
            id,
            method,
            uri,
            version,
            headers: raw_headers,
            body,
            body_seen: _,
            response_status,
            response_headers: raw_response_headers,
            response_body,
        } = stage;
        let Some(set) = rules.as_ref() else {
            println!("STAGE\t{id}\terror\trules_unavailable");
            return false;
        };
        let headers: Vec<_> = raw_headers
            .iter()
            .map(|(name, value)| Header { name, value })
            .collect();
        let mut request = Request::with_uri(&method, &uri).with_headers(&headers);
        if !version.is_empty() {
            request = request.with_protocol(&version);
        }
        if let Some(body) = body.as_deref() {
            request = request.with_request_body(body);
        }
        let response_headers: Vec<_> = raw_response_headers
            .iter()
            .map(|(name, value)| Header { name, value })
            .collect();
        if let Some(status) = response_status {
            request = request.with_response_status(status);
        }
        if response_status.is_some() || !response_headers.is_empty() {
            request = request.with_response_headers(&response_headers);
        }
        if let Some(body) = response_body.as_deref() {
            request = request.with_response_body(body);
        }
        let mut tx = set.transaction(request);
        if load_receipts_v1 {
            if !measured_load || method.is_empty() || uri.is_empty() {
                println!("FRAME\terror\tmeasured_pair_mismatch");
                return false;
            }
            measured_transactions.push((stage_ordinal, tx.observer_transaction_id().to_string()));
        }
        let uri_hex = uri.iter().map(|b| format!("{b:02x}")).collect::<String>();
        println!(
            "TX\t{id}\trust.observer_transaction_id\t{}\t{uri_hex}",
            tx.observer_transaction_id()
        );
        println!(
            "BIND\t{id}\tinitial\trust.rule_engine_mode_setting\t{}\t{:?}",
            tx.observer_transaction_id(),
            tx.rule_engine_mode_setting()
        );
        println!(
            "BIND\t{id}\tinitial\trust.rule_engine_mode\t{}\t{:?}",
            tx.observer_transaction_id(),
            tx.rule_engine_mode()
        );
        // Emit transaction-owned startup provenance before invoking any phase.
        // Keep raw configuration presence separate from effective readback.
        println!(
            "ENGINE_STATE\t{id}\tinitial\trust.rule_engine_mode_setting\t{:?}",
            tx.rule_engine_mode_setting()
        );
        println!(
            "ENGINE_STATE\t{id}\tinitial\trust.rule_engine_mode\t{:?}",
            tx.rule_engine_mode()
        );
        if load_receipts_v1 {
            let setting = format!("{:?}", tx.rule_engine_mode_setting());
            let effective = format!("{:?}", tx.rule_engine_mode());
            if let Some(previous) = &measured_startup {
                if previous != &(setting.clone(), effective.clone()) {
                    println!("FRAME\terror\tstartup_observation_changed_between_transactions");
                    return false;
                }
            } else {
                measured_startup = Some((setting, effective));
            }
        }
        let headers_result = tx.process_request_headers();
        println!(
            "BOUND\t{id}\tHEADERS\trust.observer_transaction_id\t{}\t{:?}\t{}",
            tx.observer_transaction_id(),
            headers_result,
            tx.messages()
                .iter()
                .map(|m| m.rule_id.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );
        match headers_result {
            Ok(outcome) => println!(
                "STAGE\t{id}\tHEADERS\t{:?}\t{}",
                outcome,
                tx.messages()
                    .iter()
                    .map(|m| m.rule_id.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Err(error) => {
                println!("STAGE\t{id}\tHEADERS\terror\t{error}");
                stage_failed = true;
            }
        }
        // The pinned ModSecurity-nginx connector invokes request-body processing
        // from its pre-access handler even when the request-body chain is empty.
        // Keep the historical narrow bridge policy by default; original FTW
        // host replays opt into this connector-derived lifecycle explicitly.
        if ftw_host || body.as_ref().is_some_and(|bytes| !bytes.is_empty()) {
            match tx.process_request_body() {
                Ok(outcome) => println!(
                    "STAGE\t{id}\tBODY\t{:?}\t{}",
                    outcome,
                    tx.messages()
                        .iter()
                        .map(|m| m.rule_id.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                Err(error) => {
                    println!("STAGE\t{id}\tBODY\terror\t{error}");
                    stage_failed = true;
                }
            }
        }
        if response_status.is_some() {
            match tx.process_response_headers() {
                Ok(outcome) => println!(
                    "STAGE\t{id}\tRESPONSE_HEADERS\t{:?}\t{}",
                    outcome,
                    tx.messages()
                        .iter()
                        .map(|m| m.rule_id.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                Err(error) => {
                    println!("STAGE\t{id}\tRESPONSE_HEADERS\terror\t{error}");
                    stage_failed = true;
                }
            }
            if response_body.is_some() {
                match tx.process_response_body() {
                    Ok(outcome) => println!(
                        "STAGE\t{id}\tRESPONSE_BODY\t{:?}\t{}",
                        outcome,
                        tx.messages()
                            .iter()
                            .map(|m| m.rule_id.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                    Err(error) => {
                        println!("STAGE\t{id}\tRESPONSE_BODY\terror\t{error}");
                        stage_failed = true;
                    }
                }
            }
        }
        let logging_result = tx.process_logging();
        println!(
            "BOUND\t{id}\tLOGGING\trust.observer_transaction_id\t{}\t{:?}\taudit={}\t{}",
            tx.observer_transaction_id(),
            logging_result,
            match tx.audit_decision() {
                Some(true) => "true",
                Some(false) => "false",
                None => "unavailable",
            },
            tx.messages()
                .iter()
                .map(|m| m.rule_id.to_string())
                .collect::<Vec<_>>()
                .join(",")
        );
        match logging_result {
            Ok(outcome) => {
                let audit = match tx.audit_decision() {
                    Some(true) => "true",
                    Some(false) => "false",
                    None => "unavailable",
                };
                println!(
                    "STAGE\t{id}\tLOGGING\t{:?}\taudit={audit}\t{}",
                    outcome,
                    tx.messages()
                        .iter()
                        .map(|m| m.rule_id.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                );
            }
            Err(error) => {
                println!("STAGE\t{id}\tLOGGING\terror\t{error}");
                stage_failed = true;
            }
        }
        assert_eq!(tx.messages().len(), tx.message_contexts().len());
        for (m, context) in tx.messages().iter().zip(tx.message_contexts()) {
            let message_hex = m
                .message
                .as_deref()
                .unwrap_or("")
                .as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            println!(
                "RETAIN\t{id}\tLOGGING\trust.message_contexts.transaction_id\t{}\t{}\t{}\t{message_hex}",
                context.transaction_id, m.rule_id, context.phase
            );
        }
        if retained_v1 {
            // Versioned opt-in: `-` is absent; empty hex is present-empty.
            // Values come from the indexed public byte getters, never Debug/display.
            let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            for (position, message) in tx.messages().iter().enumerate() {
                let context = &tx.message_contexts()[position];
                let optional =
                    |value: Option<&[u8]>| value.map(hex).unwrap_or_else(|| "-".to_owned());
                let tags = tx
                    .message_tag_bytes(position)
                    .map(|items| {
                        let encoded = items
                            .iter()
                            .map(|tag| hex(tag))
                            .collect::<Vec<_>>()
                            .join(",");
                        if items.is_empty() {
                            "~".to_owned()
                        } else {
                            encoded
                        }
                    })
                    .unwrap_or_else(|| "-".to_owned());
                println!(
                    "RETAINV1\t{id}\t{position}\t{}\t{}\t{}\t{}\t{}\t{}",
                    context.transaction_id,
                    message.rule_id,
                    context.phase,
                    optional(tx.message_text_bytes(position)),
                    optional(tx.message_logdata_bytes(position)),
                    tags
                );
            }
        }
    }
    if load_receipts_v1 && !stage_failed && measured_transactions.len() == 2 {
        // The bytes are precisely the inline RULES payload successfully passed to Engine.load.
        // Source identity is caller-known and is deliberately not asserted here.
        let input_hex = measured_load_input
            .as_ref()
            .map(|bytes| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
            .unwrap_or_default();
        let (setting, effective) = measured_startup
            .as_ref()
            .expect("successful measured transactions capture startup settings");
        if profile.is_some() {
            let reads = measured_file_reads
                .iter()
                .enumerate()
                .map(|(ordinal, (requested, resolved, ancestry, byte_count, digest, bytes))| {
                    format!("{{\"ordinal\":{ordinal},\"requested_path_hex\":\"{requested}\",\"resolved_path_hex\":\"{resolved}\",\"ancestry_path_hex\":[{}],\"byte_count\":{byte_count},\"fnv1a64\":\"{digest}\",\"bytes_hex\":\"{bytes}\"}}",
                        ancestry.split(',').filter(|item| !item.is_empty())
                            .map(|item| format!("\"{item}\"")).collect::<Vec<_>>().join(","))
                })
                .collect::<Vec<_>>()
                .join(",");
            eprintln!(
                "RUST_RECEIPTS_V1\t{{\"format\":\"modsec-rust-load-receipts-v1\",\"load_kind\":\"file\",\"load_instance_id\":\"0\",\"reads\":[{reads}],\"startup_observations\":[\"rule_engine_mode_setting={}\",\"rule_engine_mode={}\"],\"transactions\":[{{\"stage_ordinal\":{},\"load_instance_id\":\"0\",\"transaction_id\":\"{}\"}},{{\"stage_ordinal\":{},\"load_instance_id\":\"0\",\"transaction_id\":\"{}\"}}]}}",
                setting,
                effective,
                measured_transactions[0].0,
                measured_transactions[0].1,
                measured_transactions[1].0,
                measured_transactions[1].1
            );
            return !stage_failed;
        }
        eprintln!(
            "RUST_RECEIPTS_V1\t{{\"format\":\"modsec-rust-load-receipts-v1\",\"load_inputs\":[{{\"ordinal\":0,\"input_hex\":\"{}\"}}],\"load_instances\":[{{\"ordinal\":0,\"result\":\"success\",\"instance_id\":\"0\",\"profile_identity\":{{\"kind\":\"inline_rules\",\"input_hex\":\"{}\"}},\"startup_observations\":[\"rule_engine_mode_setting={}\",\"rule_engine_mode={}\"]}}],\"transactions\":[{{\"stage_ordinal\":{},\"load_instance_id\":\"0\",\"transaction_id\":\"{}\"}},{{\"stage_ordinal\":{},\"load_instance_id\":\"0\",\"transaction_id\":\"{}\"}}]}}",
            input_hex,
            input_hex,
            setting,
            effective,
            measured_transactions[0].0,
            measured_transactions[0].1,
            measured_transactions[1].0,
            measured_transactions[1].1
        );
    }
    !stage_failed
}

#[cfg(test)]
mod tests {
    use super::process_line;
    use modsec::{Engine, Outcome, Request};

    #[test]
    fn no_match_component_dispatch_uses_shared_operator_for_fruit_bytes() {
        assert_eq!(process_line("noMatch\t70656172\t6170706c65"), "observed\t0");
        assert_eq!(process_line("noMatch\t6170706c65\t70656172"), "observed\t0");
        assert_eq!(process_line("noMatch\t\t"), "observed\t0");
        assert_eq!(process_line("noMatch\tzz\t"), "invalid_hex");
        assert_eq!(
            process_line("notAnOperator\t70656172\t"),
            "not_supported_operator"
        );
    }

    // Public-API lifecycle smoke test used by the offline CRS adapter.  The
    // ruleset is loaded exactly once and transactions are deliberately ordered.
    #[test]
    fn public_engine_reuses_rules_across_ordered_transactions() {
        let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:73001,phase:1,deny,status:403\"\n";
        let rules = Engine.load(source).unwrap();
        for (method, expected) in [
            ("GET", Outcome::Continue),
            (
                "POST",
                Outcome::Deny {
                    status: 403,
                    rule_id: 73001,
                },
            ),
            ("GET", Outcome::Continue),
        ] {
            let mut transaction = rules.transaction(Request::new(method));
            assert_eq!(transaction.process_request_headers().unwrap(), expected);
            assert_eq!(
                transaction
                    .messages()
                    .iter()
                    .map(|m| m.rule_id)
                    .collect::<Vec<_>>(),
                if method == "POST" {
                    vec![73001]
                } else {
                    vec![]
                }
            );
        }
    }

    #[test]
    fn public_engine_load_diagnostics_are_not_adapter_errors() {
        let error = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@unknown x\" \"id:73002,phase:1\"\n")
            .unwrap_err();
        assert_eq!(error.line(), 2);
    }
    #[test]
    fn public_engine_stage_bridge_carries_uri_duplicate_empty_headers_and_body() {
        let source = "SecRuleEngine On\nSecRule REQUEST_URI \"@contains /fruit\" \"id:73011,phase:1,pass\"\nSecRule REQUEST_HEADERS:X-Label \"@streq color\" \"id:73012,phase:1,pass\"\nSecRule REQUEST_BODY \"@streq pear\" \"id:73013,phase:2,pass\"\n";
        let rules = Engine.load(source).unwrap();
        let headers = [
            modsec::Header {
                name: b"X-Label",
                value: b"",
            },
            modsec::Header {
                name: b"X-Label",
                value: b"color",
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/fruit?q=1")
                .with_headers(&headers)
                .with_request_body(b"pear"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            vec![73011, 73012]
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            vec![73011, 73012, 73013]
        );

        // Color without the fruit URI or request body must not inherit another transaction.
        let mut isolated = rules.transaction(Request::with_uri(b"GET", b"/plain").with_headers(&[
            modsec::Header {
                name: b"X-Label",
                value: b"color",
            },
        ]));
        assert_eq!(
            isolated.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert_eq!(
            isolated
                .messages()
                .iter()
                .map(|m| m.rule_id)
                .collect::<Vec<_>>(),
            vec![73012]
        );
        assert_eq!(isolated.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            isolated
                .messages()
                .iter()
                .map(|m| m.rule_id)
                .collect::<Vec<_>>(),
            vec![73012]
        );

        // Negative and incomplete requests are real observations with no matching IDs.
        let mut negative = rules.transaction(
            Request::with_uri(b"GET", b"/vegetable")
                .with_headers(&[modsec::Header {
                    name: b"X-Label",
                    value: b"fruit",
                }])
                .with_request_body(b"apple"),
        );
        assert_eq!(
            negative.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert!(negative.messages().is_empty());
        assert_eq!(negative.process_request_body().unwrap(), Outcome::Continue);
        assert!(negative.messages().is_empty());
        let mut incomplete = rules.transaction(Request::new("GET"));
        assert_eq!(
            incomplete.process_request_headers().unwrap(),
            Outcome::Continue
        );
        assert!(incomplete.messages().is_empty());
        assert_eq!(
            incomplete.process_request_body().unwrap(),
            Outcome::Continue
        );
        assert!(incomplete.messages().is_empty());
    }
    #[test]
    fn ip_match_known_answers_and_invalid_parameters() {
        assert_eq!(
            process_line("ipMatch\t31302e302e302e31\t31302e302e302e302f3234"),
            "observed\t1"
        );
        assert_eq!(
            process_line("ipMatch\t31302e302e312e31\t31302e302e302e302f3234"),
            "observed\t0"
        );
        assert_eq!(process_line("ipMatch\t3a3a31\t3a3a31"), "observed\t1");
        assert_eq!(
            process_line("ipMatch\t31302e302e302e31\t6e6f74"),
            "invalid_ipmatch_parameter"
        );
    }
    #[test]
    fn lowercase_returns_exact_output_bytes() {
        assert_eq!(process_line("transform-lowercase\t4142c3"), "6162c3");
        assert_eq!(process_line("transform-lowercase\t"), "");
    }
    #[test]
    fn ordinary_text_encode_decode_known_answers() {
        assert_eq!(
            process_line("transform-base64Encode\t6170706c65"),
            "595842776247553d"
        );
        assert_eq!(
            process_line("transform-md5\t616263"),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            process_line("transform-hexDecode\t36313730373036633635"),
            "6170706c65"
        );
        assert_eq!(process_line("transform-base64Encode\t"), "");
        assert_eq!(process_line("transform-hexDecode\t"), "");
        assert_eq!(
            process_line("transform-notARealTransform\t"),
            "unsupported_transformation"
        );
        assert_eq!(process_line("transform-hexDecode\tzz"), "invalid_hex");
    }
    #[test]
    fn mismatch_is_an_observation() {
        assert_eq!(process_line("beginsWith\t474554\t504f5354"), "observed\t0");
    }
    #[test]
    fn malformed_hex_is_an_error() {
        assert_eq!(process_line("contains\t4z\t47"), "invalid_hex");
    }
    #[test]
    fn unsupported_is_distinct() {
        assert_eq!(process_line("pm\t6170706c65\t6170706c65"), "observed\t1");
        assert_eq!(process_line("pm\t62616e616e61\t6170706c65"), "observed\t0");
        assert_eq!(process_line("rx\t6170706c65\t6170706c65"), "observed\t1");
        assert_eq!(process_line("rx\t62616e616e61\t6170706c65"), "observed\t0");
        assert_eq!(
            process_line("rxGlobal\t6170706c65206170706c65\t6170706c65"),
            "observed\t1"
        );
        assert_eq!(
            process_line("rxGlobal\t62616e616e61\t6170706c65"),
            "observed\t0"
        );
        assert_eq!(process_line("rxGlobal\t\t"), "observed\t1");
        assert_eq!(
            process_line("rxGlobal\t6170706c65\t5b"),
            "invalid_regex_parameter"
        );
        assert_eq!(process_line("unconditionalMatch\t00\t"), "observed\t1");
        assert_eq!(process_line("pmFromFile\t00\t"), "not_supported_operator");
        assert_eq!(process_line("validateUrlEncoding\t2547\t"), "observed\t1");
        assert_eq!(process_line("validateUtf8Encoding\t80\t"), "observed\t1");
        assert_eq!(process_line("pm\t00ff\tff"), "observed\t1");
        assert_eq!(process_line("pm\t62616e616e61\t6170706c65"), "observed\t0");
        assert_eq!(
            process_line("rx\t6170706c65\t5b"),
            "invalid_regex_parameter"
        );
        assert_eq!(process_line("rx\t00ff\t2e"), "observed\t1");
        assert_eq!(process_line("validateByteRange\t41\t3635"), "observed\t0");
        assert_eq!(
            process_line("validateByteRange\t41\t393939"),
            "invalid_byte_range_parameter"
        );
    }
    #[test]
    fn missing_fields_is_an_error() {
        assert_eq!(process_line("eq\t30"), "adapter_field_count");
    }
    #[test]
    fn binary_input_is_not_text_decoded() {
        assert_eq!(process_line("contains\t00ff\tff"), "observed\t1");
    }
}

#[cfg(test)]
mod ip_match_component_tests {
    use super::process_line;
    use modsec::operators::IpMatch;

    fn replay(parameter: &str, input: &str) -> String {
        let hex = |value: &str| {
            value
                .bytes()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        process_line(&format!(
            "component-ipMatch\t{}\t{}",
            hex(input),
            hex(parameter)
        ))
    }

    #[test]
    fn original_ordinal_16_keeps_initialization_and_evaluation_distinct() {
        assert_eq!(
            replay("10.0.0.0/100", "10.10.10.11"),
            "initialized\t0\tobserved\t0"
        );
        assert!(IpMatch::parse("10.0.0.0/100").is_err());
    }

    #[test]
    fn documentation_controls_use_real_retained_prefixes() {
        for (parameter, subject, initialized, matched) in [
            ("192.0.2.0/100", "192.0.2.1", 0, 0),
            ("192.0.2.0/24", "192.0.2.1", 1, 1),
            ("192.0.2.0/24", "198.51.100.1", 1, 0),
            ("192.0.2.1/32", "192.0.2.1", 1, 1),
            ("", "192.0.2.1", 1, 0),
            ("192.0.2.0/24,198.51.100.0/100", "192.0.2.1", 0, 1),
        ] {
            assert_eq!(
                replay(parameter, subject),
                format!("initialized\t{initialized}\tobserved\t{matched}")
            );
            assert_eq!(IpMatch::parse(parameter).is_ok(), initialized == 1);
        }
    }

    #[test]
    fn verification_transport_errors_do_not_become_component_results() {
        assert_eq!(process_line("component-ipMatch\tzz\t"), "invalid_hex");
        assert_eq!(
            process_line("component-ipMatch\t\tff"),
            "invalid_ipmatch_parameter"
        );
        // The existing production-style adapter route is still strict.
        assert_eq!(
            process_line("ipMatch\t3139322e302e322e31\t3139322e302e322e302f313030"),
            "invalid_ipmatch_parameter"
        );
    }

    #[test]
    fn public_admission_remains_strict_with_verification_feature_enabled() {
        for parameter in ["192.0.2.0/100", "192.0.2.0/24,198.51.100.0/100"] {
            let source = format!(
                "SecRule REQUEST_METHOD \"@ipMatch {parameter}\" \"id:2539,phase:1,pass,nolog\"\n"
            );
            assert!(modsec::Engine.load(&source).is_err());
        }
    }
}
