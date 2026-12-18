use modsec::{
    Engine, Header, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Sink(Arc<Mutex<Vec<(u64, usize, RuleMessage)>>>);
impl Observer for Sink {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        assert_eq!(event.phase, 1);
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.clone(),
        ));
    }
}

#[test]
fn changed_rounds_keep_order_state_metadata_and_delivery_association() {
    let source =
        include_str!("../../../../verification/ordinary-message-rounds/inputs/changed.conf");
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b" APPLE ",
        },
        Header {
            name: b"X-Fruit",
            value: b" PEAR ",
        },
    ];
    for observed in [false, true] {
        let sink = Sink::default();
        let rules = Engine.load(source).unwrap();
        let rules = if observed {
            rules.with_phase_observer(sink.clone())
        } else {
            rules
        };
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("score").unwrap(), Some(&b"6"[..]));
            let values = [" PEAR ", "PEAR", "pear", " APPLE ", "APPLE", "apple"];
            assert_eq!(tx.messages().len(), values.len());
            assert_eq!(tx.retained_messages(), tx.messages());
            for (index, (message, value)) in tx.messages().iter().zip(values).enumerate() {
                assert_eq!(message.rule_id, 281901);
                assert_eq!(
                    message.message.as_deref(),
                    Some(format!("fruit {value}").as_str())
                );
                assert_eq!(
                    message.logdata.as_deref(),
                    Some(
                        format!("seen REQUEST_HEADERS:X-Fruit {value} score {}", index + 1)
                            .as_str()
                    )
                );
                assert_eq!(tx.message_contexts()[index].phase, 1);
            }
            let deliveries = sink.0.lock().unwrap().drain(..).collect::<Vec<_>>();
            assert_eq!(deliveries.len(), if observed { values.len() } else { 0 });
            for (index, (id, occurrence, message)) in deliveries.into_iter().enumerate() {
                assert_eq!(occurrence, index);
                assert_eq!(id, tx.message_contexts()[index].transaction_id);
                assert_eq!(message, tx.messages()[index]);
            }
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 6);
        }
    }
}

#[test]
fn equal_physical_candidates_and_empty_values_remain_independent() {
    let source = "SecRule REQUEST_HEADERS:X-Fruit \"@unconditionalMatch\" \"id:281902,phase:1,pass,log,multiMatch,t:none,msg:'%{MATCHED_VAR}',setvar:tx.score=+1\"";
    for value in [&b"apple"[..], &b""[..]] {
        let headers = [
            Header {
                name: b"X-Fruit",
                value,
            },
            Header {
                name: b"X-Fruit",
                value,
            },
        ];
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(tx.tx_get("score").unwrap(), Some(&b"2"[..]));
        assert!(
            tx.messages()
                .iter()
                .all(|m| m.message.as_deref().unwrap().as_bytes() == value)
        );
        let mut missing = rules.transaction(Request::new("GET"));
        missing.process_request_headers().unwrap();
        assert!(missing.retained_messages().is_empty());
        assert_eq!(missing.tx_get("score").unwrap(), None);
    }
}

#[test]
fn only_successful_rounds_emit_and_invalid_transformation_stays_an_error() {
    let rules = Engine.load("SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:281903,phase:1,pass,log,multiMatch,t:none,t:trim,t:lowercase,msg:'%{MATCHED_VAR}',setvar:tx.score=+1\"").unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b" APPLE ",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("apple"));
    assert_eq!(tx.tx_get("score").unwrap(), Some(&b"1"[..]));
    assert!(Engine.load("SecRule REQUEST_HEADERS:X-Fruit \"@unconditionalMatch\" \"id:281904,pass,multiMatch,t:unknownFruit\"").is_err());
}

#[test]
fn revisiting_bytes_is_a_new_round_and_final_log_flags_do_not_remove_deliveries() {
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b" APPLE ",
        },
        Header {
            name: b"X-Fruit",
            value: b" PEAR ",
        },
    ];
    let revisit =
        include_str!("../../../../verification/ordinary-message-rounds/inputs/revisit.conf");
    let rules = Engine.load(revisit).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.retained_messages().len(), 8);
    for (message, value) in tx.retained_messages().iter().zip([
        " PEAR ", " pear ", " PEAR ", " pear ", " APPLE ", " apple ", " APPLE ", " apple ",
    ]) {
        assert_eq!(
            message.message.as_deref(),
            Some(format!("fruit {value}").as_str())
        );
    }
    assert_eq!(tx.tx_get("score").unwrap(), Some(&b"8"[..]));
    for (source, expected_score) in [
        (
            include_str!("../../../../verification/ordinary-message-rounds/inputs/miss.conf"),
            None,
        ),
        (
            include_str!("../../../../verification/ordinary-message-rounds/inputs/disabled.conf"),
            Some(&b"6"[..]),
        ),
    ] {
        let sink = Sink::default();
        let rules = Engine
            .load(source)
            .unwrap()
            .with_phase_observer(sink.clone());
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
        let expected_deliveries = if expected_score.is_some() { 6 } else { 0 };
        assert_eq!(tx.retained_messages().len(), expected_deliveries);
        assert_eq!(sink.0.lock().unwrap().len(), expected_deliveries);
        assert_eq!(tx.tx_get("score").unwrap(), expected_score);
    }
}

#[test]
fn captures_are_available_in_each_successful_round_message() {
    let rules = Engine.load("SecRule REQUEST_HEADERS:X-Fruit \"@rx (.+)\" \"id:281908,phase:1,pass,log,multiMatch,t:none,t:trim,t:lowercase,capture,msg:'%{TX.1}'\"").unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b" APPLE ",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        [Some(" APPLE "), Some("APPLE"), Some("apple")]
    );
}
