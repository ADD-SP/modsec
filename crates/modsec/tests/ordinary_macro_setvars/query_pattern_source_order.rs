//! Complete source dictionaries determine name-pattern candidate order.
use modsec::{Engine, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Messages(Arc<Mutex<Vec<String>>>);
impl Observer for Messages {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "CALL|{}|{}|{}",
            event.message.rule_id,
            event.message.message.as_deref().unwrap_or_default(),
            event.message.logdata.as_deref().unwrap_or_default()
        ));
    }
}

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../verification/query-pattern-source-order/"
);

fn compare(config: &str, uris: &[&str]) {
    let source = std::fs::read_to_string(format!("{ROOT}inputs/{config}.conf")).unwrap();
    let native = std::fs::read_to_string(format!("{ROOT}after/{config}.native.out")).unwrap();
    let delivered = Messages::default();
    let rules = Engine
        .load(&source)
        .unwrap()
        .with_phase_observer(delivered.clone());
    let mut actual = vec!["LOAD|OK".to_owned()];
    for (index, uri) in uris.iter().enumerate() {
        actual.push(format!("TX|{index}|{uri}"));
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        actual.extend(delivered.0.lock().unwrap().drain(..));
        for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
            assert_eq!(context.transaction_id, tx.observer_transaction_id());
            actual.push(format!(
                "KEEP|{}|{}|{}|{}",
                context.phase,
                message.rule_id,
                message.message.as_deref().unwrap_or_default(),
                message.logdata.as_deref().unwrap_or_default()
            ));
        }
        for key in ["count", "last", "walk", "snap"] {
            actual.push(format!(
                "TXREAD|{key}|{}",
                String::from_utf8_lossy(tx.tx_get(key).unwrap().unwrap_or_default())
            ));
        }
        actual.push("IDENTITY|OWNED".to_owned());
    }
    // Compare all deterministic message, TX readback and ownership rows; native
    // operator explanation/reference text is retained in evidence, not normalized.
    let expected: Vec<_> = native
        .lines()
        .filter(|line| {
            ["LOAD|", "TX|", "CALL|", "KEEP|", "TXREAD|", "IDENTITY|"]
                .iter()
                .any(|prefix| line.starts_with(prefix))
        })
        .collect();
    assert_eq!(actual, expected, "{config}");
}

#[test]
fn unrelated_names_and_nonmatching_first_occurrences() {
    compare(
        "minimal",
        &[
            "/f?parcel=amber&reed_a=copper&reed_b=silver",
            "/f?reed_a=copper&reed_b=silver",
            "/f?parcel=&reed_a=copper&reed_b=silver",
            "/f?x=&reed_a=copper&reed_b=silver",
            "/f?reed_b=skip&reed_a=silver&reed_b=copper",
            "/f?reed_a=silver&reed_b=copper",
            "/f?reed_b=&reed_a=silver&reed_b=copper",
        ],
    );
}

#[test]
fn original_and_appended_patterns_keep_effects_and_later_readback() {
    let inputs = std::fs::read_to_string(format!("{ROOT}inputs/uris.txt")).unwrap();
    let uris: Vec<_> = inputs.lines().collect();
    for config in ["none", "literal", "pattern"] {
        compare(config, &uris);
    }
}

#[test]
fn existing_interleaved_tx_residual_stays_fixed() {
    compare(
        "residual",
        &["/grove?fern_a=pear&fern_b=plum&fern_a=pear", "/grove"],
    );
}
