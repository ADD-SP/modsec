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
            "minimal",
            include_str!("../../../verification/static-id-tabs/minimal.conf"),
        ),
        (
            "single",
            include_str!("../../../verification/static-id-tabs/single.conf"),
        ),
        (
            "tabs",
            include_str!("../../../verification/static-id-tabs/tabs.conf"),
        ),
        (
            "spaces",
            include_str!("../../../verification/static-id-tabs/spaces.conf"),
        ),
        (
            "tab-space",
            include_str!("../../../verification/static-id-tabs/tab-space.conf"),
        ),
        (
            "space-tab",
            include_str!("../../../verification/static-id-tabs/space-tab.conf"),
        ),
        (
            "range",
            include_str!("../../../verification/static-id-tabs/range.conf"),
        ),
        (
            "range-tab",
            include_str!("../../../verification/static-id-tabs/range-tab.conf"),
        ),
        (
            "repeated",
            include_str!("../../../verification/static-id-tabs/repeated.conf"),
        ),
        (
            "invalid",
            include_str!("../../../verification/static-id-tabs/invalid.conf"),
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
        for method in ["HEAD", "PUT", "HEAD"] {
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
