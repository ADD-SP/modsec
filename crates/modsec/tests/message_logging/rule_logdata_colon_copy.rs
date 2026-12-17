use modsec::{Engine, Observer, Outcome, Request, RuleEvent, RuleObservation};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Events(Arc<Mutex<Vec<(u64, u8, RuleEvent)>>>);
impl Observer for Events {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_rule_context(&self, event: RuleObservation) {
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.phase, event.rule));
    }
}

const RULES: &str =
    include_str!("../../../../verification/gaps/T-1763/fixtures/exact-public-colon.conf");

#[test]
fn exact_public_kumquat_colon_rule_copy_matches_retention_and_observer() {
    let events = Events::default();
    let rules = Engine
        .load(RULES)
        .unwrap()
        .with_phase_observer(events.clone());
    for (method, fruit, hit) in [
        ("PATCH", Some("kumquat"), true),
        ("PATCH", Some("medlar"), false),
        ("PATCH", None, false),
        ("GET", Some("kumquat"), true),
    ] {
        let mut headers = vec![modsec::Header {
            name: b"Host",
            value: b"orchard.local",
        }];
        if let Some(fruit) = fruit {
            headers.push(modsec::Header {
                name: b"X-Fruit",
                value: fruit.as_bytes(),
            });
        }
        let mut tx = rules
            .transaction(Request::with_uri(method.as_bytes(), b"/orchard").with_headers(&headers));
        let id = tx.observer_transaction_id();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("copy").unwrap().is_some(), hit);
        assert_eq!(tx.tx_get("copy").unwrap(), hit.then_some([].as_slice()));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        let expected: Vec<u64> = if hit {
            vec![917419, 917420, 917421, 917422]
        } else {
            vec![917420, 917421]
        };
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            expected
        );
        if hit {
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some(""));
            assert_eq!(tx.messages()[1].logdata.as_deref(), Some(""));
            assert_eq!(tx.messages()[2].logdata.as_deref(), Some(""));
        }
        let observed = events.0.lock().unwrap();
        let this_tx: Vec<_> = observed
            .iter()
            .filter(|(transaction_id, _, _)| *transaction_id == id)
            .map(|(_, phase, event)| (*phase, *event))
            .collect();
        let observed_matches: Vec<_> = this_tx
            .iter()
            .filter(|(_, event)| event.matched)
            .map(|(_, event)| event.rule_id)
            .collect();
        assert_eq!(observed_matches, expected);
        println!(
            "TX {method} {:?} copy={:?} retained={:?} observer={this_tx:?}",
            fruit,
            tx.tx_get("copy").unwrap(),
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref(), m.logdata.as_deref()))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn colon_copy_handles_missing_empty_surrounded_present_and_action_order() {
    let cases = [
        (
            include_str!("../../../../verification/gaps/T-1763/fixtures/missing-colon.conf"),
            None,
            "",
            Some("plum"),
            Some("rambutan"),
        ),
        (
            include_str!("../../../../verification/gaps/T-1763/fixtures/empty-colon.conf"),
            Some(""),
            "",
            Some("plum"),
            Some("rambutan"),
        ),
        (
            include_str!("../../../../verification/gaps/T-1763/fixtures/present-colon.conf"),
            Some("medlar"),
            "medlar",
            Some("plum"),
            Some("rambutan"),
        ),
        (
            include_str!(
                "../../../../verification/gaps/T-1763/fixtures/surround-missing-colon.conf"
            ),
            None,
            "salaktamarillo",
            Some("plum"),
            Some("rambutan"),
        ),
        (
            include_str!(
                "../../../../verification/gaps/T-1763/fixtures/surround-present-colon.conf"
            ),
            Some("medlar"),
            "salakmedlartamarillo",
            Some("plum"),
            Some("rambutan"),
        ),
        (
            include_str!("../../../../verification/gaps/T-1763/fixtures/ordered-colon.conf"),
            Some("pear"),
            "pear",
            None,
            Some("rambutan"),
        ),
    ];
    for (source, initial_fruit, expected_copy, expected_before, expected_after) in cases {
        let rules = Engine.load(source).unwrap();
        let headers = [modsec::Header {
            name: b"X-Fruit",
            value: b"kumquat",
        }];
        let mut tx =
            rules.transaction(Request::with_uri(b"PATCH", b"/orchard").with_headers(&headers));
        if let Some(fruit) = initial_fruit {
            tx.tx_set("fruit", fruit.as_bytes()).unwrap();
        }
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("copy").unwrap(), Some(expected_copy.as_bytes()));
        assert_eq!(
            tx.tx_get("before").unwrap(),
            expected_before.map(str::as_bytes)
        );
        assert_eq!(
            tx.tx_get("after").unwrap(),
            expected_after.map(str::as_bytes)
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [917400, 917419, 917420, 917421, 917422]
                .into_iter()
                .filter(|id| source.contains("id:917400") || *id != 917400)
                .collect::<Vec<_>>()
        );
        let copy_text = expected_copy;
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| [917419, 917420, 917421].contains(&m.rule_id))
                .map(|m| m.logdata.as_deref())
                .collect::<Vec<_>>(),
            if source.contains("id:917419") {
                vec![Some(copy_text), Some(copy_text), Some(copy_text)]
            } else {
                Vec::new()
            }
        );
        println!(
            "fixture={} copy={:?} before={:?} after={:?} retained={:?}",
            source.lines().nth(1).unwrap_or_default(),
            tx.tx_get("copy").unwrap(),
            tx.tx_get("before").unwrap(),
            tx.tx_get("after").unwrap(),
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref(), m.logdata.as_deref()))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn uppercase_rule_member_remains_a_separate_case_sensitivity_residual() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T-1763/fixtures/case-control-colon.conf"
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"X-Fruit",
        value: b"kumquat",
    }];
    let mut tx = rules.transaction(Request::with_uri(b"PATCH", b"/orchard").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"medlar".as_slice()));
    // Uppercase assignment remains present-empty in native and Rust; it is not
    // the lowercase interpolation fix covered above.
    assert_eq!(tx.tx_get("copy").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("before").unwrap(), Some(b"plum".as_slice()));
    assert_eq!(tx.tx_get("after").unwrap(), Some(b"rambutan".as_slice()));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("medlar"));
}
