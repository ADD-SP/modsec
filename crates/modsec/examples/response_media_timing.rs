//! Public-API Rust half of the isolated response-media/body-limit probe.
//! Run with `cargo run --locked -p modsec --example response_media_timing -- \
//! verification/probes/paired-media/shared.conf`.
use modsec::{Engine, Header, Request};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("usage: response_media_timing SHARED_RULE_FILE")?;
    let rules_text = fs::read_to_string(path)?;
    let rules = Engine.load(&rules_text)?;
    for (label, media, body) in [
        ("at_limit", b"text/plain".as_slice(), b"apple".as_slice()),
        ("one_over", b"text/plain", b"apples"),
        ("one_over_other", b"application/json", b"apples"),
    ] {
        let headers = [Header {
            name: b"Content-Type",
            value: media,
        }];
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
        let phase3 = tx.process_response_headers();
        let append = tx.attach_response_body(body);
        println!(
            "case={label} phase3={phase3:?} append={append:?} host_body_after_append={:?}",
            tx.response_body()
        );
        match append {
            Ok(()) => {
                let phase4 = tx.process_response_body();
                println!(
                    "case={label} phase4={phase4:?} host_body_after_phase4={:?} markers={:?}",
                    tx.response_body(),
                    tx.messages()
                );
                let phase5 = tx.process_logging();
                println!(
                    "case={label} phase5={phase5:?} host_body_after_phase5={:?} markers={:?}",
                    tx.response_body(),
                    tx.messages()
                );
            }
            Err(error) => {
                println!("case={label} phase4=not-run phase5=not-run append_error={error:?}")
            }
        }
    }
    Ok(())
}
