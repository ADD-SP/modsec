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

const INPUTS: &str = include_str!("../../../../verification/header-capture-replay/inputs.tsv");
const CASES: &[(&str, &str, &str)] = &[
    (
        "REQUEST_HEADERS-bare",
        include_str!("../../../../verification/header-capture-replay/REQUEST_HEADERS-bare.conf"),
        include_str!(
            "../../../../verification/header-capture-replay/before/REQUEST_HEADERS-bare.native"
        ),
    ),
    (
        "REQUEST_HEADERS-literal",
        include_str!("../../../../verification/header-capture-replay/REQUEST_HEADERS-literal.conf"),
        include_str!(
            "../../../../verification/header-capture-replay/before/REQUEST_HEADERS-literal.native"
        ),
    ),
    (
        "REQUEST_HEADERS-pattern",
        include_str!("../../../../verification/header-capture-replay/REQUEST_HEADERS-pattern.conf"),
        include_str!(
            "../../../../verification/header-capture-replay/before/REQUEST_HEADERS-pattern.native"
        ),
    ),
    (
        "REQUEST_HEADERS_NAMES-bare",
        include_str!(
            "../../../../verification/header-capture-replay/REQUEST_HEADERS_NAMES-bare.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/REQUEST_HEADERS_NAMES-bare.native"
        ),
    ),
    (
        "REQUEST_HEADERS_NAMES-literal",
        include_str!(
            "../../../../verification/header-capture-replay/REQUEST_HEADERS_NAMES-literal.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/REQUEST_HEADERS_NAMES-literal.native"
        ),
    ),
    (
        "REQUEST_HEADERS_NAMES-pattern",
        include_str!(
            "../../../../verification/header-capture-replay/REQUEST_HEADERS_NAMES-pattern.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/REQUEST_HEADERS_NAMES-pattern.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-bare",
        include_str!("../../../../verification/header-capture-replay/RESPONSE_HEADERS-bare.conf"),
        include_str!(
            "../../../../verification/header-capture-replay/before/RESPONSE_HEADERS-bare.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-literal",
        include_str!(
            "../../../../verification/header-capture-replay/RESPONSE_HEADERS-literal.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/RESPONSE_HEADERS-literal.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-pattern",
        include_str!(
            "../../../../verification/header-capture-replay/RESPONSE_HEADERS-pattern.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/RESPONSE_HEADERS-pattern.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-bare",
        include_str!(
            "../../../../verification/header-capture-replay/RESPONSE_HEADERS_NAMES-bare.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/RESPONSE_HEADERS_NAMES-bare.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-literal",
        include_str!(
            "../../../../verification/header-capture-replay/RESPONSE_HEADERS_NAMES-literal.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/RESPONSE_HEADERS_NAMES-literal.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-pattern",
        include_str!(
            "../../../../verification/header-capture-replay/RESPONSE_HEADERS_NAMES-pattern.conf"
        ),
        include_str!(
            "../../../../verification/header-capture-replay/before/RESPONSE_HEADERS_NAMES-pattern.native"
        ),
    ),
    (
        "minimum",
        include_str!("../../../../verification/header-capture-replay/minimum.conf"),
        include_str!("../../../../verification/header-capture-replay/before/minimum.native"),
    ),
];

#[test]
fn per_hit_captures_and_adjacent_readback_follow_selected_header_pairs() {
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
                assert_eq!(tx.tx_get("petals").unwrap(), None);
            }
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
            let keys = if name == "minimum" {
                vec!["petals", "1"]
            } else {
                vec!["petals", "read", "1"]
            };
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
#[ignore = "Pre-existing form-name pattern replay gap; T-2583 owns repair, not #1239"]
fn latest_main_union_query_form_header_captures_and_mixed_effects() {
    assert_union(
        include_str!("../../../../verification/header-capture-union/inputs.tsv"),
        include_str!("../../../../verification/header-capture-union/expected.native"),
    );
}

#[test]
fn latest_main_union_single_form_with_repeated_header_captures() {
    assert_union(
        include_str!("../../../../verification/header-capture-union/single-form-inputs.tsv"),
        include_str!("../../../../verification/header-capture-union/single-form.native"),
    );
}

fn assert_union(inputs: &str, expected: &str) {
    let delivery = Delivery::default();
    let rules = Engine
        .load(include_str!(
            "../../../../verification/header-capture-union/combined.conf"
        ))
        .unwrap()
        .with_phase_observer(delivery.clone());
    let snapshots: Vec<_> = expected.split("T|").skip(1).collect();
    assert_eq!(snapshots.len(), inputs.lines().count());
    for (index, row) in inputs.lines().enumerate() {
        delivery.0.lock().unwrap().clear();
        let mut fields = row.split('\t');
        let uri = fields.next().unwrap();
        let body = fields.next().unwrap();
        let mut headers = vec![Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        headers.extend(
            fields
                .filter_map(|field| field.split_once(':'))
                .map(|(name, value)| Header {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                }),
        );
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", uri.as_bytes())
                .with_headers(&headers)
                .with_request_body(body.as_bytes())
                .with_response_headers(&headers[1..]),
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
        println!("union row {index}: {retained:?}");
        assert_eq!(retained, observed("R|"), "row {index}");
        assert_eq!(*delivery.0.lock().unwrap(), observed("D|"), "row {index}");
        let keys = [
            "query",
            "query_read",
            "form",
            "form_read",
            "request",
            "request_read",
            "response",
            "response_read",
            "mixed_query",
            "mixed_query_read",
            "mixed_form",
            "mixed_form_read",
            "1",
        ];
        for (key, value) in keys.iter().zip(retained.last().unwrap().1.split(';')) {
            assert_eq!(
                tx.tx_get(key).unwrap().unwrap_or_default(),
                value.as_bytes(),
                "row {index} TX:{key}"
            );
        }
    }
}
