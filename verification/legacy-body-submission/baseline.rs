use modsec::{Engine, Header, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules = Engine.load(include_str!("../request-reject-phase/base.conf"))?;
    let bytes = Vec::from(&b"bananaaaa"[..]);
    let headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    for origin in ["construction", "set", "attach"] {
        let request = Request::new("POST").with_headers(&headers);
        let request = if origin == "construction" {
            request.with_request_body(&bytes)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        tx.process_request_headers()?;
        match origin {
            "set" => tx.set_request_body(&bytes)?,
            "attach" => tx.attach_request_body(&bytes)?,
            _ => (),
        }
        println!(
            "{origin}: submit={:?} retained={:?}",
            tx.submit_request_body(&bytes),
            tx.request_body()
        );
        println!(
            "{origin}: phase2={:?} bodyphase={:?}",
            tx.process_request_body(),
            tx.tx_get("bodyphase")?
        );
    }
    Ok(())
}
