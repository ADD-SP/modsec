//! Benign local public-API skipAfter diagnostic reproducer.
use modsec::{DebugObservation, DebugObservationLevel, Engine, Observer, PhaseEvent, Request};
#[derive(Debug)]
struct Host;
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, event: DebugObservation<'_>) {
        println!(
            "debug tx={} level={} {}",
            event.transaction_id, event.level, event.event
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules = Engine
        .load(include_str!(
            "../../../verification/skip-after-debug/garden.conf"
        ))?
        .with_phase_observer(Host)
        .with_debug_observation_level(DebugObservationLevel::Execution);
    for method in ["GET", "POST", "HEAD", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
        println!(
            "transaction={} method={method}",
            tx.observer_transaction_id()
        );
        println!("result={:?}", tx.process_request_headers()?);
        for message in tx.messages() {
            println!(
                "retained rule={} msg={:?}",
                message.rule_id, message.message
            );
        }
        for key in ["fern", "lily", "middle", "near"] {
            println!("tx:{key}={:?}", tx.tx_get(key)?);
        }
    }
    Ok(())
}
