//! Minimal public-API driver for official SecLang fixture rule arrays.
//! Feed extracted rule lines on stdin and run from the fixture's documented cwd.
use modsec::{Engine, Header, Request};
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut source = String::new();
    io::stdin().read_to_string(&mut source)?;
    let rules = match Engine.load(&source) {
        Ok(rules) => {
            println!("load=Ok");
            rules
        }
        Err(error) => {
            println!("load=Err({:?}): {error}", error.kind());
            return Ok(());
        }
    };
    let headers = [
        Header {
            name: b"User-Agent",
            value: b"My sweet little browser",
        },
        Header {
            name: b"Host",
            value: b"localhost",
        },
        Header {
            name: b"Cookie",
            value: b"PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120",
        },
    ];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/?key=value&key=other_value").with_headers(&headers),
    );
    for (name, outcome) in [
        ("request_headers", tx.process_request_headers()),
        ("request_body", tx.process_request_body()),
        ("response_headers", tx.process_response_headers()),
        ("response_body", tx.process_response_body()),
        ("logging", tx.process_logging()),
    ] {
        match outcome {
            Ok(outcome) => println!("{name}=Ok({outcome:?})"),
            Err(error) => println!("{name}=Err({error:?})"),
        }
    }
    for (i, message) in tx.messages().iter().enumerate() {
        println!("message[{i}]={message:?}");
    }
    Ok(())
}
