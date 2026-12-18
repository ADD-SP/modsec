use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Deliveries(Arc<Mutex<Vec<RuleMessage>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push(event.message.clone());
    }
}

fn row(channel: &str, message: &RuleMessage) -> String {
    format!(
        "{channel}|{}|{}|{}\n",
        message.rule_id,
        message.message.as_deref().unwrap_or_default(),
        message.logdata.as_deref().unwrap_or_default()
    )
}

// Fresh native public-API transcripts, not historical archive expectations.
fn compare(source: &str, expected: &str, observer: bool) {
    let sink = Deliveries::default();
    let rules = Engine.load(source).unwrap();
    let rules = if observer {
        rules.with_phase_observer(sink.clone())
    } else {
        rules
    };
    let mut actual = String::new();
    let mut count = 0;
    for block in expected.split("transaction|").skip(1) {
        count += 1;
        let uri = block.lines().next().unwrap();
        actual.push_str(&format!("transaction|{uri}\n"));
        let mut tx = rules.transaction(Request::with_uri(b"Prune", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        for message in sink.0.lock().unwrap().drain(..) {
            actual.push_str(&row("delivery", &message));
        }
        actual.push_str("phases|1|1|1|1|1|0\n");
        assert_eq!(tx.messages(), tx.retained_messages());
        for message in tx.retained_messages() {
            actual.push_str(&row("retained", message));
        }
        // The native later rule observes TX through public macro expansion;
        // independently require Rust's host TX view to match that observation.
        let readback = block
            .lines()
            .find_map(|line| line.strip_prefix("retained|267202|readback|"))
            .unwrap();
        for field in readback.split(';') {
            let (key, value) = field.split_once('=').unwrap();
            let key = if key == "capture" { "1" } else { key };
            assert_eq!(
                tx.tx_get(key).unwrap().unwrap_or_default(),
                value.as_bytes(),
                "{uri}: {key}"
            );
        }
    }
    assert_eq!(count, 8, "all transactions must run using the same ruleset");
    assert_eq!(actual, expected);
}

macro_rules! case {
    ($name:ident, $fixture:literal) => {
        #[test]
        fn $name() {
            compare(
                include_str!(concat!(
                    "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/current/",
                    $fixture,
                    ".conf"
                )),
                include_str!(concat!(
                    "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/current/",
                    $fixture,
                    "-none.out"
                )),
                false,
            );
            compare(
                include_str!(concat!(
                    "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/current/",
                    $fixture,
                    ".conf"
                )),
                include_str!(concat!(
                    "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/current/",
                    $fixture,
                    "-observer.out"
                )),
                true,
            );
        }
    };
}
case!(starter_round_isolation, "starter");
case!(interior_round_isolation, "interior");
case!(terminal_round_isolation, "terminal");
case!(interior_adjacent_identity_rounds, "identity");
case!(interior_changed_return_rounds, "return");

#[test]
fn invalid_multimatch_argument_remains_an_error() {
    let source = include_str!(
        "../../../../verification/gaps/CHAIN-QUERY-MULTIMATCH-001/current/interior.conf"
    );
    assert!(
        Engine
            .load(&source.replace("multiMatch,", "multiMatch:orchid,"))
            .is_err()
    );
}
