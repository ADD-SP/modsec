use modsec::{Engine, Outcome, Request};

fn replay(cases: &[&str]) {
    replay_at(cases, "tx-count-capture");
}

fn replay_at(cases: &[&str], directory: &str) {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification")
        .join(directory);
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

#[test]
fn count_rounds_cover_present_empty_missing_and_unchanged_transformations() {
    for (seed, count) in [
        ("", "0"),
        (",setvar:TX.Bloom=%{TX.absent}", "1"),
        (",setvar:TX.Bloom=Rose", "1"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:286501,phase:1,pass,nolog{seed}\"\nSecRule &TX:Bloom \"@streq {count}\" \"id:286502,phase:1,pass,log,multiMatch,t:none,t:lowercase,t:lowercase,logdata:'%{{MATCHED_VAR}}|%{{MATCHED_VAR_NAME}}|%{{TX.hits}}',setvar:TX.hits=+1\"\nSecAction \"id:286503,phase:2,pass,nolog,setvar:TX.copy=%{{TX.hits}}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        for method in ["GET", "POST", "GET"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(format!("{count}|TX:Bloom|1").as_str())
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("copy").unwrap(), Some(b"1".as_slice()));
        }
    }
}

#[test]
fn count_round_miss_and_disabled_multimatch_keep_single_rule_semantics() {
    for (operator, multi, expected) in [
        ("@streq 99", "multiMatch,", None),
        ("@streq 30", "", Some("30")),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule &TX:Bloom \"{operator}\" \"id:286511,phase:1,pass,log,{multi}t:none,t:hexEncode,logdata:'%{{MATCHED_VAR}}',setvar:TX.hits=+1\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().first().and_then(|m| m.logdata.as_deref()),
            expected
        );
        assert_eq!(
            tx.tx_get("hits").unwrap(),
            expected.map(|_| b"1".as_slice())
        );
    }
}

#[test]
fn count_multimatch_keeps_unsupported_boundaries_explicit() {
    for source in [
        "SecRule &TX:Bloom \"!@rx 0\" \"id:286521,phase:1,pass,multiMatch\"",
        "SecRule &TX:Bloom \"@eq 0\" \"id:286522,phase:1,deny,multiMatch\"",
        "SecRule &TX:Bloom \"@eq 0\" \"id:286523,phase:1,pass,multiMatch,chain\"\nSecRule REQUEST_METHOD \"@streq GET\" \"pass\"",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:286524,phase:1,pass,chain\"\nSecRule &TX:Bloom \"@eq 0\" \"pass,multiMatch\"",
        "SecRule &REQUEST_HEADERS \"@eq 0\" \"id:286525,phase:1,pass,multiMatch\"",
        "SecRule IP:Bloom \"@streq 0\" \"id:286526,phase:1,pass,multiMatch\"",
        "SecRule &TX:Bloom \"@rx (\" \"id:286527,phase:1,pass,multiMatch\"",
    ] {
        assert!(
            Engine.load(source).is_err(),
            "unsupported input admitted: {source}"
        );
    }
}

#[test]
fn count_rounds_publish_optional_groups_only_at_their_own_commit() {
    replay_at(
        &["optional-rounds", "unchanged-rounds"],
        "tx-count-multimatch",
    );
}

#[test]
fn distinguishable_round_captures_and_later_optional_group_match_native() {
    replay_at(&["distinct-rounds"], "tx-count-multimatch");
    let source =
        include_str!("../../../../verification/tx-count-multimatch/inputs/distinct-rounds.conf");
    let rules = Engine.load(source).unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        let logs = tx
            .messages()
            .iter()
            .map(|m| m.logdata.as_deref().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            logs,
            [
                "0|TX:Bloom|0|0|seedtwo|1",
                "30|TX:Bloom|30|3|0|2",
                "0|TX:Bloom|0|0|0|3",
            ]
        );
        assert_eq!(
            tx.tx_get("walk").unwrap(),
            Some(b">0:0:0>30:30:3>0:0:0".as_slice())
        );
        assert_eq!(tx.tx_get("2").unwrap(), Some(b"0".as_slice()));
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some("3|0|0|>0:0:0>30:30:3>0:0:0|0|0|0")
        );
    }
}
