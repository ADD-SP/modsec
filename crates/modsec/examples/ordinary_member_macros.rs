//! Offline ordinary RULE metadata observations; no external requests.
use modsec::{Engine, Header, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("expected synthetic config path")?;
    let source = std::fs::read_to_string(path)?;
    let rules = Engine.load(&source)?;
    println!("load=1");
    for cookie in [
        "orchard=peach; orchard=plum",
        "orchard=plum; ORCHARD=peach",
        "orchard=peach; orchard=",
        "orchard=",
        "other=plum",
        "",
    ] {
        for uri in [
            "/garden?resource=peach",
            "/garden?resource=peach&resource=plum",
            "/garden?RESOURCE=plum&resource=peach",
            "/garden?resource=",
            "/garden",
            "/garden?resource=peach",
        ] {
            let method = "GET";
            let headers = [Header {
                name: b"Cookie",
                value: cookie.as_bytes(),
            }];
            let mut tx = rules.transaction(
                Request::with_uri(method.as_bytes(), uri.as_bytes()).with_headers(&headers),
            );
            println!("cookie={cookie}");
            println!("uri={uri}");
            tx.process_request_headers()?;
            println!("method={method} headers=1");
            println!(
                "copy={}",
                tx.tx_get("copy")?
                    .map(String::from_utf8_lossy)
                    .unwrap_or_else(|| "<absent>".into())
            );
            for record in tx.messages() {
                println!(
                    "record={} msg={} data={} severity={}",
                    record.rule_id,
                    record.message.as_deref().unwrap_or(""),
                    record.logdata.as_deref().unwrap_or(""),
                    record.severity.as_ref().map_or(0, |s| match s {
                        modsec::Severity::Emergency => 0,
                        modsec::Severity::Alert => 1,
                        modsec::Severity::Critical => 2,
                        modsec::Severity::Error => 3,
                        modsec::Severity::Warning => 4,
                        modsec::Severity::Notice => 5,
                        modsec::Severity::Info => 6,
                        modsec::Severity::Debug => 7,
                        modsec::Severity::Numeric(v) => *v,
                    })
                );
            }
        }
    }
    Ok(())
}
