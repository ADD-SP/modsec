use modsec::{
    DebugObservation, DebugObservationLevel, Engine, EngineConfig, Observer, Outcome, PhaseEvent,
    Request, TransactionError, TransformationError,
};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Trace(Arc<Mutex<Vec<(u64, u8, String)>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        if e.event.starts_with("operator_call:") || e.event.starts_with("operator_result:") {
            self.0
                .lock()
                .unwrap()
                .push((e.transaction_id, e.level, e.event.into()));
        }
    }
}
const SOURCE: &str = include_str!("../../../../verification/operator-rendering/rules.conf");

#[test]
fn native_reproducer_actual_operands_results_labels_chain_and_phase_order() {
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
        let mut previous = None;
        for method in ["BLOOM", "DRIFT", "BLOOM"] {
            trace.0.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::with_uri(
                method.as_bytes(),
                if method == "DRIFT" {
                    b"/glade"
                } else {
                    b"/meadow"
                },
            ));
            let token = tx.observer_transaction_id();
            assert_ne!(previous, Some(token));
            previous = Some(token);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            let matched = method == "BLOOM";
            assert_eq!(
                tx.messages()
                    .iter()
                    .map(|m| m.message.as_deref())
                    .collect::<Vec<_>>(),
                if matched {
                    vec![Some("clover"), Some("aster")]
                } else {
                    vec![]
                }
            );
            let events = trace.0.lock().unwrap();
            if level == DebugObservationLevel::Off {
                assert!(events.is_empty());
                continue;
            }
            let mut expected = vec![
                (1, 268602, 0, "StrEq", "BLOOM", "REQUEST_METHOD", matched),
                (1, 268603, 0, "Pm", "meadow arbor", "REQUEST_URI", matched),
                (1, 268604, 0, "StrEq", "BLOOM", "REQUEST_METHOD", matched),
            ];
            if matched {
                expected.push((1, 268604, 1, "StrEq", "/meadow", "REQUEST_URI", true));
            }
            expected.push((2, 268605, 0, "StrEq", "BLOOM", "REQUEST_METHOD", matched));
            expected.push((2, 268606, 0, "Eq", "0", "REQUEST_METHOD", true));
            let rendered = expected.into_iter().flat_map(|(phase, id, member, op, param, target, yes)| [
                (token, 4, format!("operator_call:phase:{phase}:rule:{id}:member:{member}:operator:{op}:parameter:{param:?}:targets:[{target:?}]:negated:false")),
                (token, 4, format!("operator_result:phase:{phase}:rule:{id}:member:{member}:matched:{yes}")),
            ]).collect::<Vec<_>>();
            assert_eq!(*events, rendered);
        }
    }
}

#[test]
fn ordinary_skip_empty_selection_numeric_equality_and_escaped_configured_text() {
    let trace = Trace::default();
    let source = r#"SecRuleEngine On
SecAction "id:268611,phase:1,pass,nolog,skip:1"
SecRule REQUEST_METHOD "@streq withheld" "id:268612,phase:1,pass,nolog"
SecRule REQUEST_HEADERS:X-Petal "@streq absent" "id:268613,phase:1,pass,nolog"
SecRule REQUEST_METHOD "@eq 0" "id:268614,phase:1,pass,nolog"
SecRule REQUEST_URI "@streq %{TX.missing}" "id:268615,phase:2,pass,nolog"
"#;
    let rules = Engine
        .load(source)
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::with_uri(b"BLOOM", b"/meadow"));
    tx.process_request_headers().unwrap();
    assert_eq!(trace.0.lock().unwrap().len(), 4);
    tx.process_request_body().unwrap();
    let events = trace.0.lock().unwrap();
    assert_eq!(events.len(), 6);
    assert!(
        events
            .iter()
            .all(|e| !e.2.contains("268612") && !e.2.contains("/meadow"))
    );
    assert!(
        events[0]
            .2
            .contains("targets:[\"REQUEST_HEADERS:X-Petal\"]")
    );
    assert!(events[1].2.ends_with("matched:false"));
    assert!(events[2].2.contains("operator:Eq:parameter:\"0\""));
    assert!(events[3].2.ends_with("matched:true"));
    assert!(events[4].2.contains("parameter:\"%{TX.missing}\""));
    assert!(events[5].2.ends_with("matched:false"));
}

#[derive(Debug)]
struct Broken;
impl modsec::CustomTransformation for Broken {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Err(TransformationError("petal transform unavailable".into()))
    }
}

#[test]
fn transformation_error_has_entry_but_no_fabricated_result() {
    let trace = Trace::default();
    let mut config = EngineConfig::new();
    config
        .transformations_mut()
        .register("petal", Broken)
        .unwrap();
    let rules = Engine
        .load_with_config(
            r#"SecRule REQUEST_METHOD "@streq BLOOM" "id:268621,phase:1,pass,t:petal""#,
            &config,
        )
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("BLOOM"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(TransactionError::Transformation(_))
    ));
    let events = trace.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert!(events[0].2.starts_with("operator_call:"));
    assert!(
        Engine
            .load(r#"SecRule REQUEST_METHOD "@streq BLOOM" "id:268622,phase:bad,pass""#)
            .is_err()
    );
}

#[test]
fn file_level_filter_is_independent_of_host_threshold() {
    for level in [0, 3, 4, 5, 9, 13] {
        let path = std::env::temp_dir().join(format!(
            "modsec-rendering-{}-{level}.debug",
            std::process::id()
        ));
        let trace = Trace::default();
        let rules = Engine
            .load(&format!(
                "SecDebugLog {}\nSecDebugLogLevel {level}\n{SOURCE}",
                path.display()
            ))
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(DebugObservationLevel::Off);
        let mut tx = rules.transaction(Request::with_uri(b"BLOOM", b"/meadow"));
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        assert!(trace.0.lock().unwrap().is_empty());
        let output = std::fs::read_to_string(&path).unwrap();
        let calls = output
            .lines()
            .filter(|line| line.contains("operator_call:"))
            .count();
        let results = output
            .lines()
            .filter(|line| line.contains("operator_result:"))
            .count();
        assert_eq!(calls, if level >= 4 { 6 } else { 0 });
        assert_eq!(results, calls);
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn child_failure_missing_operand_error_negation_and_literal_escaping() {
    let trace = Trace::default();
    let rules = Engine
        .load(SOURCE)
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::with_uri(b"BLOOM", b"/glade"));
    tx.process_request_headers().unwrap();
    let events = trace.0.lock().unwrap();
    assert_eq!(events.len(), 8);
    assert!(events[6].2.contains("rule:268604:member:1:"));
    assert!(events[7].2.ends_with("matched:false"));
    drop(events);

    trace.0.lock().unwrap().clear();
    assert!(
        Engine
            .load(r#"SecRule REQUEST_METHOD "@streq" "id:268631,phase:1,pass,nolog""#)
            .is_err()
    );
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_URI \"!@streq reed\\path\" \"id:268632,phase:1,pass,nolog\"\n")
        .unwrap().with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::with_uri(b"", b"/glade"));
    tx.process_request_headers().unwrap();
    let events = trace.0.lock().unwrap();
    assert_eq!(events.len(), 2);
    assert!(events[0].2.contains("parameter:\"reed\\\\path\""));
    assert!(events[0].2.ends_with("negated:true"));
    assert!(events[1].2.ends_with("matched:true"));
}
