// Native v3.0.17 paired fixtures include callbacks, retained text and TX readback.
use modsec::{Engine, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Messages(Arc<Mutex<Vec<String>>>);
impl Observer for Messages {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "CALL|{}|{}|{}",
            event.message.rule_id,
            event.message.message.as_deref().unwrap_or_default(),
            event.message.logdata.as_deref().unwrap_or_default()
        ));
    }
}

fn compare_matrix(variants: bool) {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/combined-args-append/"
    );
    let uri_file = if variants {
        "variants/ARGS-none.uris"
    } else {
        "inputs/uris.txt"
    };
    let uris = std::fs::read_to_string(format!("{root}{uri_file}")).unwrap();
    for family in ["ARGS", "ARGS_GET", "ARGS-bare"] {
        if variants && family == "ARGS-bare" {
            continue;
        }
        for update in ["none", "literal", "pattern"] {
            let config = if variants {
                format!("{family}-{update}")
            } else {
                format!("{family}-1-{update}")
            };
            let input_dir = if variants { "variants" } else { "inputs" };
            let output_dir = if variants { "variants" } else { "after" };
            let source =
                std::fs::read_to_string(format!("{root}{input_dir}/{config}.conf")).unwrap();
            let native =
                std::fs::read_to_string(format!("{root}{output_dir}/{config}.native.out")).unwrap();
            let delivered = Messages::default();
            let rules = Engine
                .load(&source)
                .unwrap()
                .with_phase_observer(delivered.clone());
            let mut actual = vec!["LOAD|OK".to_owned()];
            for (index, uri) in uris.lines().enumerate() {
                actual.push(format!("TX|{index}|{uri}"));
                let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                actual.extend(delivered.0.lock().unwrap().drain(..));
                for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
                    assert_eq!(context.transaction_id, tx.observer_transaction_id());
                    actual.push(format!(
                        "KEEP|{}|{}|{}|{}",
                        context.phase,
                        message.rule_id,
                        message.message.as_deref().unwrap_or_default(),
                        message.logdata.as_deref().unwrap_or_default()
                    ));
                }
                for key in ["count", "last", "walk", "snap"] {
                    actual.push(format!(
                        "TXREAD|{key}|{}",
                        String::from_utf8_lossy(tx.tx_get(key).unwrap().unwrap_or_default())
                    ));
                }
                actual.push("IDENTITY|OWNED".to_owned());
            }
            let expected: Vec<_> = native
                .lines()
                .filter(|line| {
                    ["LOAD|", "TX|", "CALL|", "KEEP|", "TXREAD|", "IDENTITY|"]
                        .iter()
                        .any(|prefix| line.starts_with(prefix))
                })
                .collect();
            assert_eq!(actual, expected, "{config}");
        }
    }
}

#[test]
fn combined_args_append_empty_update_is_rejected() {
    assert!(Engine.load("SecRuleEngine On\nSecRule ARGS:/^birch_/ \"@rx bronze\" \"id:879201,phase:1,pass,msg:'Birch'\"\nSecRuleUpdateTargetByMsg Birch\n").is_err());
}

#[test]
fn combined_args_append_native_parity() {
    compare_matrix(false);
}

#[test]
fn combined_args_append_plural_and_effect_order() {
    compare_matrix(true);
}

// Fresh phase-two public-API fixtures: include form parsing, successful and
// absent appended targets, captures, repeated keys, misses and fresh requests.
fn compare_phase_two(effects: bool) {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/phase-two-argument-pattern/"
    );
    let uris = std::fs::read_to_string(format!("{root}inputs/uris.txt")).unwrap();
    for family in ["ARGS", "ARGS_GET", "ARGS_POST"] {
        for update in ["none", "literal", "pattern"] {
            for form in [false, true] {
                let suffix = if effects { "-effects" } else { "" };
                let config = format!("{family}-2-{update}{suffix}");
                let mode = if form { "form" } else { "query" };
                let source =
                    std::fs::read_to_string(format!("{root}inputs/{config}.conf")).unwrap();
                let native =
                    std::fs::read_to_string(format!("{root}after/{config}.{mode}.native.out"))
                        .unwrap();
                assert!(
                    native.starts_with("LOAD|OK\n"),
                    "{config} must execute, not merely reject"
                );
                let delivered = Messages::default();
                let rules = Engine
                    .load(&source)
                    .unwrap()
                    .with_phase_observer(delivered.clone());
                let mut actual = vec!["LOAD|OK".to_owned()];
                let headers = [modsec::Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }];
                for (index, uri) in uris.lines().enumerate() {
                    actual.push(format!("TX|{index}|{uri}"));
                    let body = uri.split_once('?').map_or("", |(_, body)| body);
                    let request = if form {
                        Request::with_uri(b"POST", b"/f")
                            .with_headers(&headers)
                            .with_request_body(body.as_bytes())
                    } else {
                        Request::with_uri(b"GET", uri.as_bytes())
                    };
                    let mut tx = rules.transaction(request);
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                    actual.extend(delivered.0.lock().unwrap().drain(..));
                    for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
                        assert_eq!(context.transaction_id, tx.observer_transaction_id());
                        actual.push(format!(
                            "KEEP|{}|{}|{}|{}",
                            context.phase,
                            message.rule_id,
                            message.message.as_deref().unwrap_or_default(),
                            message.logdata.as_deref().unwrap_or_default()
                        ));
                    }
                    for key in ["count", "last", "walk", "snap"] {
                        actual.push(format!(
                            "TXREAD|{key}|{}",
                            String::from_utf8_lossy(tx.tx_get(key).unwrap().unwrap_or_default())
                        ));
                    }
                    actual.push("IDENTITY|OWNED".to_owned());
                }
                let expected: Vec<_> = native
                    .lines()
                    .filter(|line| {
                        ["LOAD|", "TX|", "CALL|", "KEEP|", "TXREAD|", "IDENTITY|"]
                            .iter()
                            .any(|prefix| line.starts_with(prefix))
                    })
                    .collect();
                assert_eq!(actual, expected, "{config}.{mode}");
            }
        }
    }
}

#[test]
fn phase_two_argument_pattern_physical_identity() {
    compare_phase_two(false);
}

#[test]
fn phase_two_argument_pattern_captures_and_effects() {
    compare_phase_two(true);
}

#[test]
fn phase_two_argument_pattern_invalid_update_is_rejected() {
    for family in ["ARGS", "ARGS_GET", "ARGS_POST"] {
        let source = format!(
            "SecRuleEngine On\nSecRule {family}:/^birch_/ \"@rx bronze\" \"id:879201,phase:2,pass,msg:'Birch'\"\nSecRuleUpdateTargetByMsg Birch\n"
        );
        assert!(Engine.load(&source).is_err(), "{family}");
    }
}

#[test]
fn appended_argument_values_preserve_spelling_traversal_and_multiplicity() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/appended-args-semantics/"
    );
    let uris = std::fs::read_to_string(format!("{root}inputs/uris.txt")).unwrap();
    for family in ["ARGS", "ARGS_GET", "ARGS_POST"] {
        for kind in ["literal", "pattern", "bare"] {
            for phase in [1, 2] {
                let name = format!("{family}-{kind}-{phase}");
                let source = std::fs::read_to_string(format!("{root}inputs/{name}.conf")).unwrap();
                for mode in ["query", "form"] {
                    let delivered = Messages::default();
                    let rules = Engine
                        .load(&source)
                        .unwrap()
                        .with_phase_observer(delivered.clone());
                    let mut actual = vec!["LOAD|OK".to_owned()];
                    for (index, uri) in uris.lines().enumerate() {
                        actual.push(format!("TX|{index}|{uri}"));
                        let headers = [modsec::Header {
                            name: b"Content-Type",
                            value: b"application/x-www-form-urlencoded",
                        }];
                        let body = uri.split_once('?').map_or("", |(_, value)| value);
                        let request = if mode == "form" {
                            Request::with_uri(b"POST", b"/f")
                                .with_headers(&headers)
                                .with_request_body(body.as_bytes())
                        } else {
                            Request::with_uri(b"GET", uri.as_bytes())
                        };
                        let mut tx = rules.transaction(request);
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                        actual.extend(delivered.0.lock().unwrap().drain(..));
                        for (message, context) in tx.messages().iter().zip(tx.message_contexts()) {
                            assert_eq!(context.transaction_id, tx.observer_transaction_id());
                            actual.push(format!(
                                "KEEP|{}|{}|{}|{}",
                                context.phase,
                                message.rule_id,
                                message.message.as_deref().unwrap_or_default(),
                                message.logdata.as_deref().unwrap_or_default()
                            ));
                        }
                        for key in ["count", "last", "walk", "snap"] {
                            actual.push(format!(
                                "TXREAD|{key}|{}",
                                String::from_utf8_lossy(
                                    tx.tx_get(key).unwrap().unwrap_or_default()
                                )
                            ));
                        }
                        actual.push("IDENTITY|OWNED".to_owned());
                    }
                    let native =
                        std::fs::read_to_string(format!("{root}after/{name}.{mode}.native.out"))
                            .unwrap();
                    let expected: Vec<_> = native
                        .lines()
                        .filter(|line| {
                            ["LOAD|", "TX|", "CALL|", "KEEP|", "TXREAD|", "IDENTITY|"]
                                .iter()
                                .any(|prefix| line.starts_with(prefix))
                        })
                        .collect();
                    assert_eq!(actual, expected, "{name}.{mode}");
                }
            }
        }
    }
}

#[test]
fn appended_literal_traversal_is_not_overwritten_by_original_pattern_grouping() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/appended-args-semantics/t2787-followup/"
    );
    for (config, uri, expected) in [
        (
            "reduced-identity-case-order",
            "/grove?EXTRA=Fig&extra=Plum",
            "/ARGS_GET:extra/ARGS_GET:EXTRA",
        ),
        (
            "reduced-identity-id-spelling",
            "/grove?EXTRA=Fig",
            "/ARGS_GET:EXTRA",
        ),
        (
            "reduced-value-append-overlap",
            "/grove?bed_a=pear",
            "/ARGS_GET:bed_a/ARGS_GET:bed_a",
        ),
        ("reduced-value-append-negative", "/grove?other=plain", ""),
    ] {
        let rules = Engine
            .load(&std::fs::read_to_string(format!("{root}{config}.conf")).unwrap())
            .unwrap();
        for input in [uri, "/grove"] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", input.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.tx_get("trace").unwrap().unwrap_or_default(),
                if input == uri {
                    expected.as_bytes()
                } else {
                    b""
                },
                "{config}"
            );
        }
    }
}
