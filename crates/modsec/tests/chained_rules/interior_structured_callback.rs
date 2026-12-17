use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Deliveries(Arc<Mutex<Vec<(u64, usize, RuleMessage)>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        assert_eq!(event.rule_id, event.message.rule_id);
        assert_eq!(event.phase, 1);
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.clone(),
        ));
    }
}

fn compare(source: &str, reference: &str, method: &[u8], path: &str, with_observer: bool) {
    let sink = Deliveries::default();
    let rules = Engine.load(source).unwrap();
    let rules = if with_observer {
        rules.with_phase_observer(sink.clone())
    } else {
        rules
    };
    let mut actual = String::new();
    for block in reference.split(path).skip(1) {
        let uri = format!(
            "{path}{}",
            block
                .lines()
                .next()
                .unwrap()
                .strip_suffix(" result=1")
                .unwrap()
        );
        let mut tx = rules.transaction(Request::with_uri(method, uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        for (transaction_id, occurrence, message) in sink.0.lock().unwrap().drain(..) {
            assert_eq!(&message, &tx.messages()[occurrence]);
            assert_eq!(
                transaction_id,
                tx.message_contexts()[occurrence].transaction_id
            );
            assert_eq!(tx.message_contexts()[occurrence].phase, 1);
            actual.push_str(&format!(
                "callback|{}|{}|{}\n",
                message.rule_id,
                message.message.as_deref().unwrap_or_default(),
                message.logdata.as_deref().unwrap_or_default()
            ));
        }
        actual.push_str(&format!("{uri} result=1\n"));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        actual.push_str("later=1,1,1,1 intervention=0\n");
        assert_eq!(tx.retained_messages(), tx.messages());
        for message in tx.messages() {
            actual.push_str(&format!(
                "{}|{}|{}\n",
                message.rule_id,
                message.message.as_deref().unwrap_or_default(),
                message.logdata.as_deref().unwrap_or_default()
            ));
        }
    }
    println!("{actual}");
    assert_eq!(actual, reference);
}

#[test]
fn ordinary_query_rounds_deliver_empty_starter_owned_records() {
    let source =
        include_str!("../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/query.conf");
    compare(
        source,
        include_str!(
            "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/fruit-structured.out"
        ),
        b"GET",
        "/fruit?",
        true,
    );
    compare(
        source,
        include_str!(
            "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/fruit-none.out"
        ),
        b"GET",
        "/fruit?",
        false,
    );
}

#[test]
fn single_identity_round_keeps_delivery_before_later_gate() {
    let source = include_str!(
        "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/minimized.conf"
    );
    compare(
        source,
        include_str!(
            "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/minimized-structured.out"
        ),
        b"GET",
        "/fruit?",
        true,
    );
    compare(
        source,
        include_str!(
            "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/minimized-none.out"
        ),
        b"GET",
        "/fruit?",
        false,
    );
}

#[test]
fn published_salak_fixture_preserves_all_native_records_in_both_modes() {
    let source = include_str!(
        "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/published.conf"
    );
    compare(
        source,
        include_str!(
            "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/published-structured.out"
        ),
        b"Salak",
        "/grove?",
        true,
    );
    compare(
        source,
        include_str!(
            "../../../../verification/gaps/INTERIOR-STRUCTURED-CALLBACK-2541/published-none.out"
        ),
        b"Salak",
        "/grove?",
        false,
    );
}
