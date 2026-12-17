//! Ordinary name-pattern TX effects, independently retained from native public API.
use modsec::{Engine, Header, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

const CASES: &str = include_str!("../../../../verification/gaps/T2583-NAME-EFFECTS-001/cases.tsv");
const RULES: &str = include_str!("../../../../verification/gaps/T2583-NAME-EFFECTS-001/rules.conf");
const NATIVE: &str =
    include_str!("../../../../verification/gaps/T2583-NAME-EFFECTS-001/native.txt");

#[derive(Clone, Debug, Default)]
struct Messages(Arc<Mutex<Vec<String>>>);
impl Observer for Messages {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "event={}:{}",
            event.message.rule_id,
            event.message.message.as_deref().unwrap_or_default()
        ));
    }
}

fn compare_effects(source: &str, native: &str) {
    let mut actual = Vec::new();
    for (index, line) in CASES.lines().enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        let (selector, mode, names) = (fields[0], fields[1], fields[2]);
        let uri = if matches!(mode, "query" | "mixed") {
            format!("/orchard?{names}")
        } else {
            "/orchard".to_owned()
        };
        let mut body = if matches!(mode, "form" | "mixed") {
            names.to_owned()
        } else {
            String::new()
        };
        let content_type = if mode == "multipart" {
            for pair in names.split('&') {
                let (key, value) = pair.split_once('=').unwrap();
                body.push_str(&format!(
                    "--orchard\r\nContent-Disposition: form-data; name=\"{key}\"\r\n\r\n{value}\r\n"
                ));
            }
            body.push_str("--orchard--\r\n");
            b"multipart/form-data; boundary=orchard".as_slice()
        } else {
            b"application/x-www-form-urlencoded".as_slice()
        };
        let delivered = Messages::default();
        let rules = Engine
            .load(&source.replace("SELECTOR", selector))
            .unwrap()
            .with_phase_observer(delivered.clone());
        actual.push(format!("case={index}"));
        let mut retained = Vec::new();
        for fresh in [false, true] {
            let body = if fresh { b"" } else { body.as_bytes() };
            let length = body.len().to_string();
            let headers = [
                Header {
                    name: b"Content-Type",
                    value: if fresh {
                        b"application/x-www-form-urlencoded"
                    } else {
                        content_type
                    },
                },
                Header {
                    name: b"Content-Length",
                    value: length.as_bytes(),
                },
            ];
            let mut tx = rules.transaction(
                Request::with_uri(b"POST", if fresh { b"/orchard" } else { uri.as_bytes() })
                    .with_headers(&headers)
                    .with_request_body(body),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("seen").unwrap(), Some(b"0".as_slice()));
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            let seen = tx.tx_get("seen").unwrap().unwrap().to_vec();
            let labels = tx.tx_get("labels").unwrap().unwrap().to_vec();
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("seen").unwrap(), Some(seen.as_slice()));
            assert_eq!(tx.tx_get("labels").unwrap(), Some(labels.as_slice()));
            let readback = format!(
                "readback:{}:{}:",
                String::from_utf8(seen).unwrap(),
                String::from_utf8(labels).unwrap()
            );
            assert!(tx.messages().iter().any(|m| {
                m.message
                    .as_deref()
                    .is_some_and(|m| m.starts_with(&readback))
            }));
            retained.extend(tx.messages().iter().map(|m| {
                format!(
                    "event={}:{}",
                    m.rule_id,
                    m.message.as_deref().unwrap_or_default()
                )
            }));
        }
        assert_eq!(*delivered.0.lock().unwrap(), retained);
        actual.extend(retained);
    }
    let expected: Vec<_> = native
        .lines()
        .filter(|line| line.starts_with("case=") || line.starts_with("event="))
        .collect();
    println!("{}", actual.join("\n"));
    assert_eq!(actual, expected);
}

#[test]
fn published_reduction_replays_two_name_effects() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T2583-NAME-EFFECTS-001/reduction.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/orchard?orch_plum=11&orch_plum=22",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    println!(
        "reduction-readback={}",
        String::from_utf8_lossy(tx.tx_get("seen").unwrap().unwrap())
    );
    assert_eq!(tx.tx_get("seen").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.messages().last().unwrap().logdata.as_deref(), Some("2"));
}

#[test]
fn ordinary_name_pattern_tx_effects_match_native_order_and_retained_readback() {
    compare_effects(RULES, NATIVE);
}

#[test]
fn ordinary_name_pattern_capture_rhs_keeps_per_hit_pairs() {
    compare_effects(
        include_str!("../../../../verification/gaps/T2583-NAME-EFFECTS-001/capture-rules.conf"),
        include_str!("../../../../verification/gaps/T2583-NAME-EFFECTS-001/capture-native.txt"),
    );
}
