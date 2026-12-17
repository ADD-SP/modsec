//! Harmless public-API comparison with unmodified ModSecurity 3.0.17.
use modsec::{Engine, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request, RuleMessage};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Deliveries(Arc<Mutex<Vec<(u64, usize, RuleMessage)>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        assert_eq!(event.phase, 1);
        assert_eq!(event.rule_id, event.message.rule_id);
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.occurrence,
            event.message.clone(),
        ));
    }
}
fn row(kind: &str, message: &RuleMessage) -> String {
    format!(
        "{kind}|{}|{}|{}\n",
        message.rule_id,
        message.message.as_deref().unwrap_or_default(),
        message.logdata.as_deref().unwrap_or_default()
    )
}
fn observe(source: &str, observe: bool) -> String {
    let sink = Deliveries::default();
    let rules = Engine.load(source).unwrap();
    let rules = if observe {
        rules.with_phase_observer(sink.clone())
    } else {
        rules
    };
    let mut output = String::new();
    let mut previous_id = None;
    for uri in [
        "/garden?bloom=Azalea&bed=Moss",
        "/garden?bloom=azalea&bed=Moss",
        "/garden?bloom=Fern&bed=Moss",
        "/garden?bloom=Azalea&bed=Moss",
    ] {
        output.push_str(&format!("transaction|{uri}\n"));
        let mut tx = rules.transaction(Request::with_uri(b"Prune", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        for (id, occurrence, message) in sink.0.lock().unwrap().drain(..) {
            assert_ne!(Some(id), previous_id);
            assert_eq!(&message, &tx.messages()[occurrence]);
            assert_eq!(id, tx.message_contexts()[occurrence].transaction_id);
            assert_eq!(tx.message_contexts()[occurrence].phase, 1);
            output.push_str(&row("delivery", &message));
        }
        let echo = tx.retained_messages().last().unwrap();
        assert_eq!(echo.rule_id, 255620);
        assert_eq!(
            tx.tx_get("rounds").unwrap().unwrap_or_default(),
            echo.logdata.as_deref().unwrap_or_default().as_bytes()
        );
        previous_id = tx
            .message_contexts()
            .first()
            .map(|context| context.transaction_id);
        output.push_str("phases|1|1|1|1|1|0\n");
        assert_eq!(tx.retained_messages(), tx.messages());
        for message in tx.retained_messages() {
            output.push_str(&row("retained", message));
        }
    }
    println!("{output}");
    output
}
macro_rules! fixture {
    ($name:ident, $file:literal) => {
        #[test]
        fn $name() {
            let source = include_str!(concat!(
                "../../../../verification/gaps/TERMINAL-QUERY-ROUNDS-2559/",
                $file,
                ".conf"
            ));
            let delivered = observe(source, true);
            let retained = observe(source, false);
            assert_eq!(
                delivered,
                include_str!(concat!(
                    "../../../../verification/gaps/TERMINAL-QUERY-ROUNDS-2559/",
                    $file,
                    ".native-observer.out"
                ))
            );
            assert_eq!(
                retained,
                include_str!(concat!(
                    "../../../../verification/gaps/TERMINAL-QUERY-ROUNDS-2559/",
                    $file,
                    ".native-none.out"
                ))
            );
        }
    };
}
fixture!(changed_terminal_rounds, "public-case2");
fixture!(identity_terminal_round, "identity");
fixture!(no_transform_terminal_round, "no-transform");
fixture!(without_multimatch_control, "no-multimatch");
fixture!(interior_rounds_preserved, "interior");
