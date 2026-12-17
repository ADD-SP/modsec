//! Replay ordinary local TX pattern exclusion fixtures through the public API.
use modsec::{Engine, LogDeliveryObservation, Observer, PhaseEvent, Request};

#[derive(Debug)]
struct Host;
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        println!(
            "callback id={} message={:?} data={:?}",
            event.rule_id, event.message.message, event.message.logdata
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        println!("file={path}");
        let source = std::fs::read_to_string(&path)?;
        let rules = match Engine.load(&source) {
            Ok(rules) => rules.with_phase_observer(Host),
            Err(error) => {
                println!("load=rejected error={error}");
                continue;
            }
        };
        println!("load=accepted");
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx =
                rules.transaction(Request::with_uri(method, b"/fruit?pear=peach&pear=plum"));
            println!(
                "method={} headers={:?}",
                String::from_utf8_lossy(method),
                tx.process_request_headers()?
            );
            for message in tx.retained_messages() {
                println!(
                    "id={} message={:?} data={:?}",
                    message.rule_id, message.message, message.logdata
                );
                for tag in &message.tags {
                    println!("tag={tag:?}");
                }
            }
            println!(
                "echo={:?} trail={:?} retained={}",
                tx.tx_get("echo")?,
                tx.tx_get("trail")?,
                tx.retained_messages().len()
            );
        }
    }
    Ok(())
}
