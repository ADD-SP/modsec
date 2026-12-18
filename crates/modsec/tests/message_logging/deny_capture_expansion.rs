use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, Request};
use std::sync::{Arc, Mutex};

type DeliveredMessages = Vec<(u64, Option<String>)>;

#[derive(Clone, Debug, Default)]
struct Host(Arc<Mutex<DeliveredMessages>>);
impl Observer for Host {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.rule_id, event.message.logdata.clone()));
    }
}

#[test]
fn capture_expansion_precedes_deny_and_preserves_later_reads() {
    for action in ["deny,status:409", "pass"] {
        let source =
            include_str!("../../../../verification/gaps/DENY-CAPTURE-EXPANSION-001/case.conf")
                .replace("deny,status:409", action);
        let host = Host::default();
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(host.clone());
        for method in ["Fern", "Moss", "Fern"] {
            host.0.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/garden"));
            let outcome = tx.process_request_headers().unwrap();
            let denied = action.starts_with("deny") && method == "Fern";
            assert_eq!(
                outcome,
                if denied {
                    Outcome::Deny {
                        status: 409,
                        rule_id: 268702,
                    }
                } else {
                    Outcome::Continue
                }
            );
            tx.process_logging().unwrap();
            let rows: Vec<_> = tx
                .messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref(), m.logdata.as_deref()))
                .collect();
            let mut expected = vec![(268701, Some("before"), Some("one=[clover]"))];
            if method == "Fern" {
                expected.push((268702, Some("match=[Fern]"), Some("one=[Fern]")));
            }
            let capture = if method == "Fern" {
                "one=[Fern]"
            } else {
                "one=[clover]"
            };
            if !denied {
                expected.push((268703, Some("after"), Some(capture)));
            }
            expected.push((268705, Some("final"), Some(capture)));
            println!("{action}|{method}|{rows:?}");
            assert_eq!(rows, expected);
            let callback = host.0.lock().unwrap();
            let expected_callback: Vec<_> = expected
                .iter()
                .filter(|(id, _, _)| !(denied && *id == 268702))
                .map(|(id, _, data)| (*id, data.map(str::to_owned)))
                .collect();
            assert_eq!(*callback, expected_callback);
            let retained: Vec<_> = tx
                .retained_messages()
                .iter()
                .map(|m| (m.rule_id, m.logdata.clone()))
                .collect();
            let expected_retained: Vec<_> = expected
                .iter()
                .map(|(id, _, data)| (*id, data.map(str::to_owned)))
                .collect();
            assert_eq!(retained, expected_retained);
            let visibility: Vec<_> = tx
                .message_visibility()
                .map(|(m, v)| (m.rule_id, v.server_log))
                .collect();
            assert_eq!(
                visibility,
                expected
                    .iter()
                    .map(|(id, _, _)| (*id, !(denied && *id == 268702)))
                    .collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn missing_prior_capture_and_capture_disabled_keep_distinct_expansions() {
    for (edit, capture) in [("unseeded", "Fern"), ("disabled", "clover")] {
        let mut source =
            include_str!("../../../../verification/gaps/DENY-CAPTURE-EXPANSION-001/case.conf")
                .to_owned();
        if edit == "unseeded" {
            source = source.replace(",setvar:TX.1=clover", "");
        } else {
            source = source.replace(",capture", "");
        }
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("Fern"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 409,
                rule_id: 268702
            }
        );
        tx.process_logging().unwrap();
        let rows: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| (m.message.clone(), m.logdata.clone()))
            .collect();
        println!("{edit}|{rows:?}");
        assert_eq!(
            rows[0].1.as_deref(),
            Some(if edit == "unseeded" {
                "one=[]"
            } else {
                "one=[clover]"
            })
        );
        assert_eq!(
            rows[1],
            (
                Some(format!("match=[{capture}]")),
                Some(format!("one=[{capture}]"))
            )
        );
        assert_eq!(
            rows[2].1.as_deref(),
            Some(format!("one=[{capture}]").as_str())
        );
    }
}

#[test]
fn capture_assignment_remains_visible_to_later_phase() {
    let source = include_str!("../../../../verification/gaps/DENY-CAPTURE-EXPANSION-001/case.conf")
        .replace(",capture", ",capture,setvar:TX.saved=%{TX.1}")
        .replace(
            "msg:final,logdata:'one=[%{TX.1}]'",
            "msg:final,logdata:'saved=[%{TX.saved}]'",
        );
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::new("Fern"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 268702
        }
    );
    tx.process_logging().unwrap();
    assert_eq!(
        tx.messages().last().unwrap().logdata.as_deref(),
        Some("saved=[Fern]")
    );
}

#[test]
fn invalid_capture_expression_is_a_load_error() {
    let source = include_str!("../../../../verification/gaps/DENY-CAPTURE-EXPANSION-001/case.conf")
        .replace("^(Fern)$", "(");
    assert!(Engine.load(&source).is_err());
}
