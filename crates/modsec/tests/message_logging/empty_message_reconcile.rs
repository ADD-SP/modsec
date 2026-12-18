//! Paired ordinary message admission and delivery, including literal-empty rejection.
use modsec::{
    Engine, LoadErrorKind, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request,
    RuleMessage,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Sink(Arc<Mutex<Vec<RuleMessage>>>);
impl Observer for Sink {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        assert_eq!(event.phase, 1);
        assert_eq!(event.rule_id, event.message.rule_id);
        self.0.lock().unwrap().push(event.message.clone());
    }
}
fn row(channel: &str, message: &RuleMessage) -> String {
    let mut out = format!(
        "{channel}|{}|{}|{}",
        message.rule_id,
        message.message.as_deref().unwrap_or_default(),
        message.logdata.as_deref().unwrap_or_default()
    );
    for tag in &message.tags {
        out.push('|');
        out.push_str(tag);
    }
    out.push('\n');
    out
}

#[test]
fn explicit_empty_admission_and_neighbor_delivery_match_native() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/ACT-MESSAGE-VISIBILITY-001/reconcile"
    );
    let cases = include_str!(
        "../../../../verification/gaps/ACT-MESSAGE-VISIBILITY-001/reconcile/cases.txt"
    );
    let mut actual = String::new();
    for mode in ["memory", "file"] {
        for name in cases.lines() {
            let path = format!("{root}/fixtures/{name}.conf");
            let source = std::fs::read_to_string(&path).unwrap();
            let rejected = name.contains("empty-") || name.ends_with("bare-empty");
            // Preserve structured error assertions as well as parity with native admission.
            if rejected {
                assert_eq!(
                    Engine.load(&source).unwrap_err().kind(),
                    LoadErrorKind::Syntax,
                    "{name}"
                );
            }
            let rules = if mode == "file" {
                Engine.load_file(&path).map_err(|error| error.to_string())
            } else {
                Engine.load(&source).map_err(|error| error.to_string())
            };
            actual.push_str(&format!(
                "case|{mode}|{name}|{}\n",
                if rules.is_ok() { "accept" } else { "reject" }
            ));
            if rejected {
                assert!(rules.is_err(), "{name}");
                continue;
            }
            let sink = Sink::default();
            let rules = rules.unwrap().with_phase_observer(sink.clone());
            for method in ["GET", "HEAD", "GET"] {
                actual.push_str(&format!("request|{method}\n"));
                let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/orchard"));
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    Outcome::Continue,
                    "{name}"
                );
                actual.push_str("outcome|continue\n");
                for message in sink.0.lock().unwrap().drain(..) {
                    actual.push_str(&row("delivery", &message));
                }
                for message in tx.retained_messages() {
                    actual.push_str(&row("retained", message));
                }
            }
        }
    }
    // Native null metadata and Rust None both represent the absent field here;
    // a declared runtime-empty message is separately selected by its fixture.
    println!("{actual}");
    assert_eq!(
        actual,
        include_str!(
            "../../../../verification/gaps/ACT-MESSAGE-VISIBILITY-001/reconcile/native.out"
        )
    );
}
