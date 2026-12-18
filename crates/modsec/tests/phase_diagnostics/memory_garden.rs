use modsec::{DebugObservation, DebugObservationLevel, Engine, Observer, Outcome, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Trace(Arc<Mutex<Vec<(u64, u8, String)>>>);
impl Observer for Trace {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_log_delivery(&self, event: modsec::LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            0,
            format!("server:{}:{}", event.phase, event.rule_id),
        ));
    }
    fn on_debug(&self, event: DebugObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.level, event.event.into()));
    }
}
const SOURCE: &str = include_str!("../../../../verification/memory-garden-debug/garden.conf");

#[test]
fn memory_garden_setvar_and_readback_keep_rule_results_in_transaction_order() {
    for native_level in [None, Some(0), Some(4), Some(9)] {
        let source = native_level.map_or_else(
            || SOURCE.to_owned(),
            |n| format!("SecDebugLogLevel {n}\n{SOURCE}"),
        );
        let trace = Trace::default();
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(match native_level {
                Some(4) => DebugObservationLevel::Execution,
                Some(9) => DebugObservationLevel::RuleProcessing,
                _ => DebugObservationLevel::Off,
            });
        assert!(rules.debug_log_path().is_none());
        let mut previous = None;
        for method in ["GET", "POST", "GET"] {
            trace.0.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden/pear"));
            let id = tx.observer_transaction_id();
            assert_ne!(previous, Some(id));
            previous = Some(id);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("garden").unwrap(),
                if method == "GET" {
                    Some(b"pear".as_slice())
                } else {
                    None
                }
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                if method == "GET" {
                    vec![262201, 262202]
                } else {
                    vec![]
                }
            );
            let events = trace.0.lock().unwrap();
            assert!(events.iter().all(|e| e.0 == id));
            let results = events
                .iter()
                .filter(|e| e.2.starts_with("rule_evaluated:"))
                .map(|e| (e.1, e.2.clone()))
                .collect::<Vec<_>>();
            let matched = method == "GET";
            let expected = if native_level.is_some_and(|n| n >= 4) {
                vec![
                    (
                        4,
                        format!("rule_evaluated:phase:1:rule:262201:matched:{matched}"),
                    ),
                    (
                        4,
                        format!("rule_evaluated:phase:2:rule:262202:matched:{matched}"),
                    ),
                ]
            } else {
                vec![]
            };
            println!("level={native_level:?} method={method} results={results:?}");
            assert_eq!(results, expected);
            if native_level.is_none() || native_level == Some(0) {
                assert!(events.iter().all(|e| e.1 == 0));
            } else {
                let phase2 = events
                    .iter()
                    .position(|e| e.2 == "phase_started:2")
                    .unwrap();
                let first = events
                    .iter()
                    .position(|e| e.2.starts_with("rule_evaluated:phase:1:"))
                    .unwrap();
                let second = events
                    .iter()
                    .position(|e| e.2.starts_with("rule_evaluated:phase:2:"))
                    .unwrap();
                assert!(first < phase2 && phase2 < second);
                if matched {
                    let log1 = events
                        .iter()
                        .position(|e| e.2 == "server:1:262201")
                        .unwrap();
                    let log2 = events
                        .iter()
                        .position(|e| e.2 == "server:2:262202")
                        .unwrap();
                    assert!(first < log1 && log1 < phase2 && second < log2);
                }
            }
        }
    }
}

#[test]
fn memory_garden_nolog_mutations_and_invalid_order_do_not_fabricate_results() {
    let trace = Trace::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:262203,phase:1,pass,nolog,setvar:tx.flower=iris,setvar:tx.fruit=plum\"\n").unwrap()
        .with_phase_observer(trace.clone()).with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("flower").unwrap(), Some(b"iris".as_slice()));
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
    assert!(tx.messages().is_empty());
    assert_eq!(
        trace
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.2 == "rule_evaluated:phase:1:rule:262203:matched:true")
            .count(),
        1
    );
    trace.0.lock().unwrap().clear();
    assert!(tx.process_connection().is_err());
    assert!(trace.0.lock().unwrap().is_empty());
    assert!(Engine.load("SecDebugLogLevel iris").is_err());
}
