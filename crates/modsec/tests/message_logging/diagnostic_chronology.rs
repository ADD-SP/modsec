use modsec::{
    DebugObservation, DebugObservationLevel, Engine, LogDeliveryObservation, Observer, Outcome,
    PhaseEvent, Request, RuleObservation,
};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Event {
    Skip(u8, u64),
    Evaluation(u8, u64, bool),
    Rule(u8, u64, bool),
    Delivery(u8, u64, usize),
}
#[derive(Debug, Clone, Default)]
struct Host(Arc<Mutex<Vec<(u64, Event)>>>);
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_debug(&self, e: DebugObservation<'_>) {
        let fields = e.event.split(':').collect::<Vec<_>>();
        let event = match fields[0] {
            "rule_skipped" => Event::Skip(fields[2].parse().unwrap(), fields[4].parse().unwrap()),
            "rule_evaluated" => Event::Evaluation(
                fields[2].parse().unwrap(),
                fields[4].parse().unwrap(),
                fields[6].parse().unwrap(),
            ),
            _ => return,
        };
        self.0.lock().unwrap().push((e.transaction_id, event));
    }
    fn on_rule_context(&self, e: RuleObservation) {
        self.0.lock().unwrap().push((
            e.transaction_id,
            Event::Rule(e.phase, e.rule.rule_id, e.rule.matched),
        ));
    }
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push((
            e.transaction_id,
            Event::Delivery(e.phase, e.rule_id, e.occurrence),
        ));
    }
}
fn source(phase: u8, removal: &str, log: &str) -> String {
    format!(
        "SecRuleEngine On\nSecAuditEngine Off\nSecResponseBodyAccess On\n\
SecRule REQUEST_METHOD \"@streq GET\" \"id:255401,phase:{phase},pass,log,msg:'iris',tag:'garden'\"\n\
SecRule REQUEST_METHOD \"@streq GET\" \"id:255402,phase:{phase},pass,{log},msg:'fern'\"\n\
SecRule REQUEST_METHOD \"@streq GET\" \"id:255403,phase:{phase},pass,log,msg:'lily',tag:'garden'\"\n{removal}\n"
    )
}

#[test]
fn cross_channel_order_gating_removals_phases_and_isolation() {
    for phase in [1, 2, 3, 4, 5] {
        for removal in [
            "SecRuleRemoveByTag garden",
            "SecRuleRemoveById 255401\nSecRuleRemoveById 255403",
            "SecRuleRemoveByMsg iris\nSecRuleRemoveByMsg lily",
        ] {
            for level in [
                DebugObservationLevel::Off,
                DebugObservationLevel::Execution,
                DebugObservationLevel::Audit,
                DebugObservationLevel::RuleProcessing,
            ] {
                for log in ["log", "nolog"] {
                    let host = Host::default();
                    let rules = Engine
                        .load(&source(phase, removal, log))
                        .unwrap()
                        .with_phase_observer(host.clone())
                        .with_debug_observation_level(level);
                    let mut previous = None;
                    for method in ["GET", "POST", "GET"] {
                        host.0.lock().unwrap().clear();
                        let mut tx =
                            rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
                        let id = tx.observer_transaction_id();
                        assert_ne!(previous, Some(id));
                        previous = Some(id);
                        for result in [
                            tx.process_request_headers(),
                            tx.process_request_body(),
                            tx.process_response_headers(),
                            tx.process_response_body(),
                            tx.process_logging(),
                        ] {
                            assert_eq!(result.unwrap(), Outcome::Continue);
                        }
                        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
                        let matched = method == "GET";
                        let mut expected = Vec::new();
                        if level == DebugObservationLevel::RuleProcessing {
                            expected.push(Event::Skip(phase, 255401));
                        }
                        // Existing rule callbacks are before the successful diagnostic,
                        // but after the nonmatch diagnostic; neither is a delivery.
                        if matched {
                            expected.push(Event::Rule(phase, 255402, matched));
                        }
                        if level >= DebugObservationLevel::Execution {
                            expected.push(Event::Evaluation(phase, 255402, matched));
                        }
                        if !matched {
                            expected.push(Event::Rule(phase, 255402, matched));
                        }
                        if matched && log == "log" {
                            expected.push(Event::Delivery(phase, 255402, 0));
                        }
                        if level == DebugObservationLevel::RuleProcessing {
                            expected.push(Event::Skip(phase, 255403));
                        }
                        let actual = host.0.lock().unwrap();
                        assert!(actual.iter().all(|e| e.0 == id));
                        assert_eq!(
                            actual.iter().map(|e| e.1.clone()).collect::<Vec<_>>(),
                            expected,
                            "phase={phase}, method={method}, level={level:?}, removal={removal}, log={log}"
                        );
                        assert_eq!(tx.messages().len(), usize::from(matched && log == "log"));
                        assert_eq!(tx.retained_messages().len(), tx.messages().len());
                        if let Some(message) = tx.messages().first() {
                            assert_eq!(message.rule_id, 255402);
                            assert_eq!(message.message.as_deref(), Some("fern"));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn malformed_neighbor_is_rejected_without_callbacks() {
    let host = Host::default();
    assert!(
        Engine
            .load(&source(6, "SecRuleRemoveByTag garden", "log"))
            .is_err()
    );
    assert!(host.0.lock().unwrap().is_empty());
}

#[test]
fn bare_name_grouping_preserves_rule_boundary_chronology() {
    let host = Host::default();
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
SecRule REQUEST_METHOD \"@streq GET\" \"id:255411,phase:1,pass,log,msg:iris,tag:garden\"\n\
SecRule ARGS_NAMES \"@rx ^(nectarine|nashi)$\" \"id:255412,phase:1,pass,log,t:lowercase,msg:fern,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n\
SecRule REQUEST_METHOD \"@streq GET\" \"id:255413,phase:1,pass,log,msg:lily,tag:garden\"\n\
SecRuleRemoveByTag garden\n",
        )
        .unwrap()
        .with_phase_observer(host.clone())
        .with_debug_observation_level(DebugObservationLevel::RuleProcessing);
    for (uri, matched) in [
        (
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum".as_slice(),
            true,
        ),
        (b"/grove?pear=fig".as_slice(), false),
        (
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum".as_slice(),
            true,
        ),
    ] {
        host.0.lock().unwrap().clear();
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        let id = tx.observer_transaction_id();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let mut expected = vec![Event::Skip(1, 255411)];
        if matched {
            expected.push(Event::Rule(1, 255412, true));
        }
        expected.push(Event::Evaluation(1, 255412, matched));
        if matched {
            expected.push(Event::Delivery(1, 255412, 0));
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some("ARGS_NAMES:nashi=nashi")
            );
        } else {
            expected.push(Event::Rule(1, 255412, false));
        }
        expected.push(Event::Skip(1, 255413));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), usize::from(matched));
        assert_eq!(tx.retained_messages().len(), usize::from(matched));
        assert_eq!(
            *host.0.lock().unwrap(),
            expected
                .into_iter()
                .map(|event| (id, event))
                .collect::<Vec<_>>()
        );
    }
}
