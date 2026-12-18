use modsec::{Engine, MatchReason, Observer, Outcome, PhaseEvent, Request, RuleMessageDecision};
use std::sync::{Arc, Mutex};

type Record = (u64, usize, u64, RuleMessageDecision, Option<u16>);
#[derive(Debug, Default, Clone)]
struct Trace {
    messages: Arc<Mutex<Vec<Record>>>,
    deliveries: Arc<Mutex<Vec<Option<MatchReason>>>>,
}
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: modsec::MessageObservation<'_>) {
        self.messages.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.rule_id,
            event.decision,
            event.status,
        ));
    }
    fn on_log_delivery_with_match_reason<'a>(
        &self,
        _: modsec::LogDeliveryObservation<'a>,
        _: modsec::MessageByteMetadata<'a>,
        reason: Option<&'a MatchReason>,
    ) {
        self.deliveries.lock().unwrap().push(reason.cloned());
    }
}
fn reference(reason: &MatchReason) -> String {
    match reason {
        MatchReason::ArgumentSubstring(facts) => facts.reference(),
        MatchReason::ArgumentSubstringMultiple { candidates } => {
            candidates.iter().map(|facts| facts.reference()).collect()
        }
        _ => panic!("unexpected reason"),
    }
}

#[test]
fn immediate_deny_keeps_query_reason_without_warning_delivery() {
    for row in include_str!(
        "../../../../verification/gaps/argument-substring-reference/immediate-deny/cases.tsv"
    )
    .lines()
    {
        let columns: Vec<_> = row.split('\t').collect();
        let [label, target, action, uri, expected] = columns.as_slice() else {
            panic!("invalid fixture")
        };
        let trace = Trace::default();
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains guava\" \"id:266601,phase:1,{action},log,t:none,msg:'garden label',logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}'\"\n")).unwrap().with_phase_observer(trace.clone());
        for _ in 0..2 {
            trace.messages.lock().unwrap().clear();
            trace.deliveries.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            let matched = *expected != "-";
            let denied = matched && action.starts_with("deny");
            let outcome = if denied {
                Outcome::Deny {
                    status: 409,
                    rule_id: 266601,
                }
            } else {
                Outcome::Continue
            };
            assert_eq!(tx.process_request_headers().unwrap(), outcome, "{label}");
            assert_eq!(tx.messages().len(), usize::from(matched));
            if matched {
                let reason = tx
                    .message_match_reason(0)
                    .unwrap_or_else(|| panic!("missing reason: {label}"));
                assert_eq!(reference(reason), *expected, "{label}");
                assert_eq!(
                    tx.messages()[0].logdata.as_deref(),
                    Some(if *label == "deny-multiple" {
                        "ARGS:fruit=guava"
                    } else {
                        "ARGS:fruit=ripeguava"
                    })
                );
                let context = &tx.message_contexts()[0];
                assert_eq!(context.phase, 1);
                assert_eq!(
                    *trace.messages.lock().unwrap(),
                    if denied {
                        Vec::new()
                    } else {
                        vec![(
                            context.transaction_id,
                            0,
                            266601,
                            RuleMessageDecision::Ordinary,
                            None,
                        )]
                    }
                );
                assert_eq!(tx.retained_messages().len(), 1);
                assert_eq!(tx.retained_messages()[0].rule_id, 266601);
                let (retained, visibility) = tx.message_visibility().next().unwrap();
                assert_eq!(retained.rule_id, 266601);
                assert_eq!(visibility.server_log, !denied);
                assert!(visibility.audit_retained);
                assert_eq!(
                    context.decision,
                    if denied {
                        RuleMessageDecision::Deny
                    } else {
                        RuleMessageDecision::Ordinary
                    }
                );
                let deliveries = trace.deliveries.lock().unwrap();
                assert_eq!(deliveries.len(), usize::from(!denied));
                if !denied {
                    assert_eq!(deliveries[0].as_ref(), Some(reason));
                }
            } else {
                assert!(trace.messages.lock().unwrap().is_empty());
                assert!(trace.deliveries.lock().unwrap().is_empty());
            }
            assert_eq!(tx.message_match_reason(usize::from(matched)), None);
            // Repeated phase and logging cannot duplicate or erase retained facts.
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            tx.process_logging().unwrap();
            assert_eq!(tx.messages().len(), usize::from(matched));
            if matched {
                assert_eq!(reference(tx.message_match_reason(0).unwrap()), *expected);
            }
            println!(
                "CASE={label} REF={:?} OUTCOME={outcome:?} MESSAGES={} WARNINGS={}",
                tx.message_match_reason(0).map(reference),
                tx.messages().len(),
                trace.deliveries.lock().unwrap().len()
            );
        }
    }
}

#[test]
fn immediate_deny_preserves_prior_occurrences_and_stops_following_rules() {
    let trace = Trace::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS:leaf \"@contains mint\" \"id:266600,phase:1,pass,log,t:none\"\n",
        "SecRule ARGS:FrUiT \"@contains guava\" \"id:266601,phase:1,deny,status:409,log,t:none\"\n",
        "SecRule ARGS:tail \"@contains sage\" \"id:266602,phase:1,pass,log,t:none\"\n",
    )).unwrap().with_phase_observer(trace.clone());
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/garden?leaf=mint&fruit=guava&tail=sage",
    ));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 266601
        }
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [266600, 266601]
    );
    let references: Vec<_> = (0..2)
        .map(|i| reference(tx.message_match_reason(i).unwrap()))
        .collect();
    assert_eq!(references, ["o0,4v17,4", "o0,5v28,5"]);
    let messages = trace.messages.lock().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].0, tx.message_contexts()[0].transaction_id);
    assert_eq!(messages[0].1, 0);
    assert_eq!(messages[0].2, 266600);
    assert_eq!(
        tx.retained_messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [266600, 266601]
    );
    assert_eq!(
        tx.message_visibility()
            .map(|(m, v)| (m.rule_id, v.server_log))
            .collect::<Vec<_>>(),
        [(266600, true), (266601, false)]
    );
    assert_eq!(tx.message_contexts()[1].decision, RuleMessageDecision::Deny);
    assert_eq!(trace.deliveries.lock().unwrap().len(), 1);
    assert_eq!(
        reference(trace.deliveries.lock().unwrap()[0].as_ref().unwrap()),
        references[0]
    );
}

#[test]
fn immediate_deny_does_not_invent_unsupported_or_failed_query_origins() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS:FrUiT \"@contains guava\" \"id:266601,phase:1,deny,status:409,log,t:none\"\n").unwrap();
    let mut encoded = rules.transaction(Request::with_uri(b"GET", b"/garden?fruit=gu%61va"));
    assert_eq!(
        encoded.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 266601
        }
    );
    assert_eq!(encoded.messages().len(), 1);
    assert_eq!(encoded.message_match_reason(0), None);
    let huge = format!("/garden?fruit={}", "g".repeat(1_048_577));
    let mut failed = rules.transaction(Request::with_uri(b"GET", huge.as_bytes()));
    assert!(failed.process_request_headers().is_err());
    assert!(failed.messages().is_empty());
    assert_eq!(failed.message_match_reason(0), None);
}
