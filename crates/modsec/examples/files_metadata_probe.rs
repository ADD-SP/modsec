//! Local public-API counterpart to verification/files-host-metadata/native.cpp.
use modsec::{Engine, Header, Request, UploadMetadata};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let rules = Engine.load(&std::fs::read_to_string(&args[1])?)?;
    let body = std::fs::read(&args[2])?;
    let headers = [Header {
        name: b"Content-Type",
        value: args[3].as_bytes(),
    }];
    let host = [UploadMetadata {
        field_name: b"fruit",
        file_name: b"host.txt",
    }];
    for i in 0..2 {
        println!("transaction {i}");
        let request = if i == 0 {
            let r = Request::with_uri(b"POST", b"/fruit")
                .with_headers(&headers)
                .with_request_body(&body);
            if args.get(4).is_some_and(|s| s == "host") {
                r.with_upload_metadata(&host)
            } else {
                r
            }
        } else {
            Request::with_uri(b"GET", b"/fruit")
        };
        let mut tx = rules.transaction(request);
        println!("headers {:?}", tx.process_request_headers());
        println!("body {:?}", tx.process_request_body());
        println!("response {:?}", tx.process_response_headers());
        for (n, m) in tx.messages().iter().enumerate() {
            println!(
                "log {} {}",
                m.rule_id,
                String::from_utf8_lossy(tx.message_logdata_bytes(n).unwrap_or_default())
            );
        }
    }
    Ok(())
}
