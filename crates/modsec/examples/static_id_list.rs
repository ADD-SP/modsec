//! Offline public-API replay of the checked-in synthetic garden fixtures.
use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request};
#[derive(Debug)]
struct Host;
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        println!(
            "delivery={}:{}",
            e.rule_id,
            e.message.message.as_deref().unwrap_or_default()
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "control",
            include_str!("../../../verification/static-id-list/control.conf"),
        ),
        (
            "single",
            include_str!("../../../verification/static-id-list/single.conf"),
        ),
        (
            "list",
            include_str!("../../../verification/static-id-list/list.conf"),
        ),
        (
            "separate",
            include_str!("../../../verification/static-id-list/separate.conf"),
        ),
        (
            "range",
            include_str!("../../../verification/static-id-list/range.conf"),
        ),
        (
            "mixed",
            include_str!("../../../verification/static-id-list/mixed.conf"),
        ),
        (
            "boundary",
            include_str!("../../../verification/static-id-list/boundary.conf"),
        ),
        (
            "repeated",
            include_str!("../../../verification/static-id-list/repeated.conf"),
        ),
        (
            "minimal",
            include_str!("../../../verification/static-id-list/minimal.conf"),
        ),
        (
            "invalid",
            include_str!("../../../verification/static-id-list/invalid.conf"),
        ),
    ];
    for (name, source) in cases {
        println!("case={name}");
        let rules = match Engine.load(source) {
            Ok(rules) => rules.with_phase_observer(Host),
            Err(error) => {
                println!("load=rejected\n{error}");
                continue;
            }
        };
        println!("load=accepted");
        for method in ["GET", "POST", "GET"] {
            println!("method={method}");
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
            println!(
                "continue={}",
                u8::from(tx.process_request_headers()? == Outcome::Continue)
            );
            for message in tx.messages() {
                println!(
                    "retained={}:{}",
                    message.rule_id,
                    message.message.as_deref().unwrap_or_default()
                );
            }
        }
    }
    Ok(())
}
