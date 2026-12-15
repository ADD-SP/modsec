use modsec::{
    Engine, Observer, Outcome, PhaseBoundary, PhaseEvent, PhaseObservation, PhaseResult, Request,
    RuleEvent, RuleObservation,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Events(Arc<Mutex<Vec<Event>>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    Phase(PhaseObservation),
    Rule(RuleObservation),
}

impl Observer for Events {
    fn on_phase(&self, _: PhaseEvent) {
        panic!("legacy callback unexpectedly called");
    }

    fn on_phase_context(&self, event: PhaseObservation) {
        self.0.lock().unwrap().push(Event::Phase(event));
    }

    fn on_rule_context(&self, event: RuleObservation) {
        self.0.lock().unwrap().push(Event::Rule(event));
    }
}

#[test]
fn shared_observer_correlates_interleaved_normal_terminal_and_error_events() {
    let observer = Events::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:881,phase:1,pass,nolog\"\n",
            "SecAction \"id:882,phase:2,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq STOP\" \"id:883,phase:1,deny,status:403\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut a = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    let mut b = rules.transaction(Request::new("GET").with_request_body(b"pear"));
    let aid = a.observer_transaction_id();
    let bid = b.observer_transaction_id();
    assert_ne!(aid, bid);
    assert_eq!(a.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(b.process_request_headers().unwrap(), Outcome::Continue);
    a.process_request_body().unwrap();
    b.process_request_body().unwrap();

    let mut terminal = rules.transaction(Request::new("STOP"));
    let tid = terminal.observer_transaction_id();
    assert_eq!(
        terminal.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 883
        }
    );

    let error_rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:884,phase:1,pass,setvar:TX.value=%{UNKNOWN}\"\n")
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut error = error_rules.transaction(Request::new("GET"));
    let eid = error.observer_transaction_id();
    assert!(error.process_request_headers().is_err());

    let events = observer.0.lock().unwrap();
    for (id, method_matched) in [(aid, true), (bid, false)] {
        let matching: Vec<_> = events
            .iter()
            .filter(|event| matches!(event, Event::Phase(p) if p.transaction_id == id))
            .collect();
        assert_eq!(matching.len(), 4);
        for phase in 1..=2 {
            assert_eq!(
                matching.iter().filter(|e| matches!(e, Event::Phase(p) if p.phase.phase == phase && p.phase.boundary == PhaseBoundary::Started && p.phase.result.is_none())).count(),
                1
            );
            assert_eq!(
                matching.iter().filter(|e| matches!(e, Event::Phase(p) if p.phase.phase == phase && p.phase.boundary == PhaseBoundary::Finished && p.phase.result == Some(PhaseResult::Continue))).count(),
                1
            );
        }
        let rules: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                Event::Rule(r) if r.transaction_id == id => Some(*r),
                _ => None,
            })
            .collect();
        assert_eq!(rules.len(), 3);
        assert!(rules.contains(&RuleObservation {
            transaction_id: id,
            phase: 1,
            rule: RuleEvent {
                rule_id: 881,
                matched: method_matched,
                intervention: None
            }
        }));
        assert!(rules.contains(&RuleObservation {
            transaction_id: id,
            phase: 2,
            rule: RuleEvent {
                rule_id: 882,
                matched: true,
                intervention: None
            }
        }));
        assert!(rules.contains(&RuleObservation {
            transaction_id: id,
            phase: 1,
            rule: RuleEvent {
                rule_id: 883,
                matched: false,
                intervention: None
            }
        }));
    }

    let terminal_events: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::Phase(p) if p.transaction_id == tid => Some(p.phase),
            _ => None,
        })
        .collect();
    assert_eq!(terminal_events.len(), 2);
    assert_eq!(
        terminal_events[0],
        PhaseEvent {
            phase: 1,
            boundary: PhaseBoundary::Started,
            result: None
        }
    );
    assert_eq!(
        terminal_events[1],
        PhaseEvent {
            phase: 1,
            boundary: PhaseBoundary::Finished,
            result: Some(PhaseResult::Intervene)
        }
    );
    assert!(events.iter().any(|e| matches!(e, Event::Rule(r) if r.transaction_id == tid && r.phase == 1 && r.rule.rule_id == 883 && r.rule.matched && r.rule.intervention == Some(403))));

    let error_events: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::Phase(p) if p.transaction_id == eid => Some(p.phase),
            _ => None,
        })
        .collect();
    assert_eq!(
        error_events,
        vec![
            PhaseEvent {
                phase: 1,
                boundary: PhaseBoundary::Started,
                result: None
            },
            PhaseEvent {
                phase: 1,
                boundary: PhaseBoundary::Finished,
                result: Some(PhaseResult::Error)
            },
        ]
    );
    assert!(events.iter().all(|event| match event {
        Event::Phase(p) => [aid, bid, tid, eid].contains(&p.transaction_id),
        Event::Rule(r) => [aid, bid, tid, eid].contains(&r.transaction_id),
    }));
}
