//! Offline explicit-byte public lifecycle client; no HTTP server or fixture inference.
use modsec::{Engine, Header, LogDeliveryObservation, Observer, PhaseEvent, Request};
use std::io::{self, Read};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
#[derive(Debug)]
struct Logs;
impl Observer for Logs {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        println!(
            "CALLBACK\t{}\t{}\t{}\t{}\t{}",
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.occurrence,
            hex(format!("{event:?}").as_bytes())
        );
    }
}
fn number(input: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_be_bytes(bytes))
}
fn bytes(input: &mut impl Read) -> io::Result<Vec<u8>> {
    let size = number(input)?;
    if size > 16 * 1024 * 1024 {
        return Err(io::Error::other("field too large"));
    }
    let mut value = vec![0; size as usize];
    input.read_exact(&mut value)?;
    Ok(value)
}
fn headers(input: &mut impl Read) -> io::Result<Vec<(Vec<u8>, Vec<u8>)>> {
    let count = number(input)?;
    if count > 10000 {
        return Err(io::Error::other("too many headers"));
    }
    (0..count)
        .map(|_| Ok((bytes(input)?, bytes(input)?)))
        .collect()
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let profile = std::env::args_os()
        .nth(1)
        .ok_or("missing explicit profile file")?;
    let mut input = io::stdin().lock();
    let mut magic = [0; 4];
    input.read_exact(&mut magic)?;
    let request_prefix = &magic == b"MEX2";
    if !request_prefix && &magic != b"MEX1" {
        return Err("invalid magic".into());
    }
    let count = number(&mut input)?;
    if count == 0 || count > 10000 {
        return Err("invalid transaction count".into());
    }
    let (set, reads) = match Engine.load_file_with_receipt(profile) {
        Ok(value) => value,
        Err(error) => {
            println!("LOAD\terror\t{}", hex(format!("{error:?}").as_bytes()));
            return Err(error.into());
        }
    };
    println!("LOAD\tok");
    // Public readback is deliberately separate from source identity and admission.
    let mode = match set.rule_engine_mode_setting() {
        modsec::RuleEngineModeSetting::PropertyNotSet => "unset",
        modsec::RuleEngineModeSetting::Explicit(modsec::RuleEngineMode::Off) => "0",
        modsec::RuleEngineModeSetting::Explicit(modsec::RuleEngineMode::On) => "1",
        modsec::RuleEngineModeSetting::Explicit(modsec::RuleEngineMode::DetectionOnly) => "2",
    };
    println!("CONFIG\trule_engine_mode\t{mode}");
    println!(
        "CONFIG\trequest_body_access\t{}",
        u8::from(set.request_body_policy().access == modsec::BodyAccess::On)
    );
    println!(
        "CONFIG\tresponse_body_access\t{}",
        u8::from(set.response_body_access())
    );
    println!(
        "CONFIG\trequest_body_limit\t{}",
        set.request_body_policy().limit
    );
    println!(
        "CONFIG\trequest_body_no_files_limit\t{}",
        set.request_body_policy().no_files_limit
    );
    println!("CONFIG\tresponse_body_limit\t{}", set.response_body_limit());
    println!(
        "CONFIG\tjson_depth_limit\t{}",
        set.request_body_json_depth_limit()
    );
    println!("CONFIG\targuments_limit\t{}", set.arguments_limit());
    println!("CONFIG\tpcre_match_limit\t{}", set.pcre_match_limit());
    for (i, read) in reads.iter().enumerate() {
        use std::os::unix::ffi::OsStrExt;
        let digest = read.bytes.iter().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        println!(
            "SOURCE\t{i}\t{}\t{}\t{digest:016x}",
            hex(read.resolved_path.as_os_str().as_bytes()),
            read.bytes.len()
        );
    }
    let set = set.with_phase_observer(Logs);
    for ordinal in 0..count {
        let method = bytes(&mut input)?;
        let uri = bytes(&mut input)?;
        let protocol = bytes(&mut input)?;
        let remote = bytes(&mut input)?;
        let remote_port = bytes(&mut input)?;
        let server = bytes(&mut input)?;
        let server_port = bytes(&mut input)?;
        let raw_headers = headers(&mut input)?;
        let body = bytes(&mut input)?;
        let (status, response_protocol, raw_response_headers, response_body) = if request_prefix {
            (None, Vec::new(), Vec::new(), Vec::new())
        } else {
            let status = u16::try_from(number(&mut input)?)?;
            if !(100..=599).contains(&status) {
                return Err("invalid response status".into());
            }
            (
                Some(status),
                bytes(&mut input)?,
                headers(&mut input)?,
                bytes(&mut input)?,
            )
        };
        let headers: Vec<_> = raw_headers
            .iter()
            .map(|(name, value)| Header { name, value })
            .collect();
        let response_headers: Vec<_> = raw_response_headers
            .iter()
            .map(|(name, value)| Header { name, value })
            .collect();
        let request = Request::with_uri(&method, &uri)
            .with_protocol(&protocol)
            .with_remote_addr(&remote)
            .with_remote_port(&remote_port)
            .with_server_addr(&server)
            .with_server_port(&server_port)
            .with_headers(&headers);
        let mut tx = set.transaction(request);
        println!("TX\t{ordinal}\t{}", tx.observer_transaction_id());
        // Host policy: run each phase exactly once even when the preceding phase
        // returned an intervention/error; preserve the engine's own rejection.
        macro_rules! phase {
            ($name:literal, $call:expr) => {{
                let result = $call;
                println!(
                    "PHASE\t{ordinal}\t{}\t{}\t{}",
                    tx.observer_transaction_id(),
                    $name,
                    hex(format!("{result:?}").as_bytes())
                );
                for (position, (message, context)) in
                    tx.messages().iter().zip(tx.message_contexts()).enumerate()
                {
                    println!(
                        "MESSAGE\t{ordinal}\t{}\t{}\t{position}\t{}\t{}\t{}",
                        context.transaction_id,
                        $name,
                        message.rule_id,
                        context.phase,
                        hex(format!("message={message:?}; context={context:?}").as_bytes())
                    );
                    let optional =
                        |value: Option<&[u8]>| value.map(hex).unwrap_or_else(|| "-".to_owned());
                    println!(
                        "MESSAGE_BYTES\t{ordinal}\t{}\t{}\t{position}\t{}\t{}\t{:?}",
                        context.transaction_id,
                        $name,
                        optional(tx.message_text_bytes(position)),
                        optional(tx.message_logdata_bytes(position)),
                        tx.message_tag_bytes(position)
                            .map(|tags| tags.iter().map(|tag| hex(tag)).collect::<Vec<_>>())
                    );
                }
                let stored_ids = tx
                    .messages()
                    .iter()
                    .map(|message| message.rule_id.to_string())
                    .collect::<Vec<_>>();
                println!(
                    "STORED\t{ordinal}\t{}\t{}\t{}\t{}",
                    tx.observer_transaction_id(),
                    $name,
                    stored_ids.len(),
                    stored_ids.join(",")
                );
            }};
        }
        phase!("CONNECTION", tx.process_connection());
        phase!("REQUEST_HEADERS", tx.process_request_headers());
        println!(
            "SUBMIT_REQUEST_BODY\t{ordinal}\t{}",
            hex(format!("{:?}", tx.set_request_body(&body)).as_bytes())
        );
        phase!("REQUEST_BODY", tx.process_request_body());
        if request_prefix {
            println!("PREFIX_END\t{ordinal}\t{}", tx.observer_transaction_id());
            continue;
        }
        // Response metadata is attached only at the host response boundary.
        for (name, result) in [
            ("headers", tx.attach_response_headers(&response_headers)),
            (
                "status",
                tx.attach_response_status(status.ok_or("missing response status")?),
            ),
            ("protocol", tx.attach_response_protocol(&response_protocol)),
        ] {
            println!(
                "ATTACH\t{ordinal}\t{name}\t{}",
                hex(format!("{result:?}").as_bytes())
            );
        }
        phase!("RESPONSE_HEADERS", tx.process_response_headers());
        println!(
            "SUBMIT_RESPONSE_BODY\t{ordinal}\t{}",
            hex(format!("{:?}", tx.submit_response_body(&response_body)).as_bytes())
        );
        phase!("RESPONSE_BODY", tx.process_response_body());
        phase!("LOGGING", tx.process_logging());
        for (position, message) in tx.retained_messages().iter().enumerate() {
            println!(
                "RETAINED\t{ordinal}\t{}\t{position}\t{}",
                tx.observer_transaction_id(),
                hex(format!("{message:?}").as_bytes())
            );
        }
        // Finite CRS startup observations; missing and present-empty stay distinct.
        for name in [
            "crs_setup_version",
            "blocking_paranoia_level",
            "detection_paranoia_level",
            "inbound_anomaly_score_threshold",
            "outbound_anomaly_score_threshold",
            "sampling_percentage",
            "inbound_anomaly_score",
            "outbound_anomaly_score",
        ] {
            let value = tx.tx_get(name)?;
            println!(
                "TX_VALUE\t{ordinal}\t{}\t{name}\t{}",
                tx.observer_transaction_id(),
                value.map_or_else(|| "-".to_owned(), hex)
            );
        }
        println!("END\t{ordinal}\t{}", tx.observer_transaction_id());
    }
    let mut trailing = [0];
    if input.read(&mut trailing)? != 0 {
        return Err("trailing bytes".into());
    }
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR\t{error}");
        std::process::exit(2);
    }
}
