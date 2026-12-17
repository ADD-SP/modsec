//! Integrated public-API controls for shared candidate and singular-context flow.
use modsec::{Engine, Header, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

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

fn run(multipart: bool, expected: &str) {
    let delivered = Messages::default();
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T2562-NAME-PATTERN-001/integration/garden.conf"
        ))
        .unwrap()
        .with_phase_observer(delivered.clone());
    let body = if multipart {
        "--garden\r\nContent-Disposition: form-data; name=\"garden_rose\"\r\n\r\n4\r\n--garden\r\nContent-Disposition: form-data; name=\"garden_lily\"\r\n\r\n5\r\n--garden\r\nContent-Disposition: form-data; name=\"garden_rose\"\r\n\r\n6\r\n--garden--\r\n"
    } else {
        "garden_rose=4&garden_lily=5&garden_rose=6"
    };
    let mut observed = Vec::new();
    for index in 0..2 {
        let body = if index == 0 { body } else { "" };
        let length = body.len().to_string();
        let headers = [
            Header {
                name: b"Content-Type",
                value: if multipart && index == 0 {
                    b"multipart/form-data; boundary=garden"
                } else {
                    b"application/x-www-form-urlencoded"
                },
            },
            Header {
                name: b"Content-Length",
                value: length.as_bytes(),
            },
        ];
        let mut tx = rules.transaction(
            Request::with_uri(
                b"POST",
                if index == 0 {
                    b"/garden?garden_pear=1&bed=Moss&garden_plum=2&bed=Fern&garden_pear=3"
                } else {
                    b"/garden"
                },
            )
            .with_headers(&headers)
            .with_request_body(body.as_bytes()),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("1").unwrap(),
            Some(if index == 0 {
                b"Moss".as_slice()
            } else {
                b"0".as_slice()
            })
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("1").unwrap(),
            Some(if index == 0 {
                b"garden_lily".as_slice()
            } else {
                b"0".as_slice()
            })
        );
        assert_eq!(
            tx.readback(b"ARGS_POST_NAMES:garden_rose")
                .unwrap()
                .map(|values| {
                    values
                        .into_iter()
                        .map(|value| value.bytes.to_vec())
                        .collect::<Vec<_>>()
                }),
            if index == 0 {
                Some(vec![b"garden_rose".to_vec(), b"garden_rose".to_vec()])
            } else {
                Some(vec![])
            }
        );
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        observed.extend(tx.messages().iter().map(|message| {
            format!(
                "event={}:{}",
                message.rule_id,
                message.message.as_deref().unwrap_or_default()
            )
        }));
    }
    assert_eq!(*delivered.0.lock().unwrap(), observed);
    println!("{}", observed.join("\n"));
    assert_eq!(
        observed,
        expected
            .lines()
            .filter(|line| line.starts_with("event="))
            .collect::<Vec<_>>()
    );
}

#[test]
fn form_patterns_preserve_header_and_terminal_query_capture_contexts() {
    run(
        false,
        include_str!(
            "../../../../verification/gaps/T2562-NAME-PATTERN-001/integration/form.native.txt"
        ),
    );
}

#[test]
fn multipart_patterns_preserve_bare_label_projection_and_capture_contexts() {
    run(
        true,
        include_str!(
            "../../../../verification/gaps/T2562-NAME-PATTERN-001/integration/multipart.native.txt"
        ),
    );
}

#[test]
fn minimal_form_pattern_capture_uses_selected_name_group() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T2562-NAME-PATTERN-001/integration/minimal.conf"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/garden")
            .with_headers(&headers)
            .with_request_body(b"garden_rose=4&garden_lily=5&garden_rose=6"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("1").unwrap(), Some(b"garden_lily".as_slice()));
    assert_eq!(tx.messages().len(), 1);
    let actual = format!(
        "event={}:{}",
        tx.messages()[0].rule_id,
        tx.messages()[0].message.as_deref().unwrap()
    );
    let expected = include_str!(
        "../../../../verification/gaps/T2562-NAME-PATTERN-001/integration/minimal.native.txt"
    )
    .lines()
    .find(|line| line.starts_with("event="))
    .unwrap();
    assert_eq!(actual, expected);
}
