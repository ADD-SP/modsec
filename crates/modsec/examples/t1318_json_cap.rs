//! Run the T-1318 ordinary JSON cap cases against a caller-supplied shared rule file.
//! Usage: cargo run -p modsec --example t1318_json_cap -- <rules.conf>
use modsec::{Engine, Header, Outcome, Request};
use std::{env, fs, process::ExitCode};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("usage: t1318_json_cap <rules.conf>")?;
    let rules = fs::read_to_string(path)?;
    let engine = Engine.load(&rules)?;
    let header = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    // Bodies differ only by ordinary benign fruit labels. The native peer uses
    // this same fixture and call order; no malformed input or network is used.
    let cases: [(&str, &[u8]); 4] = [
        ("below", br#"{"fruit":"pear"}"#),
        ("equal", br#"{"fruit":"peach"}"#),
        ("over", br#"{"fruit":"plum"}"#),
        ("fresh", br#"{"fruit":"pear"}"#),
    ];
    for (name, body) in cases {
        let mut tx = engine.transaction(
            Request::with_uri(b"POST", b"/fruit?label=apple")
                .with_headers(&header)
                .with_request_body(body),
        );
        let phase1 = tx.process_request_headers()?;
        let phase2 = tx.process_request_body();
        let decision = tx.request_body_decision();
        println!(
            "CASE {name} bytes={} phase1={phase1:?} phase2={phase2:?} inspected={} inbound_error={} rejected={} messages={:?}",
            body.len(),
            decision.map_or(0, |d| d.inspected_body().len()),
            decision.is_some_and(|d| d.inbound_data_error()),
            decision.is_some_and(|d| d.rejected()),
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref()))
                .collect::<Vec<_>>(),
        );
        if matches!(phase2, Ok(Outcome::RequestBodyRejected { .. })) {
            println!("HOST rejected");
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
