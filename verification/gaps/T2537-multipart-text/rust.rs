use modsec::{Engine, Header, Outcome, Request};
use std::{env, fs};
fn main() {
    let p = env::args().nth(1).unwrap();
    let rules = Engine
        .load(&fs::read_to_string(format!("{p}/rules.conf")).unwrap())
        .unwrap();
    println!("LOAD accepted");
    for name in [
        "garden",
        "quoted",
        "parameters",
        "empty",
        "single",
        "fresh",
        "garden",
    ] {
        let fresh = name == "fresh";
        let body = if fresh {
            Vec::new()
        } else {
            fs::read(format!("{p}/{name}.body")).unwrap()
        };
        let content_type = if fresh {
            String::new()
        } else {
            fs::read_to_string(format!("{p}/{name}.type")).unwrap()
        };
        let length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: content_type.as_bytes(),
            },
            Header {
                name: b"Content-Length",
                value: length.as_bytes(),
            },
        ];
        let req = Request::with_uri(if fresh { b"GET" } else { b"POST" }, b"/garden");
        let req = if fresh {
            req
        } else {
            req.with_headers(&headers).with_request_body(&body)
        };
        println!("CASE {name} bytes={}", body.len());
        let mut tx = rules.transaction(req);
        for (stage, result) in [
            ("connection", tx.process_connection()),
            ("request_headers", tx.process_request_headers()),
            ("request_body", tx.process_request_body()),
            ("response_headers", tx.process_response_headers()),
            ("response_body", tx.process_response_body()),
            ("logging", tx.process_logging()),
        ] {
            assert_eq!(result.as_ref().unwrap(), &Outcome::Continue);
            println!("HOST {stage} {result:?}");
        }
        for rm in tx.messages() {
            println!(
                "MESSAGE {} {} {}",
                rm.rule_id,
                rm.message.as_deref().unwrap_or(""),
                rm.logdata.as_deref().unwrap_or("")
            );
        }
    }
}
