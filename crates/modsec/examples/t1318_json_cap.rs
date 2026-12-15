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
    // The focused logdata matrix plus the separate INBOUND_DATA_ERROR controls.
    let mut cases: Vec<(&str, &[u8], &[u8])> = vec![
        (
            "apple",
            b"application/json" as &[u8],
            br#"{"fruit":"apple"}"#,
        ),
        ("pear", b"application/json" as &[u8], br#"{"fruit":"pear"}"#),
        ("fig", b"application/json" as &[u8], br#"{"fruit":"fig"}"#),
        (
            "fresh_pear",
            b"application/json" as &[u8],
            br#"{"fruit":"pear"}"#,
        ),
        (
            "fresh_plain_pear",
            b"text/plain" as &[u8],
            br#"{"fruit":"pear"}"#,
        ),
    ];
    cases.extend([
        (
            "below",
            b"application/json" as &[u8],
            &include_bytes!("../../../verification/gaps/t1318/below.json")[..],
        ),
        (
            "equal",
            b"application/json" as &[u8],
            &include_bytes!("../../../verification/gaps/t1318/equal.json")[..],
        ),
        (
            "over",
            b"application/json" as &[u8],
            &include_bytes!("../../../verification/gaps/t1318/inbound-error-over.json")[..],
        ),
        (
            "fresh_equal",
            b"application/json" as &[u8],
            &include_bytes!("../../../verification/gaps/t1318/equal.json")[..],
        ),
        (
            "plain_over",
            b"text/plain" as &[u8],
            &include_bytes!("../../../verification/gaps/t1318/inbound-error-over.json")[..],
        ),
        (
            "fresh_below",
            b"application/json" as &[u8],
            &include_bytes!("../../../verification/gaps/t1318/below.json")[..],
        ),
    ]);
    for (name, content_type, body) in cases {
        let content_length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: content_type,
            },
            Header {
                name: b"Content-Length",
                value: content_length.as_bytes(),
            },
        ];
        let mut tx = engine.transaction(
            Request::with_uri(b"POST", b"/fruit?q=plum")
                .with_headers(&headers)
                .with_request_body(body),
        );
        let phase1 = tx.process_request_headers()?;
        let phase2 = tx.process_request_body();
        let phase5 = tx.process_logging();
        let decision = tx.request_body_decision();
        println!(
            "CASE {name} bytes={} type={} phase1={phase1:?} phase2={phase2:?} phase5={phase5:?} inspected={} inbound_error={} rejected={} body_args={:?} messages={:?}",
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
