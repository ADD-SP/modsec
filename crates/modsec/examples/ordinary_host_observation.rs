//! Observe independent host-warning and retained-message channels through public APIs.
use modsec::{Engine, LogDeliveryObservation, Observer, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

type Association = (u64, u8, u64, usize);

#[derive(Debug, Default, Clone)]
struct Host(Arc<Mutex<Vec<Association>>>);

impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}

    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        // Copy only owned association data; callback references never escape.
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.occurrence,
        ));
        println!(
            "callback id={} phase={} occurrence={} msg={:?}",
            event.rule_id, event.phase, event.occurrence, event.message.message
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string("verification/ordinary-host-observation/fruit.conf")?;
    let host = Host::default();
    let rules = Engine.load(&source)?.with_phase_observer(host.clone());
    for method in ["GET", "POST", "GET"] {
        host.0.lock().unwrap().clear();
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/apple"));
        println!("transaction method={method} uri=/apple");
        println!("phase=1 result={:?}", tx.process_request_headers()?);
        println!("phase=2 result={:?}", tx.process_request_body()?);
        println!("phase=5 result={:?}", tx.process_logging()?);
        for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
            println!(
                "message id={} phase={} msg={:?}",
                message.rule_id, context.phase, message.message
            );
        }
        for message in tx.retained_messages() {
            println!("retained id={} msg={:?}", message.rule_id, message.message);
        }
        println!(
            "counts callback={} messages={} retained={}",
            host.0.lock().unwrap().len(),
            tx.messages().len(),
            tx.retained_messages().len()
        );
    }
    Ok(())
}
