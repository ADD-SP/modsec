//! Shared offline public-API observation routine; no private engine state is read.
use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage};
use std::fmt::Write;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Deliveries(Arc<Mutex<Vec<RuleMessage>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push(event.message.clone());
    }
}

fn row(output: &mut String, channel: &str, message: &RuleMessage) {
    writeln!(
        output,
        "{channel}|{}|{}|{}",
        message.rule_id,
        message.message.as_deref().unwrap_or_default(),
        message.logdata.as_deref().unwrap_or_default()
    )
    .unwrap();
}

/// Observe ordered public message channels and the host TX view separately.
pub fn observe(
    source: &str,
    observer: bool,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let sink = Deliveries::default();
    let rules = Engine.load(source)?;
    let rules = if observer {
        rules.with_phase_observer(sink.clone())
    } else {
        rules
    };
    let mut output = String::new();
    let mut host = String::new();
    for uri in [
        "/garden?bloom=Orchid&gate=open",
        "/garden?bloom=Orchid&gate=closed",
        "/garden?bloom=orchid&gate=open",
        "/garden?bloom=Orchid&bloom=orchid&gate=open",
        "/garden?bloom=Fern&gate=open",
        "/garden?gate=open",
        "/garden?bloom=ORCHID&gate=open",
        "/garden?bloom=Orchid&gate=open",
    ] {
        writeln!(output, "transaction|{uri}")?;
        let mut tx = rules.transaction(Request::with_uri(b"Prune", uri.as_bytes()));
        for outcome in [
            tx.process_request_headers()?,
            tx.process_request_body()?,
            tx.process_response_headers()?,
            tx.process_response_body()?,
            tx.process_logging()?,
        ] {
            assert_eq!(outcome, Outcome::Continue);
        }
        for message in sink.0.lock().unwrap().drain(..) {
            row(&mut output, "delivery", &message);
        }
        // Native returns 1 for each successful phase and false for intervention.
        writeln!(output, "phases|1|1|1|1|1|0")?;
        for message in tx.retained_messages() {
            row(&mut output, "retained", message);
        }
        for key in [
            "n", "path", "child", "1", "method", "m0", "d0", "m1", "d1", "m2", "d2",
        ] {
            writeln!(
                host,
                "tx|{uri}|{key}|{}",
                String::from_utf8_lossy(tx.tx_get(key)?.unwrap_or_default())
            )?;
        }
    }
    Ok((output, host))
}
