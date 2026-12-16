use modsec::{Engine, Header, Request};
fn hex(b: &[u8]) -> String { b.iter().map(|v| format!("{v:02x}")).collect() }
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let rules = Engine.load(&std::fs::read_to_string(&a[1])?)?;
    for schedule in ["single", "ordinary_twice", "optin_twice", "optin_thrice"] {
        for (label, file) in [("hit", "hit.body"), ("miss", "miss.body"), ("fresh", "hit.body")] {
            let body = std::fs::read(format!("{}/{file}", a[2]))?;
            let headers = [Header { name: b"Content-Type", value: b"text/plain" }];
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit")
                .with_response_headers(&headers).with_response_status(200)
                .with_response_protocol(b"HTTP/1.1").with_response_body(&body));
            println!("CASE\t{schedule}\t{label}");
            println!("RET\tp1\t{:?}", tx.process_request_headers()?);
            println!("RET\tp2\t{:?}", tx.process_request_body()?);
            println!("RET\tp3\t{:?}", tx.process_response_headers()?);
            let calls = match schedule { "single" => 1, "optin_thrice" => 3, _ => 2 };
            for i in 1..=calls {
                let result = if i > 1 && schedule.starts_with("optin") {
                    #[cfg(feature="replay")]
                    { tx.reprocess_response_body()? }
                    #[cfg(not(feature="replay"))]
                    { tx.process_response_body()? }
                } else { tx.process_response_body()? };
                println!("RET\tp4_{i}\t{result:?}");
                println!("SNAP\tp4_{i}\t{}", tx.messages().len());
            }
            println!("RET\tp5\t{:?}", tx.process_logging()?);
            for m in tx.messages() {
                println!("MSG\t{}\t{}\t{}", m.rule_id,
                    hex(m.message.as_deref().unwrap_or("").as_bytes()),
                    hex(m.logdata.as_deref().unwrap_or("").as_bytes()));
            }
            assert_eq!(tx.response_body(), Some(body.as_slice()));
            assert!(std::ptr::eq(tx.response_body().ok_or("missing retained body")?.as_ptr(), body.as_ptr()));
            println!("BODY\t{}", hex(tx.response_body().ok_or("missing retained body")?));
            for key in ["calls", "hits"] {
                println!("TX\t{key}\t{}", tx.tx_get(key)?.map(hex).unwrap_or_else(|| "absent".into()));
            }
        }
    }
    Ok(())
}
