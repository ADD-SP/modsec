use modsec::{Engine, Header, Outcome, Request};
fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
#[derive(Debug)]
struct Logs;
impl modsec::Observer for Logs {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_log_delivery(&self, e: modsec::LogDeliveryObservation<'_>) {
        println!(
            "CALL\t{}\t{}\t{}",
            e.message.rule_id,
            hex(e.message.message.as_deref().unwrap_or_default()),
            hex(e.message.logdata.as_deref().unwrap_or_default())
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&a[1])?;
    let rules = match Engine.load(&source) {
        Ok(r) => r.with_phase_observer(Logs),
        Err(e) => {
            println!("LOAD\tERR");
            eprintln!("{e}");
            return Ok(());
        }
    };
    println!("LOAD\tOK");
    for i in 0..2 {
        let uri = if i == 0 { a[2].as_str() } else { "/grove" };
        let body = if i == 0 { a[3].as_str() } else { "" };
        let length = body.len().to_string();
        let headers = [
            Header {
                name: b"Host",
                value: b"orchard.local",
            },
            Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            },
            Header {
                name: b"Content-Length",
                value: length.as_bytes(),
            },
        ];
        let method = if a[3].is_empty() {
            b"GET".as_slice()
        } else {
            b"POST"
        };
        let mut tx = rules.transaction(
            Request::with_uri(method, uri.as_bytes())
                .with_headers(&headers)
                .with_request_body(body.as_bytes())
                .with_response_status(200),
        );
        for p in 1..=5 {
            let result = match p {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                4 => tx.process_response_body(),
                _ => tx.process_logging(),
            };
            match result {
                Ok(Outcome::Continue) => println!("STAGE\t{i}\t{p}\t1\t0\t0\t200"),
                other => {
                    println!("OUTCOME\t{i}\t{p}\t{other:?}");
                }
            }
            for m in tx.retained_messages() {
                println!(
                    "MSG\t{i}\t{p}\t{}\t{}\t{}",
                    m.rule_id,
                    hex(m.message.as_deref().unwrap_or_default()),
                    hex(m.logdata.as_deref().unwrap_or_default())
                );
            }
            for key in [
                "hits", "saved", "trace", "n", "path", "child", "1", "method", "m0", "d0", "m1",
                "d1", "m2", "d2", "names", "name",
            ] {
                eprintln!(
                    "HOST\t{i}\t{p}\t{key}\t{}",
                    hex(&String::from_utf8_lossy(
                        tx.tx_get(key)?.unwrap_or_default()
                    ))
                );
            }
        }
    }
    Ok(())
}
