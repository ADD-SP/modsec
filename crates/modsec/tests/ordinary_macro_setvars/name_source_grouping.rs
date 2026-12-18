//! Native snapshots include nonmatching source spellings, selector-class controls,
//! capture/adjacent effects, all phases, and an independent empty transaction.
use modsec::{Engine, Header, Outcome, Request};

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../verification/name-source-grouping/"
);

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn complete_source_anchors_name_groups_without_changing_other_selector_classes() {
    let inputs = std::fs::read_to_string(format!("{ROOT}cases.tsv")).unwrap();
    let expected = std::fs::read_to_string(format!("{ROOT}native.out")).unwrap();
    let mut actual = String::new();
    let mut cases = 0;
    for line in inputs.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, config, uri, body] = fields.as_slice() else {
            panic!("invalid fixture row: {line}");
        };
        actual.push_str(&format!("CASE\t{name}\n"));
        let source = std::fs::read_to_string(format!("{ROOT}{config}.conf")).unwrap();
        let rules = Engine.load(&source).unwrap();
        actual.push_str("LOAD\tOK\n");
        for transaction in 0..2 {
            let uri = if transaction == 0 { *uri } else { "/grove" };
            let request_body = if transaction == 0 { *body } else { "" };
            let length = request_body.len().to_string();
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
            let method = if body.is_empty() {
                b"GET".as_slice()
            } else {
                b"POST"
            };
            let mut tx = rules.transaction(
                Request::with_uri(method, uri.as_bytes())
                    .with_headers(&headers)
                    .with_request_body(request_body.as_bytes())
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
                assert_eq!(outcome.unwrap(), Outcome::Continue, "{name}: {phase}");
                // Native success / no intervention / nondisruptive / default status.
                actual.push_str(&format!("STAGE\t{transaction}\t{phase}\t1\t0\t0\t200\n"));
                for message in tx.messages() {
                    actual.push_str(&format!(
                        "MSG\t{transaction}\t{phase}\t{}\t{}\t{}\n",
                        message.rule_id,
                        hex(message.message.as_deref().unwrap_or_default()),
                        hex(message.logdata.as_deref().unwrap_or_default()),
                    ));
                }
            }
        }
        cases += 1;
    }
    assert_eq!(cases, 61);
    assert_eq!(actual, expected);
}

#[test]
fn invalid_empty_name_selectors_remain_load_errors() {
    for family in ["ARGS_NAMES", "ARGS_GET_NAMES", "ARGS_POST_NAMES"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {family}: \"@rx fruit\" \"id:277001,phase:2,pass\"\n"
                ))
                .is_err()
        );
    }
}
