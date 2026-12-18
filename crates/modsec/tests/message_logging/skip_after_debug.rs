use modsec::{
    DebugObservation, DebugObservationLevel, Engine, EngineConfig, Observer, Operator,
    OperatorError, Outcome, PhaseEvent, Request, TransactionError,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Debug, Clone, Default)]
struct Trace(Arc<Mutex<Vec<(u64, u8, String)>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        if e.event.starts_with("operator_execution_started:")
            || e.event.starts_with("rule_evaluated:")
        {
            self.0
                .lock()
                .unwrap()
                .push((e.transaction_id, e.level, e.event.into()));
        }
    }
}
fn source() -> String {
    include_str!("../../../../verification/skip-after-debug/garden.conf")
        .replace("SecDebugLog skip.debug\n", "")
}
fn expected(tx: u64, phase: u8, results: &[(u64, bool)]) -> Vec<(u64, u8, String)> {
    results.iter().flat_map(|(id, matched)| {
        let (target, selection, len) = if *id == 267907 { ("TX", "literal", 4) }
            else { ("REQUEST_METHOD", "scalar", if matches!(id, 267903 | 267904 | 267906) { 4 } else { 3 }) };
        [
            (tx, 4, format!("operator_execution_started:phase:{phase}:rule:{id}:operator:string:Streq:target:{target}:selection:{selection}:operand:literal:configured_bytes:{len}:negated:false")),
            (tx, 4, format!("rule_evaluated:phase:{phase}:rule:{id}:matched:{matched}")),
        ]
    }).collect()
}
#[test]
fn reached_missed_and_skipped_rules_preserve_exact_order_state_and_transaction_isolation() {
    for level in [DebugObservationLevel::Off, DebugObservationLevel::Execution] {
        let trace = Trace::default();
        let rules = Engine
            .load(&source())
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(level);
        let mut previous = None;
        for method in [b"GET".as_slice(), b"POST", b"HEAD", b"GET"] {
            trace.0.lock().unwrap().clear();
            let borrowed = method.to_vec();
            let mut tx = rules.transaction(Request::with_uri(&borrowed, b"/garden"));
            let id = tx.observer_transaction_id();
            assert_ne!(previous, Some(id));
            previous = Some(id);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let (results, messages): (Vec<_>, Vec<_>) = match method {
                b"GET" => (
                    vec![
                        (267901, true),
                        (267902, true),
                        (267905, true),
                        (267906, false),
                        (267907, false),
                    ],
                    vec![267901, 267902, 267905],
                ),
                b"POST" => (
                    vec![
                        (267901, false),
                        (267902, false),
                        (267903, true),
                        (267906, true),
                        (267907, false),
                    ],
                    vec![267903, 267906],
                ),
                _ => (
                    vec![
                        (267901, false),
                        (267902, false),
                        (267903, false),
                        (267904, true),
                        (267905, false),
                        (267906, false),
                        (267907, true),
                    ],
                    vec![267904, 267907],
                ),
            };
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                messages
            );
            for (key, present) in [
                ("fern", method == b"GET"),
                ("lily", method == b"POST"),
                ("middle", method == b"HEAD"),
                ("near", method == b"GET"),
            ] {
                assert_eq!(
                    tx.tx_get(key).unwrap(),
                    present.then_some(b"seen".as_slice())
                );
            }
            let actual = trace.0.lock().unwrap().clone();
            assert_eq!(
                actual,
                if level == DebugObservationLevel::Off {
                    vec![]
                } else {
                    expected(id, 1, &results)
                }
            );
            assert!(actual.iter().all(|(_, _, e)| !e.contains("FERN")
                && !e.contains("LILY")
                && !e.contains("seen")));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(*trace.0.lock().unwrap(), actual);
        }
    }
}
#[test]
fn missing_marker_is_accepted_and_jump_stays_within_phase() {
    for phase in 1..=5 {
        let trace = Trace::default();
        let text = format!(
            r#"SecRuleEngine On
SecResponseBodyAccess On
SecRule REQUEST_METHOD "@streq GET" "id:267902,phase:{phase},pass,nolog,skipAfter:UNSEEN"
SecRule REQUEST_METHOD "@streq GET" "id:267901,phase:{phase},pass,nolog,setvar:tx.bad=seen"
"#
        );
        let rules = Engine
            .load(&text)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(DebugObservationLevel::Execution);
        let mut tx = rules.transaction(Request::new("GET"));
        for result in [
            tx.process_request_headers(),
            tx.process_request_body(),
            tx.process_response_headers(),
            tx.process_response_body(),
            tx.process_logging(),
        ] {
            assert_eq!(result.unwrap(), Outcome::Continue);
        }
        assert_eq!(tx.tx_get("bad").unwrap(), None);
        assert_eq!(
            *trace.0.lock().unwrap(),
            expected(tx.observer_transaction_id(), phase, &[(267902, true)])
        );
    }
    assert!(
        Engine
            .load("SecRule REQUEST_METHOD \"@streq GET\" \"id:267902,phase:1,pass,skipAfter\"")
            .is_err()
    );
}
#[derive(Debug)]
struct Count(Arc<AtomicUsize>);
impl Operator for Count {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(true)
    }
}
#[derive(Debug)]
struct Fail;
impl Operator for Fail {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        Err(OperatorError("garden error".into()))
    }
}
#[test]
fn custom_operator_is_not_replayed_and_error_has_entry_without_outcome_or_actions() {
    let calls = Arc::new(AtomicUsize::new(0));
    let trace = Trace::default();
    let mut config = EngineConfig::new();
    config
        .operators_mut()
        .register("garden_count", Count(calls.clone()))
        .unwrap();
    config
        .operators_mut()
        .register("garden_fail", Fail)
        .unwrap();
    for (operator, fail) in [("garden_count", false), ("garden_fail", true)] {
        trace.0.lock().unwrap().clear();
        let text = format!(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@{operator} fern" "id:267902,phase:1,pass,nolog,skipAfter:END,setvar:tx.flower=seen"
SecRule REQUEST_METHOD "@garden_count fern" "id:267903,phase:1,pass,nolog"
SecMarker END
"#
        );
        let rules = Engine
            .load_with_config(&text, &config)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(DebugObservationLevel::Execution);
        let mut tx = rules.transaction(Request::new("GET"));
        if fail {
            assert!(matches!(
                tx.process_request_headers(),
                Err(TransactionError::Operator(_))
            ));
            assert_eq!(tx.tx_get("flower").unwrap(), None);
        } else {
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("flower").unwrap(), Some(b"seen".as_slice()));
        }
        let events = trace.0.lock().unwrap();
        assert_eq!(events.len(), if fail { 1 } else { 2 });
        assert!(events[0].2.contains("rule:267902:operator:custom:"));
    }
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}
