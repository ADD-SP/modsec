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
    let source = if std::env::args().any(|arg| arg == "--reduced") {
        include_str!("../../../verification/diagnostic-chronology/reduced.conf")
    } else {
        include_str!("../../../verification/diagnostic-chronology/garden.conf")
    };
    let rules = Engine
        .load(source)?
        .with_phase_observer(Host)
        .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
        println!(
            "transaction tx={} method={method}",
            tx.observer_transaction_id()
        );
        println!("result={:?}", tx.process_request_headers()?);
        println!(
            "later_results={:?},{:?},{:?},{:?}",
            tx.process_request_body()?,
            tx.process_response_headers()?,
            tx.process_response_body()?,
            tx.process_logging()?
        );
        for message in tx.messages() {
            println!(
                "retained rule={} msg={:?}",
                message.rule_id, message.message
            );
        }
    }
    Ok(())
}
