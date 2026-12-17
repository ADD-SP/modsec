use modsec::{Engine, Header, Outcome, Request};

const SHARED: &str = include_str!("../../../../verification/gaps/T1403-native/shared.conf");

fn run(rules: &modsec::RuleSet, label: &str) {
    let request = if label == "B" {
        vec![Header {
            name: b"X-Pear",
            value: b"pear",
        }]
    } else {
        vec![
            Header {
                name: b"X-Fruit",
                value: b"apple",
            },
            Header {
                name: b"x-Color",
                value: b"green",
            },
        ]
    };
    let response = if label == "B" {
        vec![Header {
            name: b"X-Pear",
            value: b"pear",
        }]
    } else {
        vec![
            Header {
                name: b"X-color",
                value: b"yellow",
            },
            Header {
                name: b"X-FRUIT",
                value: b"plum",
            },
        ]
    };
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&request)
            .with_response_headers(&response),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let p1 = tx.messages().len();
    assert_eq!(p1, if label == "B" { 16 } else { 20 });
    if label != "B" {
        for (id, msg, data) in [
            (
                140301,
                "p1/REQUEST_HEADERS_NAMES:X-Fruit=<X-Fruit>",
                "<X-Fruit>",
            ),
            (
                140302,
                "p1/REQUEST_HEADERS_NAMES:X-Fruit/read=<X-Fruit>",
                "<X-Fruit>",
            ),
            (
                140303,
                "p1/REQUEST_HEADERS_NAMES:x-fruit=<X-Fruit>",
                "<X-Fruit>",
            ),
            (140307, "p1/REQUEST_HEADERS_NAMES:X-Missing=<>", "<>"),
        ] {
            let (i, m) = tx
                .messages()
                .iter()
                .enumerate()
                .find(|(_, m)| m.rule_id == id)
                .unwrap();
            assert_eq!(m.message.as_deref(), Some(msg));
            assert_eq!(tx.message_logdata_bytes(i), Some(data.as_bytes()));
        }
        for (id, message) in [
            (140325, "p1/direct/RESPONSE_HEADERS_NAMES:X-Fruit=X-FRUIT"),
            (140330, "p1/direct/RESPONSE_HEADERS_NAMES:X-Color=X-color"),
        ] {
            let observation = tx.messages().iter().find(|m| m.rule_id == id).unwrap();
            assert_eq!(observation.message.as_deref(), Some(message));
        }
    }
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let p3 = tx.messages().len();
    assert_eq!(p3, if label == "B" { 32 } else { 40 });
    if label != "B" {
        for (id, msg, data) in [
            (
                140349,
                "p3/RESPONSE_HEADERS_NAMES:X-Fruit=<X-FRUIT>",
                "<X-FRUIT>",
            ),
            (
                140350,
                "p3/RESPONSE_HEADERS_NAMES:X-Fruit/read=<X-FRUIT>",
                "<X-FRUIT>",
            ),
            (140355, "p3/RESPONSE_HEADERS_NAMES:X-Missing=<>", "<>"),
        ] {
            let (i, m) = tx
                .messages()
                .iter()
                .enumerate()
                .find(|(_, m)| m.rule_id == id)
                .unwrap();
            assert_eq!(m.message.as_deref(), Some(msg));
            assert_eq!(tx.message_logdata_bytes(i), Some(data.as_bytes()));
        }
    }
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), if label == "B" { 48 } else { 60 });
}

#[test]
fn paired_shared_native_configuration_a_b_c_order() {
    let rules = Engine.load(SHARED).unwrap();
    for label in ["A", "B", "C"] {
        run(&rules, label);
    }
}
