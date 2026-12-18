//! Public ordinary callback and message-view comparison; no audit API use.
use modsec::{Engine, Header, LogDeliveryObservation, Observer, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Host(Arc<Mutex<usize>>);
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        *self.0.lock().unwrap() += 1;
        println!(
            "CALLBACK {} {} {:?} {:?}",
            event.rule_id, event.phase, event.message.message, event.message.logdata
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("input path required")?;
    let host = Host::default();
    let rules = Engine
        .load(&std::fs::read_to_string(path)?)?
        .with_phase_observer(host.clone());
    println!("LOAD 1");
    for (index, method) in ["GET", "OPTIONS", "OPTIONS", "GET"].into_iter().enumerate() {
        *host.0.lock().unwrap() = 0;
        let mut tx = rules.transaction(
            Request::with_uri(method.as_bytes(), b"/fruit")
                .with_protocol(b"1.1")
                .with_headers(&[
                    Header {
                        name: b"X-Fruit",
                        value: b" APPLE ",
                    },
                    Header {
                        name: b"X-Fruit",
                        value: b" PEAR ",
                    },
                ]),
        );
        println!("TX {index} {method}");
        for phase in [1, 2] {
            let result = if phase == 1 {
                tx.process_request_headers()?
            } else {
                tx.process_request_body()?
            };
            println!(
                "PHASE {phase} RESULT {result:?} CALLBACKS {} MESSAGES {} RETAINED {}",
                *host.0.lock().unwrap(),
                tx.messages().len(),
                tx.retained_messages().len()
            );
            for m in tx.messages() {
                println!("LEGACY {} {:?} {:?}", m.rule_id, m.message, m.logdata);
            }
            for m in tx.retained_messages() {
                println!("RETAIN {} {:?} {:?}", m.rule_id, m.message, m.logdata);
            }
        }
    }
    Ok(())
}
