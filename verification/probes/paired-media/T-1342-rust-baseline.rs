use modsec::{Engine, Header, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let configs = std::env::args().skip(1).collect::<Vec<_>>();
    for config in configs {
        let rules = Engine.load(&std::fs::read_to_string(&config)?)?;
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
            let request = Request::with_uri(b"GET", b"/fruit")
                .with_protocol(b"1.1")
                .with_response_status(200)
                .with_response_protocol(b"HTTP/1.1")
                .with_response_headers(&headers);
            let mut tx = rules.transaction(request);
            let phase3 = tx.process_response_headers();
            let attach = tx.attach_response_body(body);
            println!(
                "cfg={config} case={label} input={body:?} phase3={phase3:?} status={:?} protocol={:?} attach={attach:?} borrowed={:?}",
                tx.response_status(),
                tx.response_protocol(),
                tx.response_body()
            );
            let phase4 = tx.process_response_body();
            println!(
                "phase4={phase4:?} borrowed={:?} messages={:?}",
                tx.response_body(),
                tx.messages()
                    .iter()
                    .map(|message| message.message.clone())
                    .collect::<Vec<_>>()
            );
            let phase5 = tx.process_logging();
            println!("phase5={phase5:?} borrowed={:?}", tx.response_body());
        }
    }
    Ok(())
}
