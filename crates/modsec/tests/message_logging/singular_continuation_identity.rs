use modsec::{Engine, Header, Outcome, Request};

#[test]
fn singular_continuation_identity_survives_later_tx_and_logging() {
    let cases = [
        (
            "header-matched_var-basic",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var-basic.conf"
            ),
        ),
        (
            "header-matched_var-miss",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var-miss.conf"
            ),
        ),
        (
            "header-matched_var-standalone",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var-standalone.conf"
            ),
        ),
        (
            "header-matched_var-tail",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var-tail.conf"
            ),
        ),
        (
            "header-matched_var_name-basic",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var_name-basic.conf"
            ),
        ),
        (
            "header-matched_var_name-miss",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var_name-miss.conf"
            ),
        ),
        (
            "header-matched_var_name-standalone",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var_name-standalone.conf"
            ),
        ),
        (
            "header-matched_var_name-tail",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/header-matched_var_name-tail.conf"
            ),
        ),
        (
            "query-matched_var-basic",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var-basic.conf"
            ),
        ),
        (
            "query-matched_var-miss",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var-miss.conf"
            ),
        ),
        (
            "query-matched_var-standalone",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var-standalone.conf"
            ),
        ),
        (
            "query-matched_var-tail",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var-tail.conf"
            ),
        ),
        (
            "query-matched_var_name-basic",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var_name-basic.conf"
            ),
        ),
        (
            "query-matched_var_name-miss",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var_name-miss.conf"
            ),
        ),
        (
            "query-matched_var_name-standalone",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var_name-standalone.conf"
            ),
        ),
        (
            "query-matched_var_name-tail",
            include_str!(
                "../../../../verification/gaps/T2524-SINGULAR-001/query-matched_var_name-tail.conf"
            ),
        ),
    ];
    let mut differences = Vec::new();
    for (case, source) in cases {
        let rules = Engine.load(source).unwrap();
        let key = if case.starts_with("query") {
            "ARGS_GET:marigold"
        } else {
            "REQUEST_HEADERS:X-Garden"
        };
        let family = if case.contains("matched_var_name") {
            "MATCHED_VAR_NAME"
        } else {
            "MATCHED_VAR"
        };
        for n in 0..5 {
            let hit =
                (n == 0 || n == 4) && !case.ends_with("miss") && !case.ends_with("standalone");
            let value = match n {
                1 => b"fern".as_slice(),
                3 => b"",
                _ => b"cedar",
            };
            let headers = [
                Header {
                    name: b"X-Garden",
                    value,
                },
                Header {
                    name: b"X-Nearby",
                    value: b"cedar",
                },
            ];
            let uri = match n {
                1 => b"/garden?marigold=fern&nearby=cedar".as_slice(),
                2 => b"/garden?nearby=cedar",
                3 => b"/garden?marigold=&nearby=cedar",
                _ => b"/garden?marigold=cedar&nearby=fern",
            };
            let mut tx =
                rules.transaction(Request::with_uri(b"GET", uri).with_headers(if n == 2 {
                    &[]
                } else {
                    &headers
                }));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let selected_value = if family == "MATCHED_VAR_NAME" {
                key
            } else {
                "cedar"
            };
            for (key, expected) in [
                ("name", hit.then_some(family)),
                ("value", hit.then_some(selected_value)),
                (
                    "tail",
                    (hit && case.ends_with("tail")).then_some("MATCHED_VAR_NAME"),
                ),
            ] {
                let got = tx.tx_get(key).unwrap();
                println!(
                    "{case}/{n} TX {key}={}",
                    got.map_or("<absent>".to_owned(), |v| String::from_utf8_lossy(v)
                        .into_owned())
                );
                if got != expected.map(str::as_bytes) {
                    differences.push(format!("{case}/{n}/{key}: {got:?} != {expected:?}"));
                }
            }
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                vec![252611, 252612, 252615]
            );
            let expected = if hit {
                format!(
                    "{family}|{selected_value}|{}",
                    if case.ends_with("tail") {
                        "MATCHED_VAR_NAME"
                    } else {
                        ""
                    }
                )
            } else {
                "||".to_owned()
            };
            for message in tx.messages() {
                let phase = match message.rule_id {
                    252611 => 1,
                    252612 => 2,
                    252615 => 5,
                    _ => unreachable!(),
                };
                assert_eq!(
                    message.message.as_deref(),
                    Some(format!("garden-phase-{phase}").as_str())
                );
                println!(
                    "{case}/{n} LOG {} {}",
                    message.rule_id,
                    message.logdata.as_deref().unwrap()
                );
                if message.logdata.as_deref() != Some(expected.as_str()) {
                    differences.push(format!(
                        "{case}/{n}/log: {:?} != {expected}",
                        message.logdata
                    ));
                }
            }
        }
    }
    assert!(differences.is_empty(), "{differences:#?}");
}
