use modsec::{
    DebugObservation, DebugObservationLevel, Engine, Observer, Outcome, PhaseEvent, Request,
    RuleSet,
};
use std::sync::{Arc, Mutex};

type Record = (u64, u8, String);
#[derive(Debug, Clone, Default)]
struct Trace(Arc<Mutex<Vec<Record>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, event: DebugObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.level, event.event.to_owned()));
    }
}
const SOURCE: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:732001,phase:1,pass,log,msg:'apple'\"\n";

#[test]
fn host_debug_is_post_load_opt_in_and_preserves_clone_and_borrowed_processing() {
    fn shareable<T: Send + Sync>() {}
    shareable::<RuleSet>();
    let trace = Trace::default();
    let original = Engine
        .load(SOURCE)
        .unwrap()
        .with_phase_observer(trace.clone());
    original
        .transaction(Request::new("POST"))
        .process_request_headers()
        .unwrap();
    assert!(trace.0.lock().unwrap().is_empty());
    let rules = original
        .clone()
        .with_debug_observation_level(DebugObservationLevel::Execution);
    assert_eq!(
        rules.debug_observation_level(),
        DebugObservationLevel::Execution
    );
    assert_eq!(
        original.debug_observation_level(),
        DebugObservationLevel::Off
    );
    assert_eq!(rules.debug_log_level(), 0);
    assert!(rules.debug_log_path().is_none());
    let method = String::from("POST");
    let mut tx = rules.transaction(Request::new(&method));
    let id = tx.observer_transaction_id();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    let events = trace.0.lock().unwrap().clone();
    assert_eq!(
        events.iter().map(|e| e.2.as_str()).collect::<Vec<_>>(),
        [
            "phase_started:1",
            "rule_evaluated:phase:1:rule:732001:matched:true",
            "message_retained:phase:1:rule:732001:occurrence:0",
            "phase_finished:1",
        ]
    );
    assert!(events.iter().all(|e| e.0 == id && e.1 == 4));
    trace.0.lock().unwrap().clear();
    original
        .transaction(Request::new("POST"))
        .process_request_headers()
        .unwrap();
    assert!(trace.0.lock().unwrap().is_empty());
    rules
        .transaction(Request::new("GET"))
        .process_request_headers()
        .unwrap();
    assert!(
        trace
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|e| e.2.ends_with("matched:false"))
    );
}

#[test]
fn host_debug_threshold_and_repeated_logging() {
    for (level, notices) in [
        (DebugObservationLevel::Off, 0),
        (DebugObservationLevel::Execution, 0),
        (DebugObservationLevel::Audit, 1),
    ] {
        let trace = Trace::default();
        let rules = Engine
            .load(SOURCE)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(level);
        let mut tx = rules.transaction(Request::new("POST"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            trace
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| e.1 == 5 && e.2 == "Audit log engine was not set.")
                .count(),
            notices
        );
        assert_eq!(tx.messages().len(), 1);
    }
}

#[derive(Debug)]
struct PanicTrace;
impl Observer for PanicTrace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, _: DebugObservation<'_>) {
        panic!("ordinary callback unwind");
    }
}
#[test]
fn debug_callback_unwind_is_contained_and_missing_recipient_is_valid() {
    let rules = Engine
        .load(SOURCE)
        .unwrap()
        .with_phase_observer(PanicTrace)
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    let rules = Engine
        .load(SOURCE)
        .unwrap()
        .with_debug_observation_level(DebugObservationLevel::Audit);
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
    assert!(Engine.load("SecDebugLogLevel 9").is_err()); // existing unsupported configuration remains an error
}

#[test]
fn request_body_entry_debug_precedes_rules_and_repeats_without_re_evaluation() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:250401,phase:1,pass,log,msg:'pear'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:250402,phase:2,pass,log,msg:'pear'\"\n";
    for level in [
        DebugObservationLevel::Off,
        DebugObservationLevel::Execution,
        DebugObservationLevel::Audit,
    ] {
        let trace = Trace::default();
        let rules = Engine
            .load(source)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(level);
        let mut previous_id = None;
        for _ in 0..2 {
            trace.0.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit/pear"));
            let id = tx.observer_transaction_id();
            assert_ne!(previous_id, Some(id));
            previous_id = Some(id);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            trace.0.lock().unwrap().clear();
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 2);
            let events = trace.0.lock().unwrap();
            if level == DebugObservationLevel::Off {
                assert!(events.is_empty());
            } else {
                assert_eq!(
                    events.iter().map(|e| e.2.as_str()).collect::<Vec<_>>(),
                    [
                        "phase_started:2",
                        "rule_evaluated:phase:2:rule:250402:matched:true",
                        "phase_started:2",
                    ]
                );
                assert!(events.iter().all(|e| e.0 == id && e.1 == 4));
            }
        }
    }
}

#[test]
fn empty_request_body_entry_needs_no_rules_or_recipient_and_contains_unwind() {
    let trace = Trace::default();
    let rules = Engine
        .load("SecRuleEngine On")
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        trace.0.lock().unwrap().as_slice(),
        &[(tx.observer_transaction_id(), 4, "phase_started:2".into())]
    );
    assert!(tx.messages().is_empty());
    let rules = Engine
        .load("SecRuleEngine On")
        .unwrap()
        .with_phase_observer(PanicTrace)
        .with_debug_observation_level(DebugObservationLevel::Execution);
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_body()
            .unwrap(),
        Outcome::Continue
    );
    let rules = Engine
        .load("SecRuleEngine On")
        .unwrap()
        .with_debug_observation_level(DebugObservationLevel::Execution);
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_body()
            .unwrap(),
        Outcome::Continue
    );
}
