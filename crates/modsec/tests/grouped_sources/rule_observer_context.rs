use modsec::{Engine, Observer, PhaseEvent, Request, RuleObservation};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Events(Arc<Mutex<Vec<RuleObservation>>>);
impl Observer for Events {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_rule_context(&self, event: RuleObservation) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn interleaved_transactions_are_attributed_across_phases() {
    let events = Events::default();
    let rules = Engine
        .load(concat!(
            "SecDebugLogLevel 0\n",
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:811,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_BODY \"@contains apple\" \"id:812,phase:2,pass,nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    // The synchronous host observation is independent of the native debug sink.
    assert_eq!(rules.debug_log_level(), 0);
    let body_a = b"apple";
    let body_b = b"pear";
    let mut a = rules.transaction(Request::new("POST").with_request_body(body_a));
    let mut b = rules.transaction(Request::new("GET").with_request_body(body_b));
    a.process_request_headers().unwrap();
    b.process_request_headers().unwrap();
    a.process_request_body().unwrap();
    b.process_request_body().unwrap();
    let observations = events.0.lock().unwrap();
    assert_eq!(observations.len(), 4);
    assert_eq!(observations[0].phase, 1);
    assert_eq!(observations[0].rule.rule_id, 811);
    assert!(observations[0].rule.matched);
    assert_eq!(observations[1].phase, 1);
    assert_eq!(observations[1].rule.rule_id, 811);
    assert!(!observations[1].rule.matched);
    assert_eq!(observations[2].phase, 2);
    assert_eq!(observations[2].rule.rule_id, 812);
    assert!(observations[2].rule.matched);
    assert_eq!(observations[3].phase, 2);
    assert_eq!(observations[3].rule.rule_id, 812);
    assert!(!observations[3].rule.matched);
    assert_ne!(
        observations[0].transaction_id,
        observations[1].transaction_id
    );
    assert_eq!(
        observations[0].transaction_id,
        observations[2].transaction_id
    );
    assert_eq!(
        observations[1].transaction_id,
        observations[3].transaction_id
    );
}

#[test]
fn secaction_and_response_phase_observations_keep_context() {
    let events = Events::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:813,phase:1,pass,nolog\"\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:814,phase:3,pass,nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET").with_response_status(201));
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();

    let observations = events.0.lock().unwrap();
    assert_eq!(observations.len(), 2);
    assert_eq!(observations[0].phase, 1);
    assert_eq!(observations[0].rule.rule_id, 813);
    assert!(observations[0].rule.matched);
    assert_eq!(observations[1].phase, 3);
    assert_eq!(observations[1].rule.rule_id, 814);
    assert!(observations[1].rule.matched);
    assert_eq!(
        observations[0].transaction_id,
        observations[1].transaction_id
    );
}
