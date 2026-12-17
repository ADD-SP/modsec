//! Offline synthetic request metadata client; pass an accompanying rule file.
use modsec::{Engine, Header, Request};
fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let s = std::fs::read_to_string(std::env::args().nth(1).ok_or("expected a rule-file path")?)?;
    let rules = Engine.load(&s)?;
    println!("load ok");
    for (n, method) in [b"GET".as_slice(), b"POST", b"GET"].into_iter().enumerate() {
        let (uri, version) = if n == 1 {
            (
                b"/garden?flower=rose&color=red".as_slice(),
                b"1.0".as_slice(),
            )
        } else {
            (
                b"/garden?flower=iris&color=blue".as_slice(),
                b"1.1".as_slice(),
            )
        };
        let headers = [
            Header {
                name: b"Content-Type",
                value: b"text/plain",
            },
            Header {
                name: b"Content-Length",
                value: if n == 1 { b"4" } else { b"0" },
            },
            Header {
                name: b"X-Garden",
                value: b"rose",
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(method, uri)
                .with_protocol(version)
                .with_headers(&headers)
                .with_request_body(if n == 1 { b"rose" } else { b"" }),
        );
        println!("case {n}");
        for phase in [1, 2, 5] {
            let result = match phase {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                _ => tx.process_logging(),
            };
            println!("phase {phase} result {result:?}");
            for msg in tx.messages() {
                println!(
                    "{} {} {}",
                    msg.rule_id,
                    hex(msg.message.as_deref().unwrap_or("").as_bytes()),
                    hex(msg.logdata.as_deref().unwrap_or("").as_bytes())
                );
            }
        }
    }
    Ok(())
}
