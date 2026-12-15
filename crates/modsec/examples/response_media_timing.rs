//! Public-API Rust half of the isolated response-media/body-limit probe.
//! Usage: cargo run -p modsec --example response_media_timing -- <shared-rule-file>
use modsec::{Engine, Header, Request};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("usage: response_media_timing RULE_FILE")?;
    let rules = fs::read_to_string(path)?;
    let engine = Engine.load(&rules)?;
    for (label, media, body) in [
        (
            "plain-at-limit",
            b"text/plain".as_slice(),
            b"pear".as_slice(),
        ),
        ("plain-over-limit", b"text/plain", b"pears"),
        ("other-at-limit", b"application/json", b"pear"),
        ("other-over-limit", b"application/json", b"pears"),
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value: media,
        }];
        let mut tx = engine.transaction(Request::new("GET").with_response_headers(&headers));
        let append = tx.attach_response_body(body);
        println!(
            "case={label} append={append:?} host_body_before_phase={:?}",
            tx.response_body()
        );
        match append {
            Ok(()) => {
                let phase4 = tx.process_response_body();
                println!(
                    "case={label} phase4={phase4:?} host_body_after_phase4={:?}",
                    tx.response_body()
                );
                let phase5 = tx.process_logging();
                println!(
                    "case={label} phase5={phase5:?} messages={:?} host_body_after_phase5={:?}",
                    tx.messages(),
                    tx.response_body()
                );
            }
            Err(error) => {
                println!("case={label} phase4=not-run phase5=not-run append_error={error:?}")
            }
        }
    }
    Ok(())
}
