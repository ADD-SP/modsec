use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

const SOURCE: &str = include_str!("../../../../verification/ordinary-host-observation/fruit.conf");
type Delivery = (u64, u8, u64, usize, Option<String>);

#[derive(Debug, Default, Clone)]
struct Host(Arc<Mutex<Vec<Delivery>>>);
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.occurrence,
            event.message.message.clone(),
        ));
    }
}

#[test]
fn callback_and_retained_streams_preserve_rule_phase_and_transaction_association() {
    let host = Host::default();
    let rules = Engine
        .load(SOURCE)
        .unwrap()
        .with_phase_observer(host.clone());
    let mut previous_id = None;
    for method in ["GET", "POST", "GET"] {
        host.0.lock().unwrap().clear();
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/apple"));
        let mut expected = Vec::new();
        for phase in [1, 2, 5] {
            let outcome = match phase {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                _ => tx.process_logging(),
            };
            assert_eq!(outcome.unwrap(), Outcome::Continue);
            if method == "GET" {
                expected.push((
                    match phase {
                        1 => 248601,
                        2 => 248603,
                        _ => 248605,
                    },
                    phase,
                ));
            }
            let deliveries = host.0.lock().unwrap();
            assert_eq!(deliveries.len(), expected.len());
            assert_eq!(tx.messages().len(), expected.len());
            assert_eq!(tx.retained_messages().len(), expected.len());
            for (index, ((id, phase), delivery)) in
                expected.iter().zip(deliveries.iter()).enumerate()
            {
                assert_eq!((delivery.2, delivery.1, delivery.3), (*id, *phase, index));
                assert_eq!(delivery.4.as_deref(), Some("apple"));
                let context = &tx.message_contexts()[index];
                assert_eq!(
                    (context.transaction_id, context.phase),
                    (delivery.0, *phase)
                );
                assert_eq!(tx.messages()[index].rule_id, *id);
                assert_eq!(tx.retained_messages()[index], tx.messages()[index]);
            }
        }
        // Repeating finalization must not emit another callback or append records.
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        let deliveries = host.0.lock().unwrap();
        assert_eq!(deliveries.len(), expected.len());
        if let Some(first) = deliveries.first() {
            assert_ne!(previous_id, Some(first.0));
            previous_id = Some(first.0);
            assert!(deliveries.iter().all(|entry| entry.0 == first.0));
        }
    }
}

#[test]
fn matched_nolog_rules_produce_neither_host_warnings_nor_retained_messages() {
    let host = Host::default();
    let source = SOURCE.replace(",log,", ",nolog,");
    let rules = Engine
        .load(&source)
        .unwrap()
        .with_phase_observer(host.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert!(host.0.lock().unwrap().is_empty());
    assert!(tx.messages().is_empty());
    assert!(tx.retained_messages().is_empty());
}

#[test]
fn malformed_observation_rule_is_rejected_before_transaction_creation() {
    assert!(Engine.load(&SOURCE.replace("phase:1", "phase:6")).is_err());
}

mod explicit_post {
    use super::*;

    #[test]
    fn single_explicit_post_message_distinguishes_delivery_from_legacy_retention() {
        for phase in [1, 2] {
            for (actions, delivered) in [
                ("log", true),
                ("log,noauditlog", false),
                ("noauditlog,log", true),
            ] {
                let source = format!(
                    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:315210,phase:{phase},pass,{actions},msg:'ordinary basket',logdata:'papaya'\"\n"
                );
                let host = Host::default();
                let rules = Engine
                    .load(&source)
                    .unwrap()
                    .with_phase_observer(host.clone());
                for method in ["GET", "POST", "GET"] {
                    host.0.lock().unwrap().clear();
                    let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
                    for current in [1, 2] {
                        let outcome = if current == 1 {
                            tx.process_request_headers()
                        } else {
                            tx.process_request_body()
                        };
                        assert_eq!(outcome.unwrap(), Outcome::Continue);
                        let matched = method == "POST" && current >= phase;
                        assert_eq!(tx.messages().len(), usize::from(matched));
                        assert_eq!(
                            tx.retained_messages().len(),
                            usize::from(matched && delivered)
                        );
                        let callbacks = host.0.lock().unwrap();
                        assert_eq!(
                            callbacks.len(),
                            usize::from(matched && delivered),
                            "{phase} {actions} {method} {current}"
                        );
                        if matched {
                            let message = &tx.messages()[0];
                            assert_eq!(message.rule_id, 315210);
                            assert_eq!(message.message.as_deref(), Some("ordinary basket"));
                            assert_eq!(message.logdata.as_deref(), Some("papaya"));
                        }
                        if let Some(callback) = callbacks.first() {
                            assert_eq!((callback.1, callback.2, callback.3), (phase, 315210, 0));
                        }
                    }
                }
            }
        }
    }
}

mod combined_labels {
    use super::*;

    #[test]
    fn ordered_labels_deliver_independently_of_the_legacy_log_view() {
        for phase in [1, 2] {
            for (labels, delivered, legacy) in [
                ("nolog,auditlog", true, false),
                ("auditlog,nolog", false, false),
                ("nolog", false, false),
                ("log", true, true),
                ("log,noauditlog", false, true),
                ("noauditlog,log", true, true),
            ] {
                for fields in ["", ",msg:'ordinary basket',logdata:'papaya'"] {
                    let source = format!(
                        "SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:753171,phase:{phase},pass,{labels}{fields}\"\n"
                    );
                    let host = Host::default();
                    let rules = Engine
                        .load(&source)
                        .unwrap()
                        .with_phase_observer(host.clone());
                    for method in ["GET", "OPTIONS", "OPTIONS", "GET"] {
                        host.0.lock().unwrap().clear();
                        let mut tx = rules.transaction(Request::new(method));
                        for current in [1, 2] {
                            let result = if current == 1 {
                                tx.process_request_headers()
                            } else {
                                tx.process_request_body()
                            };
                            assert_eq!(result.unwrap(), Outcome::Continue);
                            let matched = method == "OPTIONS" && current >= phase;
                            assert_eq!(tx.messages().len(), usize::from(matched && legacy));
                            assert_eq!(
                                tx.retained_messages().len(),
                                usize::from(matched && delivered)
                            );
                            let callbacks = host.0.lock().unwrap();
                            assert_eq!(
                                callbacks.len(),
                                usize::from(matched && delivered),
                                "{phase} {labels} {fields} {method}"
                            );
                            if let Some(callback) = callbacks.first() {
                                assert_eq!(
                                    (callback.1, callback.2, callback.3),
                                    (phase, 753171, 0)
                                );
                                let retained = &tx.retained_messages()[0];
                                assert_eq!(retained.rule_id, callback.2);
                                assert_eq!(retained.message, callback.4);
                                assert_eq!(
                                    retained.message.as_deref(),
                                    if fields.is_empty() {
                                        None
                                    } else {
                                        Some("ordinary basket")
                                    }
                                );
                                assert_eq!(
                                    retained.logdata.as_deref(),
                                    if fields.is_empty() {
                                        None
                                    } else {
                                        Some("papaya")
                                    }
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn label_arguments_remain_errors() {
        for label in ["nolog:fruit", "auditlog:fruit"] {
            assert!(Engine.load(&format!(
                "SecRuleEngine On\nSecAuditEngine Off\nSecRule REQUEST_METHOD \"@streq OPTIONS\" \"id:753171,phase:1,pass,{label}\""
            )).is_err());
        }
    }
}
