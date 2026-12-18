//! Offline public-API client for ordinary chain member message and TX observations.
use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Deliveries(Arc<Mutex<Vec<RuleMessage>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push(event.message.clone());
    }
}

fn row(channel: &str, message: &RuleMessage) {
    println!("{channel}|{}|{}|{}", message.rule_id,
        message.message.as_deref().unwrap_or_default(),
        message.logdata.as_deref().unwrap_or_default());
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1])?;
    let sink = Deliveries::default();
    let rules = Engine.load(&source)?;
    let rules = if args[2] == "observer" {
        rules.with_phase_observer(sink.clone())
    } else { rules };
    for uri in ["/garden?bloom=Orchid&gate=open", "/garden?bloom=Orchid&gate=closed",
        "/garden?bloom=orchid&gate=open", "/garden?bloom=Orchid&bloom=orchid&gate=open",
        "/garden?bloom=Fern&gate=open", "/garden?gate=open", "/garden?bloom=ORCHID&gate=open",
        "/garden?bloom=Orchid&gate=open"] {
        println!("transaction|{uri}");
        let mut tx = rules.transaction(Request::with_uri(b"Prune", uri.as_bytes()));
        for outcome in [tx.process_request_headers()?, tx.process_request_body()?,
            tx.process_response_headers()?, tx.process_response_body()?, tx.process_logging()?] {
            assert_eq!(outcome, Outcome::Continue);
        }
        for message in sink.0.lock().unwrap().drain(..) { row("delivery", &message); }
        println!("phases|1|1|1|1|1|0");
        for message in tx.retained_messages() { row("retained", message); }
        for key in ["n", "path", "child", "1", "method"] {
            eprintln!("tx|{uri}|{key}|{}", String::from_utf8_lossy(tx.tx_get(key)?.unwrap_or_default()));
        }
    }
    Ok(())
}
