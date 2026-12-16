//! Replay matched RESPONSE_BODY macro fixtures through either Rust body API.
//! Run with CONFIG INPUTS submit|attach|submit-skip-p4|attach-skip-p4.
use modsec::{Engine, Header, Request};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let config = args
        .next()
        .ok_or("usage: response_body_macro_replay CONFIG INPUTS submit|attach|submit-skip-p4|attach-skip-p4")?;
    let inputs = args.next().ok_or("missing INPUTS")?;
    let mode = args.next().ok_or("missing submit|attach")?;
    if !["submit", "attach", "submit-skip-p4", "attach-skip-p4"].contains(&mode.as_str()) {
        return Err("mode must be submit or attach".into());
    }
    let rules = Engine.load(&fs::read_to_string(config)?)?;
    for line in fs::read_to_string(inputs)?.lines() {
        let mut fields = line.splitn(3, '\t');
        let label = fields.next().ok_or("missing label")?;
        let media = fields.next().ok_or("missing media")?.as_bytes();
        let body = fields.next().ok_or("missing body field")?.as_bytes();
        let no_append = label.ends_with("no-append");
        let length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: media,
            },
            Header {
                name: b"Content-Length",
                value: length.as_bytes(),
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/fruit")
                .with_protocol(b"1.1")
                .with_response_status(200)
                .with_response_protocol(b"HTTP/1.1")
                .with_response_headers(&headers),
        );
        let p3 = tx.process_response_headers()?;
        let submission = if no_append {
            None
        } else if mode.starts_with("submit") {
            Some(format!("{:?}", tx.submit_response_body(body)?))
        } else {
            tx.attach_response_body(body)?;
            None
        };
        println!(
            "case={label} api={mode} phase3={p3:?} submission={submission:?} host={:?} retained={:?} messages={:?}",
            tx.response_body(),
            tx.retained_response_body(),
            messages(&tx)
        );
        if !mode.ends_with("skip-p4") {
            let p4 = tx.process_response_body();
            println!(
                "phase4={p4:?} host={:?} retained={:?} messages={:?}",
                tx.response_body(),
                tx.retained_response_body(),
                messages(&tx)
            );
        } else {
            println!(
                "phase4=skipped host={:?} retained={:?} messages={:?}",
                tx.response_body(),
                tx.retained_response_body(),
                messages(&tx)
            );
        }
        let p5 = tx.process_logging();
        println!(
            "phase5={p5:?} host={:?} retained={:?} messages={:?}",
            tx.response_body(),
            tx.retained_response_body(),
            messages(&tx)
        );
    }
    Ok(())
}

fn messages<'a>(tx: &'a modsec::Transaction<'_, '_>) -> Vec<(Option<&'a str>, Option<&'a str>)> {
    tx.messages()
        .iter()
        .map(|message| (message.message.as_deref(), message.logdata.as_deref()))
        .collect()
}
