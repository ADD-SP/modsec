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

const INPUTS: &str = include_str!("../../../../verification/header-garden/inputs.tsv");
const CASES: &[(&str, &str, &str)] = &[
    (
        "REQUEST_HEADERS-bare",
        include_str!("../../../../verification/header-garden/REQUEST_HEADERS-bare.conf"),
        include_str!("../../../../verification/header-garden/before/REQUEST_HEADERS-bare.native"),
    ),
    (
        "REQUEST_HEADERS-literal",
        include_str!("../../../../verification/header-garden/REQUEST_HEADERS-literal.conf"),
        include_str!(
            "../../../../verification/header-garden/before/REQUEST_HEADERS-literal.native"
        ),
    ),
    (
        "REQUEST_HEADERS-pattern",
        include_str!("../../../../verification/header-garden/REQUEST_HEADERS-pattern.conf"),
        include_str!(
            "../../../../verification/header-garden/before/REQUEST_HEADERS-pattern.native"
        ),
    ),
    (
        "REQUEST_HEADERS_NAMES-bare",
        include_str!("../../../../verification/header-garden/REQUEST_HEADERS_NAMES-bare.conf"),
        include_str!(
            "../../../../verification/header-garden/before/REQUEST_HEADERS_NAMES-bare.native"
        ),
    ),
    (
        "REQUEST_HEADERS_NAMES-literal",
        include_str!("../../../../verification/header-garden/REQUEST_HEADERS_NAMES-literal.conf"),
        include_str!(
            "../../../../verification/header-garden/before/REQUEST_HEADERS_NAMES-literal.native"
        ),
    ),
    (
        "REQUEST_HEADERS_NAMES-pattern",
        include_str!("../../../../verification/header-garden/REQUEST_HEADERS_NAMES-pattern.conf"),
        include_str!(
            "../../../../verification/header-garden/before/REQUEST_HEADERS_NAMES-pattern.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-bare",
        include_str!("../../../../verification/header-garden/RESPONSE_HEADERS-bare.conf"),
        include_str!("../../../../verification/header-garden/before/RESPONSE_HEADERS-bare.native"),
    ),
    (
        "RESPONSE_HEADERS-literal",
        include_str!("../../../../verification/header-garden/RESPONSE_HEADERS-literal.conf"),
        include_str!(
            "../../../../verification/header-garden/before/RESPONSE_HEADERS-literal.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-pattern",
        include_str!("../../../../verification/header-garden/RESPONSE_HEADERS-pattern.conf"),
        include_str!(
            "../../../../verification/header-garden/before/RESPONSE_HEADERS-pattern.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-bare",
        include_str!("../../../../verification/header-garden/RESPONSE_HEADERS_NAMES-bare.conf"),
        include_str!(
            "../../../../verification/header-garden/before/RESPONSE_HEADERS_NAMES-bare.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-literal",
        include_str!("../../../../verification/header-garden/RESPONSE_HEADERS_NAMES-literal.conf"),
        include_str!(
            "../../../../verification/header-garden/before/RESPONSE_HEADERS_NAMES-literal.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-pattern",
        include_str!("../../../../verification/header-garden/RESPONSE_HEADERS_NAMES-pattern.conf"),
        include_str!(
            "../../../../verification/header-garden/before/RESPONSE_HEADERS_NAMES-pattern.native"
        ),
    ),
];

#[test]
fn header_effect_spelling_sequence_and_capture_match_public_native_observations() {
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
                Request::with_uri(b"GET", b"/garden")
                    .with_headers(&headers)
                    .with_response_headers(&headers),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            if name.starts_with("RESPONSE") {
                assert_eq!(tx.tx_get("saved").unwrap(), None);
            }
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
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
            assert_eq!(retained, observed("R|"), "{name} row {index}");
            assert_eq!(
                *delivery.0.lock().unwrap(),
                observed("D|"),
                "{name} row {index}"
            );
            let readback = retained.last().unwrap().1.split('|').collect::<Vec<_>>();
            for (key, wanted) in [
                ("saved", readback[0]),
                ("path", readback[1]),
                ("cap", readback[2]),
                ("1", readback[3]),
            ] {
                assert_eq!(
                    tx.tx_get(key).unwrap().unwrap_or_default(),
                    wanted.as_bytes(),
                    "{name} row {index} TX:{key}"
                );
            }
        }
    }
}

#[test]
fn header_name_capture_retains_last_native_candidate_without_mixed_replay() {
    let source = include_str!("../../../../verification/header-garden/minimized/capture.conf");
    let rules = Engine.load(source).unwrap();
    for headers in [
        vec![
            Header {
                name: b"Orchard",
                value: b"Pear",
            },
            Header {
                name: b"Basket",
                value: b"Plum",
            },
            Header {
                name: b"Orchard",
                value: b"Plum",
            },
        ],
        vec![],
    ] {
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", b"/garden").with_headers(&headers));
        tx.process_request_headers().unwrap();
        if headers.is_empty() {
            assert_eq!(tx.tx_get("1").unwrap(), None);
        } else {
            assert_eq!(tx.tx_get("1").unwrap(), Some(b"Basket".as_slice()));
            assert_eq!(tx.tx_get("saved").unwrap(), Some(b"Basket".as_slice()));
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some("REQUEST_HEADERS_NAMES:Basket=Basket;Basket")
            );
        }
        tx.process_request_body().unwrap();
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(if headers.is_empty() {
                ";"
            } else {
                "Basket;Basket"
            })
        );
    }
}

#[test]
fn invalid_header_value_regex_is_a_load_error() {
    assert!(
        Engine
            .load(
                r#"SecRuleEngine On
SecRule REQUEST_HEADERS_NAMES "@rx (" "id:256412,phase:1,pass,log,capture"
"#
            )
            .is_err()
    );
}
