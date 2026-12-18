use modsec::{Engine, Header, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug, Default)]
struct Delivery(Arc<Mutex<Vec<String>>>);
impl Observer for Delivery {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "D|{}|{}",
            event.message.message.as_deref().unwrap_or(""),
            event.message.logdata.as_deref().unwrap_or("")
        ));
    }
}
const INPUTS: &str = include_str!("../../../../verification/response-garden/inputs.tsv");
const CASES: &[(&str, &str, &str)] = &[
    (
        "RESPONSE_HEADERS-bare-count",
        include_str!("../../../../verification/response-garden/RESPONSE_HEADERS-bare-count.conf"),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS-bare-count.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-bare-direct",
        include_str!("../../../../verification/response-garden/RESPONSE_HEADERS-bare-direct.conf"),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS-bare-direct.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-literal-count",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS-literal-count.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS-literal-count.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-literal-direct",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS-literal-direct.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS-literal-direct.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-pattern-count",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS-pattern-count.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS-pattern-count.native"
        ),
    ),
    (
        "RESPONSE_HEADERS-pattern-direct",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS-pattern-direct.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS-pattern-direct.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-bare-count",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS_NAMES-bare-count.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS_NAMES-bare-count.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-bare-direct",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS_NAMES-bare-direct.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS_NAMES-bare-direct.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-literal-count",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS_NAMES-literal-count.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS_NAMES-literal-count.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-literal-direct",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS_NAMES-literal-direct.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS_NAMES-literal-direct.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-pattern-count",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS_NAMES-pattern-count.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS_NAMES-pattern-count.native"
        ),
    ),
    (
        "RESPONSE_HEADERS_NAMES-pattern-direct",
        include_str!(
            "../../../../verification/response-garden/RESPONSE_HEADERS_NAMES-pattern-direct.conf"
        ),
        include_str!(
            "../../../../verification/response-garden/after/RESPONSE_HEADERS_NAMES-pattern-direct.native"
        ),
    ),
];
#[test]
fn response_metadata_matches_native_direct_count_and_readback() {
    for (name, source, expected) in CASES {
        let delivery = Delivery::default();
        let rules = Engine
            .load(source)
            .unwrap()
            .with_phase_observer(delivery.clone());
        let mut records = vec!["LOAD".to_owned()];
        for (index, row) in INPUTS.lines().enumerate() {
            records.push(format!("T|{index}"));
            let mut headers = vec![Header {
                name: b"Content-Type",
                value: b"text/plain",
            }];
            headers.extend(
                row.split('\t')
                    .filter_map(|field| field.split_once(':'))
                    .map(|(name, value)| Header {
                        name: name.as_bytes(),
                        value: value.as_bytes(),
                    }),
            );
            let request = [Header {
                name: b"X-Garden",
                value: b"request-pear",
            }];
            let mut tx = rules.transaction(
                Request::with_uri(b"GET", b"/garden")
                    .with_headers(&request)
                    .with_response_headers(&headers)
                    .with_response_status(200)
                    .with_response_protocol(b"HTTP/1.1")
                    .with_response_body(b"garden pear"),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            records.extend(delivery.0.lock().unwrap().drain(..));
            for m in tx.messages() {
                records.push(format!(
                    "R|{}|{}",
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                ));
            }
            // The later read rule logs the saved TX value. Also check public
            // readback against that immutable native expectation, not Rust logs.
            let native_tx = expected
                .split(&format!("T|{index}\n"))
                .nth(1)
                .unwrap()
                .split("T|")
                .next()
                .unwrap();
            for phase in [3, 4, 5] {
                let prefix = format!("R|read-{phase}|");
                let value = native_tx
                    .lines()
                    .find_map(|line| line.strip_prefix(&prefix));
                let key = format!("TX:saved{phase}");
                let values = tx.readback(key.as_bytes()).unwrap().unwrap_or_default();
                assert_eq!(
                    values.first().map(|v| v.bytes.as_ref()),
                    value.map(str::as_bytes),
                    "{name} transaction {index} phase {phase}"
                );
            }
        }
        assert_eq!(records.join("\n") + "\n", *expected, "{name}");
    }
}
#[test]
fn invalid_response_header_patterns_return_structured_errors() {
    for target in [
        "RESPONSE_HEADERS:/[/",
        "RESPONSE_HEADERS_NAMES:/[/",
        "&RESPONSE_HEADERS:/[/",
        "&RESPONSE_HEADERS_NAMES:/[/",
    ] {
        let operator = if target.starts_with('&') {
            "@ge 0"
        } else {
            "@rx ^"
        };
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"{operator}\" \"id:9201,phase:3,pass,log\"\n"
        );
        if target.starts_with('&') {
            let rules = Engine.load(&source).unwrap();
            let headers = [Header {
                name: b"Content-Type",
                value: b"text/plain",
            }];
            let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
            tx.process_request_headers().unwrap();
            tx.process_request_body().unwrap();
            assert!(
                matches!(
                    tx.process_response_headers(),
                    Err(modsec::TransactionError::Regex(_))
                ),
                "{target}"
            );
        } else {
            assert!(Engine.load(&source).is_err(), "{target}");
        }
    }
}
