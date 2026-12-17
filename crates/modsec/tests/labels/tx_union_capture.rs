use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_union_captures_follow_candidates_and_survive_later_phases() {
    for (fixture, values) in [
        ("minimal", vec!["apricot", "quince"]),
        ("literals", vec!["apricot", "quince"]),
        ("reverse", vec!["quince", "apricot"]),
        ("patterns", vec!["apricot", "quince"]),
        ("patterns-reverse", vec!["quince", "apricot"]),
        ("literal-pattern", vec!["apricot", "quince"]),
        ("pattern-literal", vec!["apricot", "quince"]),
        ("duplicate", vec!["apricot", "apricot"]),
        ("singleton", vec!["apricot"]),
        ("nonmatch", vec!["apricot"]),
        ("last-match", vec!["quince"]),
        ("absent", vec![]),
    ] {
        let source = std::fs::read_to_string(format!(
            "{}/../../verification/tx-union-capture/{fixture}.conf",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let rules = Engine.load(&source).unwrap();
        println!("fixture={fixture} load=accepted");
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let active = method == b"GET";
            let values = if active { values.as_slice() } else { &[] };
            let keep = values.last().map(|v| format!("{v}|{v}"));
            let trail = values
                .iter()
                .map(|v| format!(">[{v}|{v}]"))
                .collect::<String>();
            assert_eq!(
                tx.tx_get("keep").unwrap(),
                keep.as_deref().map(str::as_bytes),
                "{fixture}"
            );
            assert_eq!(
                tx.tx_get("trail").unwrap(),
                (!trail.is_empty()).then_some(trail.as_bytes()),
                "{fixture}"
            );
            let records = tx.retained_messages();
            if let Some(last) = keep.as_deref() {
                assert_eq!(records[0].logdata.as_deref(), Some(last), "{fixture}");
            }
            if active && fixture != "minimal" {
                assert_eq!(
                    records.last().unwrap().logdata.as_deref(),
                    Some("papaya|pap|aya")
                );
                assert_eq!(tx.tx_get("1").unwrap(), Some(b"pap".as_slice()));
                assert_eq!(tx.tx_get("2").unwrap(), Some(b"aya".as_slice()));
            }
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            let expected = format!(
                "{};{};{}",
                keep.as_deref().unwrap_or(""),
                trail,
                if active { "pap|aya" } else { "|" }
            );
            for message in tx.retained_messages() {
                println!(
                    "fixture={fixture} method={} id={} data={:?}",
                    String::from_utf8_lossy(method),
                    message.rule_id,
                    message.logdata
                );
                if message.rule_id >= 986455 {
                    assert_eq!(
                        message.logdata.as_deref(),
                        Some(expected.as_str()),
                        "{fixture}"
                    );
                }
            }
            assert_eq!(
                tx.retained_messages().len(),
                usize::from(!values.is_empty())
                    + if fixture == "minimal" {
                        0
                    } else {
                        2 + usize::from(active)
                    }
            );
        }
    }
}

#[test]
fn public_minimal_union_publishes_final_capture_without_assignments() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/tx-union-capture/public-minimal.conf"
        ))
        .unwrap();
    for _ in 0..3 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("1").unwrap(), Some(b"quince".as_slice()));
        assert_eq!(
            tx.retained_messages()[0].logdata.as_deref(),
            Some("quince|quince")
        );
    }
}
