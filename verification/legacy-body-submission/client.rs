use modsec::{Engine, Header, Outcome, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let config = std::fs::read_to_string(args.next().ok_or("missing config")?)?;
    let origin = args.next().ok_or("missing origin")?;
    let rules = Engine.load(&config)?;
    for (case, body) in [
        ("whole", "banana"),
        ("empty-only", ""),
        ("boundary-whole", "bananaaa"),
        ("beyond-whole", "bananaaaa"),
        ("fresh-whole", "banana"),
    ] {
        let bytes = body.as_bytes().to_vec();
        let headers = [
            Header {
                name: b"Host",
                value: b"fruit.invalid",
            },
            Header {
                name: b"Content-Type",
                value: b"text/plain",
            },
        ];
        let request = Request::with_uri(b"POST", b"/fruit").with_headers(&headers);
        let request = if origin == "construction" {
            request.with_request_body(&bytes)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        tx.process_request_headers()?;
        match origin.as_str() {
            "construction" => (),
            "attach" => tx.attach_request_body(&bytes)?,
            "set" => tx.set_request_body(&bytes)?,
            _ => return Err("unknown origin".into()),
        }
        if args.len() != 0 {
            return Err("unexpected argument".into());
        }
        let append = tx.submit_attached_request_body()?;
        println!(
            "{{\"case\":{case:?},\"stage\":\"append-0\",\"result\":{},\"body_length\":{},\"intervention\":{},\"status\":{},\"logs\":0}}",
            u8::from(append.append_succeeded),
            append.retained_len,
            u8::from(append.intervention_status.is_some()),
            append.intervention_status.unwrap_or(200)
        );
        let mut count = 0;
        for stage in ["phase2", "phase3", "logging"] {
            let outcome = match stage {
                "phase2" => tx.process_request_body()?,
                "phase3" => tx.process_response_headers()?,
                _ => tx.process_logging()?,
            };
            for message in &tx.messages()[count..] {
                println!(
                    "{{\"case\":{case:?},\"stage\":{stage:?},\"id\":{},\"msg\":{:?}}}",
                    message.rule_id,
                    message.message.as_deref().unwrap_or_default()
                );
            }
            count = tx.messages().len();
            let status = match outcome {
                Outcome::Deny { status, .. } | Outcome::RequestBodyRejected { status } => status,
                _ => 200,
            };
            println!(
                "{{\"case\":{case:?},\"stage\":{stage:?},\"result\":1,\"body_length\":{},\"intervention\":{},\"status\":{status},\"logs\":{count}}}",
                tx.request_body().unwrap_or_default().len(),
                u8::from(status != 200)
            );
        }
    }
    Ok(())
}
