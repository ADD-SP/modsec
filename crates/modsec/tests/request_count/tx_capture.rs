use modsec::{Engine, LoadErrorKind, Outcome, Request};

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
    for (case, native_reason, rust_reason) in [
        (
            "invalid-regex",
            "Invalid regular expression",
            "invalid regex pattern",
        ),
        (
            "invalid-empty",
            "syntax error, unexpected end of file",
            "empty setvar assignment value",
        ),
    ] {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../verification/tx-count-capture");
        let native =
            std::fs::read_to_string(root.join(format!("before/{case}.native.out"))).unwrap();
        assert!(native.starts_with("LOAD|ERR|"));
        assert!(native.contains(native_reason), "{case}: {native}");
        assert!(!native.contains("TX|"), "rejected rules must not execute");
        let source = std::fs::read_to_string(root.join(format!("inputs/{case}.conf"))).unwrap();
        let error = Engine.load(&source).unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Syntax, "{case}: {error}");
        assert_eq!(error.line(), 1, "{case}: {error}");
        assert!(error.to_string().contains(rust_reason), "{case}: {error}");
        // Repair only the malformed operand: the surrounding rule is admitted.
        let repaired = if case == "invalid-regex" {
            source.replace("@rx (", "@rx ^([01])$")
        } else {
            source.replace("TX.Flower=", "TX.Flower=Rose")
        };
        let rules = Engine.load(&repaired).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
}

#[test]
fn tx_count_captures_survive_failed_chain_and_support_empty_ranges() {
    replay(&["chain-failure", "chain-leaf", "empty-capture"]);
}
