use modsec::{Engine, Header, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Delivery(Arc<Mutex<String>>);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Observer for Delivery {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push_str(&format!(
            "CALL\t{}\t{}\t{}\n",
            event.message.rule_id,
            hex(event
                .message
                .message
                .as_deref()
                .unwrap_or_default()
                .as_bytes()),
            hex(event
                .message
                .logdata
                .as_deref()
                .unwrap_or_default()
                .as_bytes()),
        ));
    }
}

#[test]
fn value_transformation_rounds_match_native_callbacks_state_and_retained_records() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/value-transformation-rounds");
    for row in
        include_str!("../../../../verification/value-transformation-rounds/cases.tsv").lines()
    {
        let fields = row.split('\t').collect::<Vec<_>>();
        let [case, uri, body] = fields.as_slice() else {
            panic!("invalid fixture row")
        };
        let source = std::fs::read_to_string(root.join(format!("inputs/{case}.conf"))).unwrap();
        let expected =
            std::fs::read_to_string(root.join(format!("native/{case}.native.stdout"))).unwrap();
        let delivery = Delivery::default();
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(delivery.clone());
        let mut actual = String::from("LOAD\tOK\n");
        // Reuse one immutable ruleset; the second transaction must not inherit TX hits.
        for i in 0..2 {
            let body = if i == 0 { *body } else { "" };
            let uri = if i == 0 { *uri } else { "/grove" };
            let length = body.len().to_string();
            let headers = [
                Header {
                    name: b"Host",
                    value: b"orchard.local",
                },
                Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                },
                Header {
                    name: b"Content-Length",
                    value: length.as_bytes(),
                },
            ];
            let mut tx = rules.transaction(
                Request::with_uri(b"POST", uri.as_bytes())
                    .with_headers(&headers)
                    .with_request_body(body.as_bytes())
                    .with_response_status(200),
            );
            for phase in 1..=5 {
                let outcome = match phase {
                    1 => tx.process_request_headers(),
                    2 => tx.process_request_body(),
                    3 => tx.process_response_headers(),
                    4 => tx.process_response_body(),
                    _ => tx.process_logging(),
                };
                assert_eq!(outcome.unwrap(), Outcome::Continue, "{case} phase {phase}");
                actual.push_str(&std::mem::take(&mut *delivery.0.lock().unwrap()));
                actual.push_str(&format!("STAGE\t{i}\t{phase}\t1\t0\t0\t200\n"));
                for m in tx.retained_messages() {
                    actual.push_str(&format!(
                        "MSG\t{i}\t{phase}\t{}\t{}\t{}\n",
                        m.rule_id,
                        hex(m.message.as_deref().unwrap_or_default().as_bytes()),
                        hex(m.logdata.as_deref().unwrap_or_default().as_bytes())
                    ));
                }
            }
            if i == 1 {
                assert_eq!(tx.tx_get("hits").unwrap(), None, "{case}: state leaked");
            }
        }
        assert_eq!(actual, expected, "{case}");
    }
}

#[test]
fn named_combined_multimatch_collision_residuals_replay_native_candidate_order() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/value-transformation-rounds/residuals");
    for case in ["case-045", "case-046", "case-047", "case-048", "case-049"] {
        let source = std::fs::read_to_string(root.join(format!("{case}.conf"))).unwrap();
        let expected = std::fs::read_to_string(root.join(format!("{case}.native.stdout"))).unwrap();
        let expected_calls = expected
            .lines()
            .filter(|line| line.starts_with("CALL\t291701\t"))
            .collect::<Vec<_>>()
            .join("\n");
        let delivery = Delivery::default();
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(delivery.clone());
        let headers = [
            Header {
                name: b"Host",
                value: b"orchard.local",
            },
            Header {
                name: b"Content-Type",
                value: b"application/x-www-form-urlencoded",
            },
            Header {
                name: b"Content-Length",
                value: b"11",
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/meadow?fern=Clover")
                .with_headers(&headers)
                .with_request_body(b"fern=CLOVER")
                .with_response_status(200),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        let actual_calls = delivery
            .0
            .lock()
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("CALL\t291701\t"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            actual_calls, expected_calls,
            "native callback order for {case}"
        );
    }
}

#[test]
fn value_transformation_rounds_reject_unknown_transformations() {
    assert!(
        Engine
            .load("SecRule ARGS \"@rx .\" \"id:288299,phase:1,pass,multiMatch,t:orchardUnknown\"\n")
            .is_err()
    );
}
