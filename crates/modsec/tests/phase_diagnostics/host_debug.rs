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
fn standalone_action_has_execution_entry_diagnostic_and_later_readback() {
    let source = "SecRuleEngine On\nSecAction \"id:732010,phase:1,pass,log,setvar:TX.fruit=pear\"\nSecRule TX:fruit \"@streq pear\" \"id:732011,phase:1,pass,nolog\"\nSecRule TX:fruit \"@streq pear\" \"id:732012,phase:2,pass,nolog\"\n";
    let trace = Trace::default();
    let rules = Engine
        .load(source)
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::Execution);
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    let events = trace.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .map(|event| event.2.as_str())
            .collect::<Vec<_>>(),
        [
            "phase_started:1",
            "rule_execution_started:phase:1:rule:732010:kind:unconditional",
            "operator_execution_started:phase:1:rule:732011:operator:string:Streq:target:TX:selection:literal:operand:literal:configured_bytes:4:negated:false",
            "rule_evaluated:phase:1:rule:732011:matched:true",
            "phase_finished:1",
            "phase_started:2",
            "operator_execution_started:phase:2:rule:732012:operator:string:Streq:target:TX:selection:literal:operand:literal:configured_bytes:4:negated:false",
            "rule_evaluated:phase:2:rule:732012:matched:true",
        ]
    );
    assert!(
        events
            .iter()
            .any(|e| e.2 == "rule_execution_started:phase:1:rule:732010:kind:unconditional")
    );
    assert!(
        events
            .iter()
            .any(|e| e.2 == "rule_evaluated:phase:1:rule:732011:matched:true")
    );
    assert!(
        events
            .iter()
            .any(|e| e.2 == "rule_evaluated:phase:2:rule:732012:matched:true")
    );
    assert!(events.iter().all(|e| e.0 == tx.observer_transaction_id()));
}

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
            "operator_execution_started:phase:1:rule:732001:operator:string:Streq:target:REQUEST_METHOD:selection:scalar:operand:literal:configured_bytes:4:negated:false",
            "operator_call:phase:1:rule:732001:member:0:operator:StrEq:parameter:\"POST\":targets:[\"REQUEST_METHOD\"]:negated:false",
            "operator_result:phase:1:rule:732001:member:0:matched:true",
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
    assert!(Engine.load("SecDebugLogLevel apple").is_err()); // invalid configuration remains an error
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
                        "operator_execution_started:phase:2:rule:250402:operator:string:Streq:target:REQUEST_METHOD:selection:scalar:operand:literal:configured_bytes:3:negated:false",
                        "operator_call:phase:2:rule:250402:member:0:operator:StrEq:parameter:\"GET\":targets:[\"REQUEST_METHOD\"]:negated:false",
                        "operator_result:phase:2:rule:250402:member:0:matched:true",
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

mod configured_inapplicability {
    use super::*;
    use modsec::LogDeliveryObservation;

    #[derive(Debug, Default, Clone)]
    struct Host {
        debug: Trace,
        logs: Arc<Mutex<Vec<u64>>>,
    }
    impl Observer for Host {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_debug(&self, event: DebugObservation<'_>) {
            self.debug.on_debug(event);
        }
        fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
            self.logs.lock().unwrap().push(event.rule_id);
        }
    }

    #[test]
    fn garden_reasons_order_association_and_separate_delivery() {
        for phase in [1, 2, 3, 5] {
            for (directive, reason) in [
                (
                    "SecRuleRemoveById 254201\nSecRuleRemoveById 254203",
                    "SecRuleRemoveById",
                ),
                ("SecRuleRemoveByTag garden", "SecRuleRemoveByTag"),
                ("SecRuleRemoveByMsg iris", "SecRuleRemoveByMsg"),
            ] {
                let source = format!(
                    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:254201,phase:{phase},pass,log,msg:'iris',tag:'garden'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:254202,phase:{phase},pass,log,msg:'fern'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:254203,phase:{phase},pass,log,msg:'iris',tag:'garden'\"\n{directive}\n"
                );
                let host = Host::default();
                let rules = Engine
                    .load(&source)
                    .unwrap()
                    .with_phase_observer(host.clone())
                    .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
                let mut previous = None;
                for method in ["GET", "POST", "GET"] {
                    host.debug.0.lock().unwrap().clear();
                    host.logs.lock().unwrap().clear();
                    let mut tx = rules.transaction(Request::new(method));
                    let id = tx.observer_transaction_id();
                    assert_ne!(previous, Some(id));
                    previous = Some(id);
                    let outcome = match phase {
                        1 => tx.process_request_headers(),
                        2 => tx.process_request_body(),
                        3 => tx.process_response_headers(),
                        _ => tx.process_logging(),
                    };
                    assert_eq!(outcome.unwrap(), Outcome::Continue);
                    let matched = method == "GET";
                    let events = host.debug.0.lock().unwrap();
                    let processing = events
                        .iter()
                        .filter(|e| e.2.starts_with("rule_"))
                        .collect::<Vec<_>>();
                    assert_eq!(processing.len(), 3);
                    assert_eq!(
                        (processing[0].0, processing[0].1, processing[0].2.as_str()),
                        (
                            id,
                            9,
                            format!("rule_skipped:phase:{phase}:rule:254201:reason:{reason}")
                                .as_str()
                        )
                    );
                    assert_eq!(
                        (processing[1].0, processing[1].1, processing[1].2.as_str()),
                        (
                            id,
                            4,
                            format!("rule_evaluated:phase:{phase}:rule:254202:matched:{matched}")
                                .as_str()
                        )
                    );
                    assert_eq!(
                        (processing[2].0, processing[2].1, processing[2].2.as_str()),
                        (
                            id,
                            9,
                            format!("rule_skipped:phase:{phase}:rule:254203:reason:{reason}")
                                .as_str()
                        )
                    );
                    assert_eq!(
                        host.logs.lock().unwrap().as_slice(),
                        if matched { &[254202][..] } else { &[] }
                    );
                    assert_eq!(tx.messages().len(), usize::from(matched));
                    if matched {
                        assert_eq!(tx.messages()[0].rule_id, 254202);
                    }
                }
            }
        }
    }

    #[test]
    fn thresholds_empty_phases_repeated_calls_and_engine_off() {
        let source = include_str!("../../../../verification/ordinary-rule-processing/garden.conf");
        for level in [
            DebugObservationLevel::Off,
            DebugObservationLevel::Execution,
            DebugObservationLevel::Audit,
            DebugObservationLevel::RuleProcessing,
        ] {
            for off in [false, true] {
                let trace = Trace::default();
                let rules = Engine
                    .load(&source.replace(
                        "SecRuleEngine On",
                        if off {
                            "SecRuleEngine Off"
                        } else {
                            "SecRuleEngine On"
                        },
                    ))
                    .unwrap()
                    .with_phase_observer(trace.clone())
                    .with_debug_observation_level(level);
                let mut tx = rules.transaction(Request::new("GET"));
                tx.process_request_headers().unwrap();
                tx.process_request_headers().unwrap();
                tx.process_request_body().unwrap();
                let events = trace.0.lock().unwrap();
                assert_eq!(
                    events
                        .iter()
                        .filter(|e| e.2.starts_with("rule_skipped:"))
                        .count(),
                    if !off && level == DebugObservationLevel::RuleProcessing {
                        2
                    } else {
                        0
                    }
                );
                assert_eq!(tx.messages().len(), usize::from(!off));
            }
        }
        let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:254204,phase:1,pass,msg:'iris'\"\nSecRuleRemoveById 254204").unwrap()
            .with_phase_observer(PanicTrace).with_debug_observation_level(DebugObservationLevel::RuleProcessing);
        assert_eq!(
            rules
                .transaction(Request::new("GET"))
                .process_request_headers()
                .unwrap(),
            Outcome::Continue
        );
        let trace = Trace::default();
        let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:254204,phase:1,pass,msg:'iris'\"\nSecRuleRemoveById 254204").unwrap()
            .with_phase_observer(trace.clone()).with_debug_observation_level(DebugObservationLevel::RuleProcessing);
        rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap();
        assert_eq!(
            trace
                .0
                .lock()
                .unwrap()
                .iter()
                .filter(|e| e.2.starts_with("rule_skipped:"))
                .count(),
            1
        );
    }

    #[test]
    fn invalid_configuration_and_out_of_order_host_calls_do_not_invent_skips() {
        assert!(Engine.load("SecRuleRemoveById garden").is_err());
        let trace = Trace::default();
        let rules = Engine
            .load(include_str!(
                "../../../../verification/ordinary-rule-processing/garden.conf"
            ))
            .unwrap()
            .with_phase_observer(trace.clone())
            .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        trace.0.lock().unwrap().clear();
        assert!(matches!(
            tx.process_connection(),
            Err(modsec::TransactionError::State(
                modsec::state::StateError::ConnectionPhaseOutOfOrder
            ))
        ));
        assert!(
            trace
                .0
                .lock()
                .unwrap()
                .iter()
                .all(|e| !e.2.starts_with("rule_skipped:"))
        );
        let mut fresh = rules.transaction(Request::new("GET"));
        assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(fresh.messages().len(), 1);
    }
}

// A disruptive return must not flush configured removals beyond its source position.
#[test]
fn configured_removals_stop_at_interruption_and_flush_on_natural_completion() {
    let source = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:254210,phase:1,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:254211,phase:1,deny,status:403"
SecRule REQUEST_METHOD "@streq GET" "id:254212,phase:1,pass,nolog"
SecRuleRemoveById 254210
SecRuleRemoveById 254212
"#;
    let trace = Trace::default();
    let rules = Engine
        .load(source)
        .unwrap()
        .with_phase_observer(trace.clone())
        .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
    for method in ["GET", "POST", "GET"] {
        trace.0.lock().unwrap().clear();
        let mut tx = rules.transaction(Request::new(method));
        let outcome = tx.process_request_headers().unwrap();
        assert_eq!(
            outcome,
            if method == "POST" {
                Outcome::Deny {
                    status: 403,
                    rule_id: 254211,
                }
            } else {
                Outcome::Continue
            }
        );
        let events = trace.0.lock().unwrap();
        let skips = events
            .iter()
            .filter(|e| e.2.starts_with("rule_skipped:"))
            .map(|e| e.2.as_str())
            .collect::<Vec<_>>();
        let first = "rule_skipped:phase:1:rule:254210:reason:SecRuleRemoveById";
        let last = "rule_skipped:phase:1:rule:254212:reason:SecRuleRemoveById";
        assert_eq!(
            skips,
            if method == "POST" {
                vec![first]
            } else {
                vec![first, last]
            }
        );
        assert!(events.iter().all(|e| e.0 == tx.observer_transaction_id()));
    }
}
