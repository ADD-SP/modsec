//! Local public-API probe; no network traffic or oracle instrumentation.
use modsec::{Engine, Header, Outcome, Request};
use std::io::{self, BufRead};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules = Engine.load_file(std::env::args().nth(1).ok_or("missing profile")?)?;
    println!(
        "CONFIG\t{}\t{}",
        rules.response_body_access(),
        rules.response_body_limit()
    );
    for line in io::stdin().lock().lines() {
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 3 {
            return Err("expected name, MIME, length".into());
        }
        let size: usize = fields[2].parse()?;
        if size > 524_289 {
            return Err("fixture length exceeds local probe bound".into());
        }
        let pattern: &[u8] = match fields[1] {
            "application/json" => br#"{"fruit":"pear"}"#,
            "text/xml" => b"<fruit>pear</fruit>",
            "text/html" => b"<p>pear</p>",
            _ => b"pear ",
        };
        let body: Vec<u8> = pattern.iter().copied().cycle().take(size).collect();
        let request_headers = [
            Header {
                name: b"Host",
                value: b"fruit.invalid",
            },
            Header {
                name: b"User-Agent",
                value: b"Local compatibility check",
            },
            Header {
                name: b"Accept",
                value: b"*/*",
            },
        ];
        let response_headers = if fields[1] == "-" {
            vec![]
        } else {
            vec![Header {
                name: b"Content-Type",
                value: fields[1].as_bytes(),
            }]
        };
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", b"/fruit").with_headers(&request_headers));
        let p1 = tx.process_request_headers()?;
        let p2 = tx.process_request_body()?;
        tx.attach_response_headers(&response_headers)?;
        let p3 = tx.process_response_headers()?;
        let submission = tx.submit_response_body(&body)?;
        println!(
            "SUBMIT\t{}\t{}\t{}",
            fields[0],
            submission.retained_len,
            submission.intervention_status.unwrap_or(0)
        );
        let p4 = tx.process_response_body()?;
        let p5 = tx.process_logging()?;
        println!(
            "PHASE\t{}\t{}\t{}\t{}\t{}\t{}",
            fields[0],
            p1 == Outcome::Continue,
            p2 == Outcome::Continue,
            p3 == Outcome::Continue,
            p4 == Outcome::Continue,
            p5 == Outcome::Continue
        );
        for name in [b"RESPONSE_BODY".as_slice(), b"TX:outbound_anomaly_score"] {
            let values = tx.readback(name)?;
            print!("VALUE\t{}\t{}\t", fields[0], String::from_utf8_lossy(name));
            match values.and_then(|v| v.into_iter().next()) {
                Some(value) => {
                    for byte in value.bytes.iter() {
                        print!("{byte:02x}");
                    }
                }
                None => print!("-"),
            }
            println!();
        }
        for message in tx.messages() {
            println!("MESSAGE\t{}\t{}", fields[0], message.rule_id);
        }
    }
    Ok(())
}
