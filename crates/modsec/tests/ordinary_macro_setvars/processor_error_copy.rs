use modsec::{Engine, Header, Outcome, Request};

#[test]
fn processor_status_copy_agrees_with_direct_read_and_predicates_in_every_phase() {
    let directory = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/processor-error-copy"
    );
    let rules = Engine
        .load(include_str!(
            "../../../../verification/processor-error-copy/copy.conf"
        ))
        .unwrap();
    for line in include_str!("../../../../verification/processor-error-copy/cases.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let body = std::fs::read(format!("{directory}/{}", fields[2])).unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: fields[1].as_bytes(),
        }];
        let response_headers = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit?q=plum")
                .with_headers(&headers)
                .with_request_body(&body)
                .with_response_headers(&response_headers)
                .with_response_body(b"fruit"),
        );
        let expected = match fields[0] {
            "json-extra" => Some(true),
            "form-exact" | "form-extra" => None,
            _ => Some(false),
        };
        for phase in 1..=5 {
            let result = match phase {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                4 => tx.process_response_body(),
                _ => tx.process_logging(),
            };
            assert_eq!(result.unwrap(), Outcome::Continue);
            let status = if phase == 1 { None } else { expected };
            assert_eq!(tx.request_body_processor_error(), status, "{}", fields[0]);
            let value = match status {
                None => "",
                Some(false) => "0",
                Some(true) => "1",
            };
            for name in ["single", "independent", "repeated"] {
                assert_eq!(
                    tx.tx_get(name).unwrap(),
                    Some(value.as_bytes()),
                    "{} phase {phase} {name}",
                    fields[0]
                );
            }
            let base = 275700 + phase * 100;
            let snapshot = tx
                .messages()
                .iter()
                .find(|m| m.rule_id == base + 3)
                .unwrap();
            assert_eq!(
                snapshot.logdata.as_deref(),
                Some(
                    format!(
                        "direct=[{value}];single=[{value}];independent=[{value}];repeated=[{value}]"
                    )
                    .as_str()
                )
            );
            let selected = match status {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            };
            for pattern in 0..3 {
                for variable in 0..4 {
                    let id = base + 10 + pattern * 4 + variable;
                    assert_eq!(
                        tx.messages().iter().any(|m| m.rule_id == id),
                        pattern == selected,
                        "{} phase {phase} predicate {id}",
                        fields[0]
                    );
                }
            }
        }
    }
}
