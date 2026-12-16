//! Run the T-1318 JSON body-cap cases against the shared rule fixture.
//! Usage: cargo run -p modsec --example t1318_json_cap -- <rules.conf>
use modsec::{Engine, Header, Outcome, Request};
use std::{env, fs, process::ExitCode};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("usage: t1318_json_cap <rules.conf>")?;
    let rules = fs::read_to_string(path)?;
    let engine = Engine.load(&rules)?;
    // Same ordered fresh transactions and inputs as the paired native client.
    let cases: [(&str, &[u8], &[u8]); 6] = [
        (
            "below",
            b"application/json",
            include_bytes!("../../../verification/gaps/t1318/below.json"),
        ),
        (
            "equal",
            b"application/json",
            include_bytes!("../../../verification/gaps/t1318/equal.json"),
        ),
        (
            "over",
            b"application/json",
            include_bytes!("../../../verification/gaps/t1318/inbound-error-over.json"),
        ),
        (
            "fresh_equal",
            b"application/json",
            include_bytes!("../../../verification/gaps/t1318/equal.json"),
        ),
        (
            "plain_over",
            b"text/plain",
            include_bytes!("../../../verification/gaps/t1318/inbound-error-over.json"),
        ),
        (
            "fresh_below",
            b"application/json",
            include_bytes!("../../../verification/gaps/t1318/below.json"),
        ),
    ];
    for (name, content_type, body) in cases {
        let headers = [Header {
            name: b"Content-Type",
            value: content_type,
        }];
        let mut tx = engine.transaction(
            Request::with_uri(b"POST", b"/fruit?q=plum")
                .with_headers(&headers)
                .with_request_body(body),
        );
        let phase1 = tx.process_request_headers()?;
        let phase2 = tx.process_request_body();
        let phase3 = tx.process_response_headers();
        let phase4 = tx.process_response_body();
        let phase5 = tx.process_logging();
        let decision = tx.request_body_decision();
        println!(
            "CASE {name} bytes={} type={} phase1={phase1:?} phase2={phase2:?} phase3={phase3:?} phase4={phase4:?} phase5={phase5:?} inspected={} inbound_error={} rejected={} body_args={:?} messages={:?}",
            body.len(),
            String::from_utf8_lossy(content_type),
            decision.map_or(0, |d| d.inspected_body().len()),
            decision.is_some_and(|d| d.inbound_data_error()),
            decision.is_some_and(|d| d.rejected()),
            tx.request_body_arguments(),
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref(), m.logdata.as_deref()))
                .collect::<Vec<_>>(),
        );
        if matches!(phase2, Ok(Outcome::RequestBodyRejected { .. })) {
            println!("HOST rejected status=403");
        } else {
            println!("HOST continues");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
