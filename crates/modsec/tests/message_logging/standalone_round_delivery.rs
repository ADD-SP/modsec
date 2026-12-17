//! Fresh public-API garden client, also the permanent regression.
use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Sink(Arc<Mutex<Vec<(u64, usize, RuleMessage)>>>);
impl Observer for Sink {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        assert_eq!(event.phase, 1);
        assert_eq!(event.rule_id, event.message.rule_id);
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.clone(),
        ));
    }
}

fn row(channel: &str, message: &RuleMessage) -> String {
    format!(
        "{channel}|{}|{}|{}\n",
        message.rule_id,
        message.message.as_deref().unwrap_or_default(),
        message.logdata.as_deref().unwrap_or_default(),
    )
}

#[test]
fn standalone_round_delivery_matches_native_with_and_without_observer() {
    let directory = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/STANDALONE-MULTIMATCH-DELIVERY-001/"
    );
    let mut differences = Vec::new();
    for name in [
        "public",
        "control",
        "positive",
        "rounds",
        "uri",
        "uri-control",
    ] {
        let source = std::fs::read_to_string(format!("{directory}{name}.conf")).unwrap();
        for mode in ["observer", "none"] {
            let sink = Sink::default();
            let rules = Engine.load(&source).unwrap();
            let rules = if mode == "observer" {
                rules.with_phase_observer(sink.clone())
            } else {
                rules
            };
            let mut actual = String::new();
            for uri in [
                "/garden?bloom=Azalea",
                "/garden?bloom=azalea",
                "/garden?bed=Moss",
                "/garden?bloom=Azalea",
            ] {
                actual.push_str(&format!("input|{uri}\n"));
                let mut tx = rules.transaction(Request::with_uri(b"Prune", uri.as_bytes()));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let deliveries = sink.0.lock().unwrap().drain(..).collect::<Vec<_>>();
                let mut identity = None;
                for (transaction_id, occurrence, message) in deliveries {
                    let associated = if name == "positive" || message.rule_id == 256021 {
                        assert_eq!(
                            tx.message_contexts()[occurrence].transaction_id,
                            transaction_id
                        );
                        &tx.messages()[occurrence]
                    } else {
                        &tx.retained_messages()[occurrence]
                    };
                    assert_eq!(&message, associated);
                    assert_eq!(*identity.get_or_insert(transaction_id), transaction_id);
                    actual.push_str(&row("delivery", &message));
                }
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
                assert!(sink.0.lock().unwrap().is_empty());
                actual.push_str("phases|1|1|1|1|1|intervention|0\n");
                for message in tx.retained_messages() {
                    actual.push_str(&row("retained", message));
                }
                if ["public", "control", "uri", "uri-control"].contains(&name) {
                    // The existing legacy view still reflects the final log action;
                    // native-compatible retention and delivery are separate channels.
                    assert!(tx.messages().is_empty());
                }
                assert_eq!(
                    tx.message_visibility().count(),
                    tx.retained_messages().len()
                );
            }
            println!("fixture|{name}|{mode}\n{actual}");
            let reference =
                std::fs::read_to_string(format!("{directory}{name}.native-{mode}.out")).unwrap();
            let (_, expected) = reference.split_once('\n').unwrap();
            if actual != expected {
                differences.push(format!("{name}/{mode}"));
            }
        }
    }
    assert!(
        differences.is_empty(),
        "native differences: {differences:?}"
    );
}

#[test]
fn standalone_round_delivery_preserves_load_errors() {
    for action in ["log:garden", "nolog:garden", "multiMatch:garden"] {
        let source = format!(
            "SecRuleEngine On\nSecRule ARGS_GET:bloom \"@streq Azalea\" \
             \"id:256040,phase:1,pass,{action},msg:garden\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{action}");
    }
}
