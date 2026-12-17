use modsec::{Engine, Header, Outcome, Request};
pub fn observe(source: &str) -> Result<String, Box<dyn std::error::Error>> {
    use std::fmt::Write;
    let mut out = String::new();
    let rules = Engine.load(source)?;
    let bodies: &[&[u8]] = &[
        b"plum=pear&plum=peach&prune=plum",
        b"plum=peach",
        b"plum=pear&prune=plum&plum=peach",
        b"prune=plum",
        b"",
    ];
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for (i, body) in bodies.iter().enumerate() {
        let request = Request::with_uri(if i == 4 { b"GET" } else { b"POST" }, b"/garden")
            .with_headers(&headers)
            .with_request_body(body);
        let mut tx = rules.transaction(request);
        assert_eq!(tx.process_request_headers()?, Outcome::Continue);
        assert_eq!(tx.process_request_body()?, Outcome::Continue);
        writeln!(out, "transaction={i} stages=continue")?;
        for key in ["trace", "names", "copy", "1"] {
            writeln!(
                out,
                "{key}={}",
                tx.tx_get(key)?
                    .map(String::from_utf8_lossy)
                    .unwrap_or_else(|| "<absent>".into())
            )?;
        }
        for m in tx.messages() {
            writeln!(
                out,
                "message={}|{}|{}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            )?;
        }
    }
    Ok(out)
}
