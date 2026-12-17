use modsec::{Engine, Header, Request};
use std::{env, fs};

fn snap(transaction: &modsec::Transaction<'_, '_>, case: &str, stage: u8) {
    println!(
        "snapshot case={case} stage={stage} count={}",
        transaction.messages().len()
    );
    for (index, message) in transaction.messages().iter().enumerate() {
        println!(
            "record index={index} id={} phase={} text={:?} data={:?} reason={:?} message={message:?}",
            message.rule_id,
            transaction.message_contexts()[index].phase,
            transaction.message_text_bytes(index),
            transaction.message_logdata_bytes(index),
            transaction.message_match_reason(index),
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let rules = Engine.load_file(&args[1])?;
    println!("load=accepted");
    let input = fs::read_to_string(&args[2])?;
    for line in input.lines() {
        let mut fields = line.split('\t');
        let case = fields.next().unwrap();
        let headers: Vec<_> = fields
            .map(|field| {
                let (name, value) = field.split_once('=').unwrap();
                Header {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                }
            })
            .collect();
        let response_headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let request = Request::with_uri(b"PATCH", b"/palette")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"1997")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80")
            .with_headers(&headers)
            .with_response_headers(&response_headers)
            .with_response_status(200)
            .with_response_protocol(b"HTTP/1.1");
        let mut transaction = rules.transaction(request);
        println!("case={case} input={line:?}");
        snap(&transaction, case, 0);
        println!("connection={:?}", transaction.process_connection());
        println!("p1={:?}", transaction.process_request_headers());
        snap(&transaction, case, 1);
        println!("p2={:?}", transaction.process_request_body());
        snap(&transaction, case, 2);
        println!("p3={:?}", transaction.process_response_headers());
        snap(&transaction, case, 3);
        println!("p4={:?}", transaction.process_response_body());
        snap(&transaction, case, 4);
        println!("p5={:?}", transaction.process_logging());
        snap(&transaction, case, 5);
    }
    Ok(())
}
