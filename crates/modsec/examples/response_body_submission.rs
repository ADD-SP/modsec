//! Demonstrate a response-limit decision at body submission, separately from phase four.
//! Run with `cargo run --locked -p modsec --example response_body_submission -- CONFIG`.
use modsec::{Engine, Header, Request};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .ok_or("usage: response_body_submission CONFIG")?;
    let rules = Engine.load(&fs::read_to_string(&path)?)?;
    for (label, media, body) in [
        ("text/plain-4", b"text/plain".as_slice(), b"pear".as_slice()),
        ("text/plain-5", b"text/plain", b"peach"),
        ("text/plain-6", b"text/plain", b"banana"),
        (
            "application/octet-stream-4",
            b"application/octet-stream",
            b"pear",
        ),
        (
            "application/octet-stream-5",
            b"application/octet-stream",
            b"peach",
        ),
        (
            "application/octet-stream-6",
            b"application/octet-stream",
            b"banana",
        ),
    ] {
        let content_length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: media,
            },
            Header {
                name: b"Content-Length",
                value: content_length.as_bytes(),
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/fruit")
                .with_protocol(b"1.1")
                .with_response_status(200)
                .with_response_protocol(b"HTTP/1.1")
                .with_response_headers(&headers),
        );
        let phase3 = tx.process_response_headers()?;
        let submission = tx.submit_response_body(body)?;
        println!(
            "case={label} phase3={phase3:?} status={:?} protocol={:?} submission={submission:?} host={:?} retained={:?}",
            tx.response_status(),
            tx.response_protocol(),
            tx.response_body(),
            tx.retained_response_body()
        );
        let phase4 = tx.process_response_body();
        println!(
            "phase4={phase4:?} host={:?} retained={:?} messages={:?}",
            tx.response_body(),
            tx.retained_response_body(),
            tx.messages()
                .iter()
                .map(|message| message.message.as_deref())
                .collect::<Vec<_>>()
        );
        let phase5 = tx.process_logging();
        println!(
            "phase5={phase5:?} retained={:?} messages={:?}",
            tx.retained_response_body(),
            tx.messages()
                .iter()
                .map(|message| (message.message.as_deref(), message.logdata.as_deref()))
                .collect::<Vec<_>>()
        );
    }
    Ok(())
}
