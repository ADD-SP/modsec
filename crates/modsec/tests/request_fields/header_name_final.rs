use modsec::{Engine, Header, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Delivery(Arc<Mutex<Vec<(String, String)>>>);
impl Observer for Delivery {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push((
            event.message.message.clone().unwrap_or_default(),
            event.message.logdata.clone().unwrap_or_default(),
        ));
    }
}

const INPUTS: &str = include_str!("../../../../verification/header-name-final/inputs.tsv");
const CASES: &[(&str, &str, &str)] = &[
    (
        "final",
        include_str!("../../../../verification/header-name-final/final.conf"),
        include_str!("../../../../verification/header-name-final/final.native"),
    ),
    (
        "replay",
        include_str!("../../../../verification/header-name-final/replay.conf"),
        include_str!("../../../../verification/header-name-final/replay.native"),
    ),
];
#[test]
fn full_dictionary_projection_preserves_final_pairs_and_replay() {
    for &(name, source, expected) in CASES {
        let delivery = Delivery::default();
        let rules = Engine
            .load(source)
            .unwrap()
            .with_phase_observer(delivery.clone());
        let snapshots: Vec<_> = expected.split("T|").skip(1).collect();
        assert_eq!(snapshots.len(), INPUTS.lines().count());
        for (index, row) in INPUTS.lines().enumerate() {
            delivery.0.lock().unwrap().clear();
            let headers: Vec<_> = row
                .split('\t')
                .filter_map(|field| field.split_once(':'))
                .map(|(name, value)| Header {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                })
                .collect();
            let mut tx = rules.transaction(
                Request::with_uri(b"POST", b"/greenhouse")
                    .with_request_body(b"")
                    .with_headers(&headers)
                    .with_response_headers(&headers),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            let observed = |prefix| {
                snapshots[index]
                    .lines()
                    .filter_map(|line| line.strip_prefix(prefix))
                    .map(|line| {
                        let (message, data) = line.split_once('|').unwrap();
                        (message.to_string(), data.to_string())
                    })
                    .collect::<Vec<_>>()
            };
            let retained: Vec<_> = tx
                .messages()
                .iter()
                .map(|message| {
                    (
                        message.message.clone().unwrap_or_default(),
                        message.logdata.clone().unwrap_or_default(),
                    )
                })
                .collect();
            assert_eq!(retained, observed("R|"), "{name} row {index}");
            assert_eq!(
                *delivery.0.lock().unwrap(),
                observed("D|"),
                "{name} row {index}"
            );
            let fields: Vec<_> = retained.last().unwrap().1.split(';').collect();
            let keys = if name == "final" {
                vec!["1", "2"]
            } else {
                vec!["petals", "read", "1", "2"]
            };
            let mut values = fields[..fields.len() - 1].to_vec();
            values.extend(fields.last().unwrap().split('/'));
            let fields = values;
            for (key, expected) in keys.iter().zip(fields) {
                assert_eq!(
                    tx.tx_get(key).unwrap().unwrap_or_default(),
                    expected.as_bytes(),
                    "{name} row {index} TX:{key}"
                );
            }
        }
    }
}

#[test]
fn invalid_capture_operator_is_a_load_error() {
    assert!(
        Engine
            .load(
                r#"SecRule REQUEST_HEADERS_NAMES:/^[fm]/ "@rx [" "id:259899,phase:1,pass,capture""#
            )
            .is_err()
    );
}
