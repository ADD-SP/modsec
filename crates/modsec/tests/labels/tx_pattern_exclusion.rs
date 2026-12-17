use modsec::{Engine, Outcome, Request};

#[test]
fn compound_patterns_remove_literals_before_ordered_replay_and_retention() {
    for (label, name, value, trail) in [
        ("exclude-guava", "melon", "papaya", ">[TX:melon|papaya]"),
        ("exclude-melon", "guava", "lychee", ">[TX:guava|lychee]"),
        ("exclude-first", "melon", "papaya", ">[TX:melon|papaya]"),
        ("case", "melon", "papaya", ">[TX:melon|papaya]"),
        (
            "exclude-missing",
            "guava",
            "lychee",
            ">[TX:melon|papaya]>[TX:guava|lychee]",
        ),
        (
            "reverse",
            "melon",
            "papaya",
            ">[TX:guava|lychee]>[TX:melon|papaya]",
        ),
        (
            "quoted",
            "guava",
            "lychee",
            ">[TX:melon|papaya]>[TX:guava|lychee]",
        ),
        (
            "metadata",
            "guava",
            "lychee",
            ">[TX:melon|papaya]>[TX:guava|lychee]",
        ),
        ("exclude-all", "", "", ""),
    ] {
        let source = std::fs::read_to_string(format!(
            "{}/../../verification/tx-pattern-exclusion/{label}.conf",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let rules = Engine.load(&source).unwrap();
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let messages = tx.retained_messages();
            if method == b"GET" {
                assert!(messages.is_empty());
                assert_eq!(tx.tx_get("echo").unwrap(), None);
                continue;
            }
            assert_eq!(
                messages.len(),
                if value.is_empty() { 1 } else { 2 },
                "{label}"
            );
            if !value.is_empty() {
                assert_eq!(messages[0].rule_id, 315202);
                assert_eq!(
                    messages[0].message.as_deref(),
                    Some(if label == "metadata" {
                        "TX:guava|lychee"
                    } else {
                        "selection"
                    })
                );
                if label == "metadata" {
                    assert_eq!(messages[0].tags, vec!["lychee"]);
                }
                assert_eq!(
                    messages[0].logdata.as_deref(),
                    Some(format!("TX:{name}|{value}").as_str())
                );
                assert_eq!(tx.tx_get("echo").unwrap(), Some(value.as_bytes()));
                assert_eq!(tx.tx_get("trail").unwrap(), Some(trail.as_bytes()));
            } else {
                assert_eq!(tx.tx_get("echo").unwrap(), None);
                assert_eq!(tx.tx_get("trail").unwrap(), None);
            }
            assert_eq!(messages.last().unwrap().rule_id, 315203);
            assert_eq!(
                messages.last().unwrap().logdata.as_deref(),
                Some(format!("{value}|{trail}").as_str())
            );
        }
    }
}

#[test]
fn original_admission_and_adjacent_compound_errors_are_preserved() {
    let source = include_str!("../../../../verification/tx-pattern-exclusion/original-min.conf");
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.retained_messages().is_empty());
    // An unquoted interior pipe is not admitted as native compound alternation.
    assert!(
        Engine
            .load(include_str!(
                "../../../../verification/tx-pattern-exclusion/alternation.conf"
            ))
            .is_err()
    );
    for target in ["TX:/^g/|!TX:", "TX:/^g/|"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {target} \"@rx .\" \"id:315210,phase:1,pass,nolog\"\n"
                ))
                .is_err(),
            "{target}"
        );
    }
}
