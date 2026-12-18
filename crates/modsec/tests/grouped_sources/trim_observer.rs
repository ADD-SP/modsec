use modsec::{Engine, Observer, Request, RuleObservation, TrimObservation, TrimObservationLevel};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen {
    tx: u64,
    phase: u8,
    rule: u64,
    selector: String,
    key: Option<Vec<u8>>,
    candidate: usize,
    step: usize,
    changed: Option<bool>,
    value: Vec<u8>,
}
#[derive(Debug, Clone, Default)]
struct Trace {
    values: Arc<Mutex<Vec<Seen>>>,
    order: Arc<Mutex<Vec<&'static str>>>,
    enabled: bool,
    panic_query: bool,
    panic_callback: bool,
}
impl Observer for Trace {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn trim_observation_level(&self) -> TrimObservationLevel {
        assert!(!self.panic_query, "query fault control");
        if self.enabled {
            TrimObservationLevel::Values
        } else {
            TrimObservationLevel::Disabled
        }
    }
    fn on_trim(&self, e: TrimObservation<'_>) {
        assert!(!self.panic_callback, "callback fault control");
        self.order.lock().unwrap().push("trim");
        self.values.lock().unwrap().push(Seen {
            tx: e.transaction_id,
            phase: e.phase,
            rule: e.rule_id,
            selector: e.selector.to_owned(),
            key: e.key.map(<[u8]>::to_vec),
            candidate: e.candidate_index,
            step: e.transformation_index,
            changed: e.changed,
            value: e.value.to_vec(),
        });
    }
    fn on_rule_context(&self, _: RuleObservation) {
        self.order.lock().unwrap().push("rule");
    }
}
fn run(actions: &str, uri: &[u8], trace: Trace) {
    let rules = Engine
        .load(&format!(
            "SecRuleEngine On\nSecRule ARGS \"@contains test \" \"id:1,phase:1,pass,{actions}\""
        ))
        .unwrap()
        .with_phase_observer(trace);
    let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
}
#[test]
fn original_reduced_case_reports_actual_trim_before_nonmatching_rule() {
    let trace = Trace {
        enabled: true,
        ..Trace::default()
    };
    run(
        "t:trim",
        b"/test.pl?param1=   test   &param2=test2",
        trace.clone(),
    );
    let seen = trace.values.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert_eq!(
        (seen[0].phase, seen[0].rule, seen[0].selector.as_str()),
        (1, 1, "ARGS")
    );
    assert_eq!(seen[0].key.as_deref(), Some(b"param1".as_slice()));
    assert_eq!(seen[1].key.as_deref(), Some(b"param2".as_slice()));
    assert_eq!((seen[0].candidate, seen[1].candidate), (0, 1));
    assert_eq!((seen[0].step, seen[1].step), (0, 0));
    assert_eq!(seen[0].value, b"test");
    assert_eq!(seen[1].value, b"test2");
    assert_eq!(seen[0].changed, Some(true));
    assert_eq!(seen[1].changed, Some(false));
    assert_eq!(seen[0].tx, seen[1].tx);
    assert_eq!(*trace.order.lock().unwrap(), ["trim", "trim", "rule"]);
}
#[test]
fn default_disabled_and_fault_controls_do_not_change_evaluation() {
    for trace in [
        Trace::default(),
        Trace {
            enabled: true,
            panic_query: true,
            ..Trace::default()
        },
        Trace {
            enabled: true,
            panic_callback: true,
            ..Trace::default()
        },
    ] {
        run("t:trim", b"/?a= test ", trace.clone());
        assert!(trace.values.lock().unwrap().is_empty());
        assert_eq!(*trace.order.lock().unwrap(), ["rule"]);
    }
}
#[test]
fn immediate_outcome_order_binary_empty_reset_and_transaction_isolation() {
    let trace = Trace {
        enabled: true,
        ..Trace::default()
    };
    run(
        "t:trim,t:uppercase,t:trim",
        b"/?a=%20test%20&b=%20%20&c=%00%ff",
        trace.clone(),
    );
    let first = trace.values.lock().unwrap().clone();
    assert_eq!(
        first.iter().map(|e| e.value.clone()).collect::<Vec<_>>(),
        [
            b"test".to_vec(),
            b"TEST".to_vec(),
            vec![],
            vec![],
            vec![0, 255],
            vec![0, 255]
        ]
    );
    assert_eq!(
        first.iter().map(|e| e.step).collect::<Vec<_>>(),
        [0, 2, 0, 2, 0, 2]
    );
    run("t:trim,t:none,t:uppercase", b"/?a= test ", trace.clone());
    run("t:trim", b"/", trace.clone());
    assert_eq!(*trace.values.lock().unwrap(), first);
    run("t:trim", b"/?z= test ", trace.clone());
    let all = trace.values.lock().unwrap();
    assert_ne!(all.last().unwrap().tx, first[0].tx);
}
#[test]
fn cleared_removed_and_unexecuted_paths_are_silent() {
    let trace = Trace {
        enabled: true,
        ..Trace::default()
    };
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS \"@streq x\" \"id:2,phase:1,pass,t:trim\"\n",
            "SecRuleRemoveById 2\n",
            "SecRule ARGS \"@streq x\" \"id:3,phase:2,pass,t:trim\"\n"
        ))
        .unwrap()
        .with_phase_observer(trace.clone());
    rules
        .transaction(Request::with_uri(b"GET", b"/?a= x "))
        .process_request_headers()
        .unwrap();
    assert!(trace.values.lock().unwrap().is_empty());
}

#[derive(Debug)]
struct Broken;
impl modsec::CustomTransformation for Broken {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, modsec::TransformationError> {
        Err(modsec::TransformationError("trim error control".into()))
    }
}
#[test]
fn transform_errors_report_only_steps_actually_completed() {
    let mut config = modsec::EngineConfig::new();
    config
        .transformations_mut()
        .register("broken", Broken)
        .unwrap();
    for (actions, count) in [("t:broken,t:trim", 0), ("t:trim,t:broken,t:trim", 1)] {
        let trace = Trace {
            enabled: true,
            ..Trace::default()
        };
        let rules = Engine
            .load_with_config(
                &format!(
                    "SecRuleEngine On\nSecRule ARGS \"@streq test\" \"id:5,phase:1,pass,{actions}\""
                ),
                &config,
            )
            .unwrap()
            .with_phase_observer(trace.clone());
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?a= test "));
        assert!(matches!(
            tx.process_request_headers(),
            Err(modsec::TransactionError::Transformation(_))
        ));
        assert_eq!(trace.values.lock().unwrap().len(), count);
        assert!(!trace.order.lock().unwrap().contains(&"rule"));
    }
}

#[test]
fn debug_levels_do_not_consent_and_unsupported_modes_stay_silent() {
    for (selector, extra) in [("ARGS", "multiMatch"), ("TX:x", "t:trim")] {
        let trace = Trace {
            enabled: true,
            ..Trace::default()
        };
        let rules = Engine.load(&format!("SecDebugLogLevel 9\nSecRuleEngine On\nSecRule {selector} \"@streq test\" \"id:6,phase:1,pass,t:trim,{extra}\"" )).unwrap().with_phase_observer(trace.clone());
        rules
            .transaction(Request::with_uri(b"GET", b"/?a= test "))
            .process_request_headers()
            .unwrap();
        assert!(trace.values.lock().unwrap().is_empty());
    }
    let trace = Trace::default();
    let rules = Engine
        .load("SecDebugLogLevel 9\nSecRule ARGS \"@streq test\" \"id:7,phase:1,pass,t:trim\"")
        .unwrap()
        .with_debug_observation_level(modsec::DebugObservationLevel::RuleProcessing)
        .with_phase_observer(trace.clone());
    rules
        .transaction(Request::with_uri(b"GET", b"/?a= test "))
        .process_request_headers()
        .unwrap();
    assert!(trace.values.lock().unwrap().is_empty());
}
#[test]
fn reused_ruleset_keeps_transactions_separate_and_chains_silent() {
    let trace = Trace {
        enabled: true,
        ..Trace::default()
    };
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS \"@streq test\" \"id:8,phase:1,pass,t:trim\"")
        .unwrap()
        .with_phase_observer(trace.clone());
    for uri in [b"/?a= test ".as_slice(), b"/", b"/?b=test"] {
        rules
            .transaction(Request::with_uri(b"GET", uri))
            .process_request_headers()
            .unwrap();
    }
    let seen = trace.values.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert_ne!(seen[0].tx, seen[1].tx);
    drop(seen);
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS \"@streq test\" \"id:9,phase:1,pass,t:trim,chain\"\nSecRule ARGS \"@streq test\" \"t:trim\"").unwrap().with_phase_observer(trace.clone());
    rules
        .transaction(Request::with_uri(b"GET", b"/?a= test "))
        .process_request_headers()
        .unwrap();
    assert_eq!(trace.values.lock().unwrap().len(), 2);
}
