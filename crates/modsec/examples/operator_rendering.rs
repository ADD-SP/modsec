//! In-memory garden-only debug evidence; no diagnostic file or external input.
use modsec::{
    DebugObservation, DebugObservationLevel, Engine, LogDeliveryObservation, Observer, PhaseEvent,
    Request,
};
#[derive(Debug)]
struct Host;
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        println!(
            "debug tx={} level={} {}",
            e.transaction_id, e.level, e.event
        );
    }
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        println!(
            "log tx={} phase={} rule={} msg={:?}",
            e.transaction_id, e.phase, e.rule_id, e.message.message
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rules = Engine
        .load(include_str!(
            "../../../verification/operator-rendering/rules.conf"
        ))?
        .with_phase_observer(Host)
        .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
    for method in ["BLOOM", "DRIFT", "BLOOM"] {
        let mut tx = rules.transaction(Request::with_uri(
            method.as_bytes(),
            if method == "DRIFT" {
                b"/glade"
            } else {
                b"/meadow"
            },
        ));
        println!(
            "transaction tx={} method={method}",
            tx.observer_transaction_id()
        );
        println!("result={:?}", tx.process_request_headers()?);
        println!("body={:?}", tx.process_request_body()?);
        for message in tx.messages() {
            println!(
                "retained rule={} msg={:?}",
                message.rule_id, message.message
            );
        }
    }
    Ok(())
}
