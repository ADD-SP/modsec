use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_tx_count_publishes_regex_captures() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/tx-count-capture/inputs/ordinary.conf"
        ))
        .unwrap();
    for method in [b"POST".as_slice(), b"GET", b"POST"] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let actual = tx
            .messages()
            .iter()
            .map(|message| (message.rule_id, message.logdata.as_deref()))
            .collect::<Vec<_>>();
        println!("{method:?}: {actual:?}");
        assert_eq!(
            actual,
            vec![(285101, Some("1|TX:Flower|1|1")), (285102, Some("1|1|1|1"))]
        );
        assert_eq!(tx.tx_get("0").unwrap(), Some(b"1".as_slice()));
        assert_eq!(tx.tx_get("1").unwrap(), Some(b"1".as_slice()));
    }
}

fn replay(cases: &[&str]) {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/tx-count-capture");
    for case in cases {
        let source = std::fs::read_to_string(root.join(format!("inputs/{case}.conf"))).unwrap();
        let native =
            std::fs::read_to_string(root.join(format!("before/{case}.native.out"))).unwrap();
        let rules = Engine.load(&source).unwrap();
        assert_eq!(native.lines().next(), Some("LOAD|OK"));
        let transactions = native.split("TX|").skip(1).collect::<Vec<_>>();
        assert_eq!(transactions.len(), 3);
        for (uri, expected) in ["/", "/garden?petal=Rose", "/"]
            .into_iter()
            .zip(transactions)
        {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            let observed = tx
                .messages()
                .iter()
                .zip(tx.message_contexts())
                .flat_map(|(m, c)| {
                    [
                        format!(
                            "KEEP|{}|{}|{}|{}",
                            c.phase,
                            m.rule_id,
                            m.message.as_deref().unwrap_or(""),
                            m.logdata.as_deref().unwrap_or("")
                        ),
                        format!(
                            "META|{}|{}|{}|{}",
                            c.phase,
                            m.rule_id,
                            match m.message_severity() {
                                modsec::Severity::Numeric(value) => value,
                                other => panic!("unexpected severity: {other:?}"),
                            },
                            m.tags
                                .iter()
                                .map(|tag| format!("{tag},"))
                                .collect::<String>()
                        ),
                    ]
                })
                .collect::<Vec<_>>();
            let wanted = expected
                .lines()
                .filter(|line| line.starts_with("KEEP|") || line.starts_with("META|"))
                .collect::<Vec<_>>();
            assert_eq!(observed, wanted, "{case}: {uri}");
            for key in ["count", "last", "walk", "snap"] {
                let actual = format!(
                    "TXREAD|{key}|{}",
                    String::from_utf8_lossy(tx.tx_get(key).unwrap().unwrap_or(b""))
                );
                assert!(
                    expected.lines().any(|line| line == actual),
                    "{case}: {actual}"
                );
            }
        }
    }
}

#[test]
fn tx_count_capture_replays_native_original_and_single_round_variants() {
    replay(&[
        "original",
        "ordinary",
        "absent",
        "empty",
        "renamed",
        "case",
        "without-capture",
        "nonmatch",
        "negated-match",
        "negated-nonmatch",
        "macro",
        "length",
        "hex",
        "optional",
    ]);
}

#[test]
fn tx_count_capture_rejects_invalid_regex_and_empty_assignment() {
    for case in ["invalid-regex", "invalid-empty"] {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../verification/tx-count-capture");
        let native =
            std::fs::read_to_string(root.join(format!("before/{case}.native.out"))).unwrap();
        assert!(native.starts_with("LOAD|ERR|"));
        let source = std::fs::read_to_string(root.join(format!("inputs/{case}.conf"))).unwrap();
        assert!(Engine.load(&source).is_err());
    }
}

#[test]
fn tx_count_captures_survive_failed_chain_and_support_empty_ranges() {
    replay(&["chain-failure", "chain-leaf", "empty-capture"]);
}
