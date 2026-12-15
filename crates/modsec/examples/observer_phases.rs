use modsec::{Engine, Observer, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
struct Events(Arc<Mutex<Vec<PhaseEvent>>>);

impl Observer for Events {
    fn on_phase(&self, event: PhaseEvent) {
        self.0.lock().expect("event list lock").push(event);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Synthetic fruit labels are inert values; no destinations are contacted.
    let labels = ["apple", "pear"];
    let events = Events(Arc::new(Mutex::new(Vec::new())));
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess Off\n")?
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET").with_response_body(labels[0].as_bytes()));
    tx.process_request_headers()?;
    tx.process_request_body()?;
    tx.process_response_headers()?;
    tx.process_response_body()?;
    tx.process_logging()?;
    for event in events.0.lock().expect("event list lock").iter() {
        println!(
            "phase {} {:?} {:?}",
            event.phase, event.boundary, event.result
        );
    }
    Ok(())
}
