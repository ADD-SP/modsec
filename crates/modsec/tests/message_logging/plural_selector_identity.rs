use modsec::{Engine, Header, Outcome, Request};

#[test]
fn plural_selector_identity_survives_later_tx_and_logging_readback() {
    let cases = [
        (
            "header-matched_vars-key",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/header-matched_vars-key.conf"
            ),
        ),
        (
            "header-matched_vars-miss",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/header-matched_vars-miss.conf"
            ),
        ),
        (
            "header-matched_vars-regex",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/header-matched_vars-regex.conf"
            ),
        ),
        (
            "header-matched_vars_names-key",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/header-matched_vars_names-key.conf"
            ),
        ),
        (
            "header-matched_vars_names-miss",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/header-matched_vars_names-miss.conf"
            ),
        ),
        (
            "header-matched_vars_names-regex",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/header-matched_vars_names-regex.conf"
            ),
        ),
        (
            "query-matched_vars-key",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/query-matched_vars-key.conf"
            ),
        ),
        (
            "query-matched_vars-miss",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/query-matched_vars-miss.conf"
            ),
        ),
        (
            "query-matched_vars-regex",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/query-matched_vars-regex.conf"
            ),
        ),
        (
            "query-matched_vars_names-key",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/query-matched_vars_names-key.conf"
            ),
        ),
        (
            "query-matched_vars_names-miss",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/query-matched_vars_names-miss.conf"
            ),
        ),
        (
            "query-matched_vars_names-regex",
            include_str!(
                "../../../../verification/gaps/T-2483-plural-identity/query-matched_vars_names-regex.conf"
            ),
        ),
    ];
    for (case, source) in cases {
        let rules = Engine.load(source).unwrap();
        let key = if case.starts_with("query") {
            "ARGS_GET:quince"
        } else {
            "REQUEST_HEADERS:X-Fruit"
        };
        let family = if case.contains("vars_names") {
            "MATCHED_VARS_NAMES"
        } else {
            "MATCHED_VARS"
        };
        let identity = format!("{family}:{key}");
        let selected_value = if family == "MATCHED_VARS_NAMES" {
            key
        } else if case.starts_with("query") {
            "pear"
        } else {
            "persimmon"
        };
        for n in 0..4 {
            let hit = n != 1 && n != 2 && !case.ends_with("miss");
            let fruit = if n == 1 {
                b"lychee".as_slice()
            } else {
                b"persimmon".as_slice()
            };
            let headers = [
                Header {
                    name: b"X-Fruit",
                    value: fruit,
                },
                Header {
                    name: b"X-Other",
                    value: b"pomelo",
                },
                Header {
                    name: b"X-Fruit",
                    value: b"kumquat",
                },
                Header {
                    name: b"X-Fruit",
                    value: fruit,
                },
            ];
            let uri = match n {
                1 => b"/fruit?quince=lychee".as_slice(),
                2 => b"/fruit".as_slice(),
                _ => b"/fruit?quince=pear".as_slice(),
            };
            let request =
                Request::with_uri(b"GET", uri).with_headers(if n == 2 { &[] } else { &headers });
            let mut tx = rules.transaction(request);
            assert_eq!(
                tx.process_request_headers().unwrap(),
                Outcome::Continue,
                "{case}/{n}"
            );
            for (key, value) in [
                ("picked", "mango"),
                ("name", identity.as_str()),
                ("value", selected_value),
                ("tail", "guava"),
            ] {
                let got = tx.tx_get(key).unwrap();
                println!(
                    "{case}/{n} TX {key}={}",
                    got.map_or("<absent>".to_owned(), |v| String::from_utf8_lossy(v)
                        .into_owned())
                );
                assert_eq!(got, hit.then_some(value.as_bytes()), "{case}/{n}/{key}");
            }
            assert_eq!(
                tx.process_logging().unwrap(),
                Outcome::Continue,
                "{case}/{n}"
            );
            let messages = tx.messages();
            let ids = messages.iter().map(|m| m.rule_id).collect::<Vec<_>>();
            assert_eq!(
                ids,
                if hit {
                    vec![248301, 248303, 248305]
                } else {
                    vec![248303, 248305]
                },
                "{case}/{n}"
            );
            let data = if hit {
                format!("mango|{identity}|{selected_value}|guava")
            } else {
                "|||".to_owned()
            };
            for message in messages {
                println!(
                    "{case}/{n} LOG {} {:?} {:?}",
                    message.rule_id, message.message, message.logdata
                );
                match message.rule_id {
                    248301 => assert_eq!(message.message.as_deref(), Some("selected-fruit")),
                    id => {
                        assert_eq!(
                            message.message.as_deref(),
                            Some(if id == 248303 {
                                "later-fruit"
                            } else {
                                "logging-fruit"
                            })
                        );
                        assert_eq!(
                            message.logdata.as_deref(),
                            Some(data.as_str()),
                            "{case}/{n}/{id}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn plural_selector_identity_keeps_invalid_regex_transaction_error() {
    for family in ["MATCHED_VARS", "MATCHED_VARS_NAMES"] {
        let source = format!("SecRule {family}:/[/ \"@streq pear\" \"id:248309,phase:1,pass\"\n");
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert!(matches!(
            tx.process_request_headers(),
            Err(modsec::TransactionError::Regex(_))
        ));
    }
}
