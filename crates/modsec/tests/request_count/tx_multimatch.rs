use modsec::{Engine, Outcome, Request};

fn replay(cases: &[&str]) {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/tx-count-capture");
    for case in cases {
        let source = std::fs::read_to_string(root.join(format!("inputs/{case}.conf"))).unwrap();
        let native =
            std::fs::read_to_string(root.join(format!("after/{case}.native.out"))).unwrap();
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
fn saved_native_tx_count_rounds_keep_captures_metadata_and_readback() {
    replay(&[
        "rounds",
        "rounds-first",
        "rounds-last",
        "string-rounds",
        "numeric-rounds",
    ]);
}
