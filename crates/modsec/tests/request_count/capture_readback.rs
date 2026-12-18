use modsec::{Engine, MessageByteMetadata, MessageObservation, Observer, Outcome, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
struct Messages(Arc<Mutex<Vec<(u64, String)>>>);

impl Observer for Messages {
    fn on_phase(&self, _: modsec::PhaseEvent) {}

    fn on_message_with_metadata(&self, event: MessageObservation<'_>, _: MessageByteMetadata<'_>) {
        self.0.lock().unwrap().push((
            event.message.rule_id,
            event.message.logdata.clone().unwrap_or_default(),
        ));
    }
}

#[test]
fn ordinary_count_capture_is_visible_to_metadata_callbacks_and_downstream_rules() {
    let source = include_str!("../../../../verification/request-count-capture/inputs/reduced.conf");
    for phase in [1, 2] {
        for (selector, form) in [
            ("ARGS_GET:mango", false),
            ("ARGS:mango", false),
            ("ARGS_GET:/^mango$/", false),
            ("ARGS_POST:mango", true),
            ("ARGS:mango", true),
        ] {
            if form && phase == 1 {
                continue;
            }
            let callbacks = Messages(Arc::default());
            let rules = Engine
                .load(
                    &source
                        .replace("phase:1", &format!("phase:{phase}"))
                        .replace("ARGS_GET:mango", selector),
                )
                .unwrap()
                .with_phase_observer(callbacks.clone());
            // Reuse the loaded rules while creating fresh transactions, including
            // a zero count after prior nonzero captures to detect state leakage.
            for (query, count) in [("mango=a", "1"), ("mango=a&mango=b", "2"), ("", "0")] {
                callbacks.0.lock().unwrap().clear();
                let uri = format!("/?{query}");
                let headers = [modsec::Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }];
                let request = if form {
                    Request::with_uri(b"POST", b"/f")
                        .with_headers(&headers)
                        .with_request_body(query.as_bytes())
                } else {
                    Request::with_uri(b"GET", uri.as_bytes())
                };
                let mut tx = rules.transaction(request);
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                for key in ["0", "1", "snap"] {
                    assert_eq!(
                        tx.tx_get(key).unwrap(),
                        Some(count.as_bytes()),
                        "{selector}/{phase}/{query}/{key}"
                    );
                }
                let expected = if count == "0" {
                    vec![(885701, "0|0|0".into())]
                } else {
                    vec![
                        (885701, format!("{count}|{count}|{count}")),
                        (885702, count.into()),
                    ]
                };
                let retained: Vec<_> = tx
                    .messages()
                    .iter()
                    .map(|message| (message.rule_id, message.logdata.clone().unwrap_or_default()))
                    .collect();
                assert_eq!(retained, expected, "{selector}/{phase}/{query}");
                assert_eq!(
                    *callbacks.0.lock().unwrap(),
                    expected,
                    "{selector}/{phase}/{query}"
                );
            }
        }
    }
}

#[test]
fn ordinary_count_capture_requires_capture_and_valid_regex() {
    let source = include_str!("../../../../verification/request-count-capture/inputs/reduced.conf");
    let rules = Engine.load(&source.replace(",capture", "")).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?mango=a&mango=b"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("0").unwrap(), None);
    assert_eq!(tx.tx_get("1").unwrap(), None);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("2||"));
    assert!(Engine.load(&source.replace("^([0-9]+)$", "(")).is_err());
}
