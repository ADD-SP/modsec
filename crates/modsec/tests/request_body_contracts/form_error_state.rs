use modsec::{Engine, Header, Outcome, Request};
use std::{fs, path::PathBuf};

#[test]
fn form_error_values_remain_unset_without_processor_assignment() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../verification/form-error-state");
    let normal = fs::read_to_string(root.join("rules.conf")).unwrap();
    let size = fs::read_to_string(root.join("size.rules.conf")).unwrap();
    let normal = Engine.load(&normal).unwrap();
    let size = Engine.load(&size).unwrap();
    let mut failures = Vec::new();
    for name in [
        "form-ordinary",
        "form-exact",
        "form-overflow",
        "form-empty",
        "form-size-exact",
        "form-size-overflow",
        "json-exact",
        "json-overflow",
        "plain",
    ] {
        let content_type: &[u8] = if name.starts_with("json") {
            b"application/json"
        } else if name == "plain" {
            b"text/plain"
        } else {
            b"application/x-www-form-urlencoded"
        };
        let headers = [Header {
            name: b"Content-Type",
            value: content_type,
        }];
        let response_headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let body = fs::read(root.join(format!("{name}.body"))).unwrap();
        let engine = if name.starts_with("form-size") {
            &size
        } else {
            &normal
        };
        let request = Request::with_uri(b"POST", b"/fruit?apple=query")
            .with_headers(&headers)
            .with_request_body(&body)
            .with_response_headers(&response_headers)
            .with_response_body(b"pear");
        let mut tx = engine.transaction(request);
        println!("CASE {name}");
        for phase in 1u8..=5 {
            let outcome = match phase {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                4 => tx.process_response_body(),
                _ => tx.process_logging(),
            }
            .unwrap();
            println!("PHASE {phase} {outcome:?}");
            assert_eq!(outcome, Outcome::Continue, "{name} phase {phase}");
            let error = if phase == 1 || (name.starts_with("form") && name != "form-size-overflow")
            {
                ""
            } else if name == "json-overflow" || name == "form-size-overflow" {
                "1"
            } else {
                "0"
            };
            let processor = if phase == 1 || name.starts_with("form") {
                ""
            } else if name == "json-overflow" {
                "1"
            } else {
                "0"
            };
            let error_message = if phase > 1 && name == "form-size-overflow" {
                "Request body excluding files is bigger than the maximum expected."
            } else {
                ""
            };
            let args =
                if phase == 1 || matches!(name, "form-empty" | "form-size-overflow" | "plain") {
                    1
                } else if matches!(name, "form-ordinary" | "form-size-exact") {
                    2
                } else {
                    3
                };
            let mut expected = vec![format!("p{phase} args=[{args}]")];
            for (index, (variable, value)) in [
                ("REQBODY_ERROR", error),
                ("REQBODY_PROCESSOR_ERROR", processor),
                ("REQBODY_ERROR_MSG", error_message),
                ("REQBODY_PROCESSOR_ERROR_MSG", ""),
            ]
            .iter()
            .enumerate()
            {
                // The pre-existing JSON overflow diagnostic is held separately;
                // status values and scalar presence are still checked here.
                if !(name == "json-overflow" && phase > 1 && index >= 2) {
                    expected.push(format!("p{phase} {variable}=[{value}]"));
                }
                expected.push(format!("p{phase} count{index}=[1]"));
            }
            if !(name == "json-overflow" && phase > 1) {
                expected.push(format!(
                    "p{phase} tx=[{error}]|[{processor}]|[{error_message}]|[] general=[{error}]"
                ));
            }
            let actual: Vec<_> = tx
                .messages()
                .iter()
                .filter(|m| m.rule_id / 100 == 9910 + u64::from(phase))
                .filter_map(|m| m.message.as_deref())
                .collect();
            for wanted in expected {
                if !actual.contains(&wanted.as_str()) {
                    failures.push(format!("{name}: missing {wanted}; actual={actual:?}"));
                }
            }
            if phase > 1 {
                for (key, value) in [("v0", error), ("v1", processor)] {
                    if tx.tx_get(key).unwrap() != Some(value.as_bytes()) {
                        failures.push(format!(
                            "{name} phase {phase} {key}: {:?} != {value:?}",
                            tx.tx_get(key).unwrap()
                        ));
                    }
                }
            }
        }
        for message in tx.messages() {
            println!(
                "MESSAGE {}",
                message
                    .message
                    .as_deref()
                    .unwrap_or("")
                    .replace('\n', "\\n")
                    .replace('\r', "\\r")
            );
        }
        if tx.messages().len() != 50 {
            failures.push(format!(
                "{name}: {} messages, expected 50 present-empty matches",
                tx.messages().len()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
