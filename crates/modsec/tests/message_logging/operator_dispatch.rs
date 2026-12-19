use modsec::{
    DebugObservation, DebugObservationLevel, Engine, EngineConfig, LogDeliveryObservation,
    Observer, Operator, OperatorError, Outcome, PhaseEvent, Request, TransactionError,
};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Trace(Arc<Mutex<Vec<(u64, u8, String)>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        if e.event.starts_with("operator_execution_started:")
            || e.event.starts_with("rule_evaluated:")
            || e.event.contains("Target value:")
        {
            self.0
                .lock()
                .unwrap()
                .push((e.transaction_id, e.level, e.event.into()));
        }
    }
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((e.transaction_id, 0, format!("log:{}", e.rule_id)));
    }
}

#[test]
fn ordinary_method_target_values_are_rule_associated_filtered_and_ordered() {
    for (level, expected_target) in [
        (DebugObservationLevel::Off, false),
        (DebugObservationLevel::Execution, false),
        (DebugObservationLevel::RuleProcessing, true),
    ] {
        let trace = Trace::default();
        let rules = Engine
            .load(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:266530,phase:1,pass,nolog\"\nSecRule TX \"@streq POST\" \"id:266531,phase:1,pass,nolog\"\n",
            )
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(level);
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let events = trace.0.lock().unwrap();
        let targets = events
            .iter()
            .filter(|(_, _, event)| event.contains("Target value:"))
            .collect::<Vec<_>>();
        assert_eq!(targets.len(), usize::from(expected_target));
        if expected_target {
            assert_eq!(targets[0].1, 9);
            assert_eq!(
                targets[0].2,
                "rule:266530: Target value: \"POST\" (Variable: REQUEST_METHOD)"
            );
            let result = events
                .iter()
                .position(|(_, _, event)| event.starts_with("rule_evaluated:phase:1:rule:266530:"))
                .unwrap();
            let target = events
                .iter()
                .position(|(_, _, event)| event.contains("Target value:"))
                .unwrap();
            assert!(target < result);
            assert!(
                !events.iter().any(
                    |(_, _, event)| event.contains("266531") && event.contains("Target value:")
                )
            );
        }
    }
}

#[test]
fn ordinary_args_target_value_is_emitted_for_matching_and_nonmatching_candidates() {
    for level in [
        DebugObservationLevel::Off,
        DebugObservationLevel::Execution,
        DebugObservationLevel::RuleProcessing,
    ] {
        for value in [b"rose".as_slice(), b"thorn".as_slice()] {
            let trace = Trace::default();
            let rules = Engine
                .load(
                    "SecRuleEngine On\nSecRule ARGS \"@streq rose\" \"id:266533,phase:1,pass,nolog\"\n",
                )
                .unwrap()
                .with_phase_observer(trace.clone())
                .with_debug_observation_level(level);
            let mut uri = b"/garden?a=".to_vec();
            uri.extend_from_slice(value);
            let request = Request::with_uri(b"GET", &uri);
            let mut tx = rules.transaction(request);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let events = trace.0.lock().unwrap();
            let targets = events
                .iter()
                .filter(|(_, _, event)| event.contains("Target value:"))
                .collect::<Vec<_>>();
            let expected = level == DebugObservationLevel::RuleProcessing;
            assert_eq!(targets.len(), usize::from(expected), "level={level:?}");
            if expected {
                assert_eq!(targets[0].1, 9);
                let value = std::str::from_utf8(value).unwrap();
                assert_eq!(
                    targets[0].2,
                    format!("rule:266533: Target value: {value:?} (Variable: ARGS:a)")
                );
            }
        }
    }
}

#[test]
fn ordinary_method_target_value_escapes_non_utf8_bytes_without_lossy_aliasing() {
    let trace = Trace::default();
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq x\" \"id:266532,phase:1,pass,nolog\"\n")
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
    let method = [0xff, b'x'];
    let mut tx = rules.transaction(Request::with_uri(&method, b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let events = trace.0.lock().unwrap();
    let target = events
        .iter()
        .find(|(_, _, event)| event.contains("Target value:"))
        .unwrap();
    assert_eq!(
        target.2,
        r#"rule:266532: Target value: "\\xffx" (Variable: REQUEST_METHOD)"#
    );
}
const SOURCE: &str = include_str!("../../../../verification/operator-dispatch/garden.conf");
fn started(id: u64, target: &str, selection: &str, length: usize) -> String {
    format!(
        "operator_execution_started:phase:1:rule:{id}:operator:string:Streq:target:{target}:selection:{selection}:operand:literal:configured_bytes:{length}:negated:false"
    )
}

#[test]
fn public_garden_reproducer_order_levels_borrowing_effects_and_isolation() {
    for level in [
        DebugObservationLevel::Off,
        DebugObservationLevel::Execution,
        DebugObservationLevel::Audit,
        DebugObservationLevel::RuleProcessing,
    ] {
        let trace = Trace::default();
        let rules = Engine
            .load(SOURCE)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(level);
        assert!(rules.debug_log_path().is_none());
        let mut previous = None;
        for method in [b"GET".to_vec(), b"POST".to_vec(), b"GET".to_vec()] {
            trace.0.lock().unwrap().clear();
            let uri = b"/garden".to_vec();
            let mut tx = rules.transaction(Request::with_uri(&method, &uri));
            let id = tx.observer_transaction_id();
            assert_ne!(previous, Some(id));
            previous = Some(id);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("witness").unwrap(), Some(b"seen".as_slice()));
            let matched = method == b"GET";
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                if matched {
                    vec![266502, 266503, 266505]
                } else {
                    vec![266503, 266505]
                }
            );
            let events = trace.0.lock().unwrap().clone();
            let mut expected = Vec::new();
            for (rule, family, selection, len, yes) in [
                (266502, "REQUEST_METHOD", "scalar", 3, matched),
                (266503, "TX", "whole", 4, true),
                (266504, "TX", "literal", 4, false),
                (266505, "TX", "literal", 4, true),
            ] {
                if level != DebugObservationLevel::Off {
                    expected.push((id, 4, started(rule, family, selection, len)));
                    if level == DebugObservationLevel::RuleProcessing && rule == 266502 {
                        let method = if matched { "GET" } else { "POST" };
                        expected.push((
                            id,
                            9,
                            format!(
                                "rule:266502: Target value: {method:?} (Variable: REQUEST_METHOD)"
                            ),
                        ));
                    }
                    expected.push((
                        id,
                        4,
                        format!("rule_evaluated:phase:1:rule:{rule}:matched:{yes}"),
                    ));
                }
                if yes {
                    expected.push((id, 0, format!("log:{rule}")));
                }
            }
            assert_eq!(events, expected);
            // The host can retain only engine metadata, not request or operand text.
            for (_, _, event) in &events {
                assert!(
                    !event.contains("iris")
                        && !event.contains("missing")
                        && !event.contains("/garden")
                );
            }
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(*trace.0.lock().unwrap(), events);
        }
    }
}

#[test]
fn empty_whole_tx_and_absent_literal_still_enter_but_removed_rule_does_not() {
    let trace = Trace::default();
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule TX "@streq iris" "id:266511,phase:1,pass,nolog"
SecRule TX:missing "!@streq iris" "id:266512,phase:1,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:266513,phase:1,pass,nolog"
SecRuleRemoveById 266513
"#,
        )
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    let events = trace.0.lock().unwrap();
    assert_eq!(events.len(), 4);
    assert_eq!(events[0].2, started(266511, "TX", "whole", 4));
    assert!(events[1].2.ends_with("matched:false"));
    assert!(events[2].2.ends_with("negated:true"));
    assert!(events[3].2.ends_with("matched:false"));
    assert!(events.iter().all(|e| !e.2.contains("266513")));
}

#[derive(Debug)]
struct Failed;
impl Operator for Failed {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        Err(OperatorError("garden operator unavailable".into()))
    }
}
#[test]
fn error_after_entry_has_no_fabricated_result_or_delivery() {
    let trace = Trace::default();
    let mut config = EngineConfig::new();
    config.operators_mut().register("garden", Failed).unwrap();
    let rules = Engine
        .load_with_config(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@garden iris" "id:266521,phase:1,pass,log,msg:'fern'"
"#,
            &config,
        )
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(TransactionError::Operator(_))
    ));
    assert!(tx.messages().is_empty());
    let events = trace.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert!(
        events[0]
            .2
            .contains("operator:custom:target:REQUEST_METHOD")
    );
    assert!(!events[0].2.contains("iris"));
    assert!(
        Engine
            .load(r#"SecRule REQUEST_METHOD "@rx [" "id:266522,phase:1,pass""#)
            .is_err()
    );
}

#[derive(Debug)]
struct Unwinding;
impl Observer for Unwinding {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        if e.event.starts_with("operator_execution_started:") {
            panic!("garden callback");
        }
    }
}
#[test]
fn callback_unwinding_and_no_recipient_leave_evaluation_unchanged() {
    let rules = Engine.load(SOURCE).unwrap();
    for rules in [
        rules
            .clone()
            .with_debug_observation_level(DebugObservationLevel::Execution),
        rules
            .with_phase_observer(Unwinding)
            .with_debug_observation_level(DebugObservationLevel::Execution),
    ] {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 3);
        assert_eq!(tx.tx_get("witness").unwrap(), Some(b"seen".as_slice()));
    }
}

#[test]
fn transformed_dynamic_uri_and_multiple_whole_tx_candidates_keep_one_entry_per_rule() {
    for phase in 1..=5 {
        let trace = Trace::default();
        let source = format!(
            r#"SecRuleEngine On
SecResponseBodyAccess On
SecAction "id:266531,phase:{phase},pass,nolog,setvar:tx.flower=/garden,setvar:tx.neighbor=fern"
SecRule REQUEST_URI "@streq %{{TX.flower}}" "id:266532,phase:{phase},pass,log,t:lowercase,msg:'iris'"
SecRule TX "!@streq moss" "id:266533,phase:{phase},pass,nolog"
"#
        );
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(DebugObservationLevel::Execution);
        let method = b"GET".to_vec();
        let uri = b"/GARDEN".to_vec();
        let mut tx = rules.transaction(Request::with_uri(&method, &uri));
        for outcome in [
            tx.process_request_headers(),
            tx.process_request_body(),
            tx.process_response_headers(),
            tx.process_response_body(),
            tx.process_logging(),
        ] {
            assert_eq!(outcome.unwrap(), Outcome::Continue);
        }
        assert_eq!(uri, b"/GARDEN");
        assert_eq!(tx.tx_get("flower").unwrap(), Some(b"/garden".as_slice()));
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            vec![266532]
        );
        let events = trace.0.lock().unwrap();
        let starts = events
            .iter()
            .filter(|e| e.2.starts_with("operator_execution_started:"))
            .collect::<Vec<_>>();
        assert_eq!(starts.len(), 2);
        assert!(starts[0].2.contains(&format!("phase:{phase}:rule:266532:")));
        assert!(starts[0].2.contains(
            "target:REQUEST_URI:selection:scalar:operand:dynamic:configured_bytes:12:negated:false"
        ));
        assert!(
            starts[1].2.contains(
                "target:TX:selection:whole:operand:literal:configured_bytes:4:negated:true"
            )
        );
        assert!(
            events
                .iter()
                .all(|e| !e.2.contains("flower") && !e.2.contains("/garden"))
        );
    }
}
