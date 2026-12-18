//! Offline paired public client for processor-error macro assignment.
use modsec::{Engine, Header, Request};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = env::args().nth(1).ok_or("expected fixture directory")?;
    let rules = Engine.load(&fs::read_to_string(format!("{directory}/copy.conf"))?)?;
    for line in fs::read_to_string(format!("{directory}/cases.tsv"))?.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let body = fs::read(format!("{directory}/{}", fields[2]))?;
        let headers = [Header {
            name: b"Content-Type",
            value: fields[1].as_bytes(),
        }];
        let response_headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?q=plum")
                .with_headers(&headers)
                .with_request_body(&body)
                .with_response_headers(&response_headers)
                .with_response_body(b"fruit"),
        );
        println!(
            "CASE {} bytes={} type={} body={:?}",
            fields[0],
            body.len(),
            fields[1],
            String::from_utf8_lossy(&body)
        );
        println!("HOST request_headers {:?}", tx.process_request_headers()?);
        println!(
            "HOST request_body {:?} processor={:?}",
            tx.process_request_body()?,
            tx.request_body_processor_error()
        );
        println!("HOST response_headers {:?}", tx.process_response_headers()?);
        println!("HOST response_body {:?}", tx.process_response_body()?);
        println!("HOST logging {:?}", tx.process_logging()?);
        for message in tx.messages() {
            println!(
                "MESSAGE id={} data={:?}",
                message.rule_id,
                message.logdata.as_deref().unwrap_or("")
            );
        }
        for key in ["single", "independent", "repeated"] {
            println!("TX {key} {:?}", tx.tx_get(key)?);
        }
        println!("END {}", fields[0]);
    }
    Ok(())
}
