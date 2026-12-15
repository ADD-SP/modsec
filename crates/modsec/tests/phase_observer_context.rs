use modsec::{Engine, Observer, PhaseEvent, PhaseObservation, Request, RuleObservation};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Events(Arc<Mutex<Vec<(PhaseObservation, bool)>>>);
impl Observer for Events {
    fn on_phase(&self, _: PhaseEvent) {
        panic!("legacy callback unexpectedly called");
    }
    fn on_phase_context(&self, event: PhaseObservation) {
        self.0.lock().unwrap().push((event, false));
    }
    fn on_rule_context(&self, event: RuleObservation) {
        self.0.lock().unwrap().push((
            PhaseObservation {
                transaction_id: event.transaction_id,
                phase: PhaseEvent {
                    phase: event.phase,
                    boundary: modsec::PhaseBoundary::Started,
                    result: None,
                },
            },
            true,
        ));
    }
}

#[test]
fn shared_observer_joins_interleaved_phase_and_rule_events() {
    let observer = Events::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:881,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_BODY \"@contains apple\" \"id:882,phase:2,pass,nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut a = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    let mut b = rules.transaction(Request::new("GET").with_request_body(b"pear"));
    let aid = a.observer_transaction_id();
    let bid = b.observer_transaction_id();
    assert_ne!(aid, bid);
    a.process_request_headers().unwrap();
    b.process_request_headers().unwrap();
    a.process_request_body().unwrap();
    b.process_request_body().unwrap();
    let seen = observer.0.lock().unwrap();
    assert_eq!(seen.len(), 12);
    for (event, rule) in seen.iter() {
        assert!(event.transaction_id == aid || event.transaction_id == bid);
        if *rule {
            assert!(event.phase.phase == 1 || event.phase.phase == 2);
        }
    }
    for id in [aid, bid] {
        assert!(
            seen.iter()
                .any(|(e, r)| e.transaction_id == id && *r && e.phase.phase == 1)
        );
        assert!(
            seen.iter()
                .any(|(e, r)| e.transaction_id == id && *r && e.phase.phase == 2)
        );
        assert!(
            seen.iter()
                .filter(|(e, r)| e.transaction_id == id && !*r)
                .count()
                >= 4
        );
    }
}
