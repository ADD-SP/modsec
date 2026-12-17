use modsec::{Engine, Outcome, Request};

#[test]
fn positive_patterns_keep_candidate_actions_and_retained_projection_distinct() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/tx-pattern-order/"
    );
    for (label, final_value, trail, selected_name) in [
        (
            "fruit",
            "lychee",
            ">[TX:melon|papaya]>[TX:guava|lychee]",
            "guava",
        ),
        (
            "reverse",
            "papaya",
            ">[TX:guava|lychee]>[TX:melon|papaya]",
            "melon",
        ),
        (
            "collision",
            "plum",
            ">[TX:ifg|papaya]>[TX:fig|lychee]>[TX:guava|plum]",
            "guava",
        ),
        (
            "update",
            "lychee",
            ">[TX:melon|papaya]>[TX:guava|lychee]",
            "guava",
        ),
        (
            "recreate",
            "papaya",
            ">[TX:guava|lychee]>[TX:melon|papaya]",
            "melon",
        ),
        ("filtered", "papaya", ">[TX:melon|papaya]", "melon"),
        ("single", "lychee", ">[TX:guava|lychee]", "guava"),
        ("empty", "", "", ""),
    ] {
        for whole in [false, true] {
            if whole && matches!(label, "single" | "empty") {
                continue;
            }
            let path = format!("{root}{label}{}.conf", if whole { "-whole" } else { "" });
            let source = std::fs::read_to_string(path).unwrap();
            let rules = Engine.load(&source).unwrap();
            for method in [b"POST".as_slice(), b"GET", b"POST"] {
                let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                if method == b"GET" {
                    assert!(tx.messages().is_empty(), "{label}");
                    assert_eq!(tx.tx_get("echo").unwrap(), None);
                    assert_eq!(tx.tx_get("trail").unwrap(), None);
                    continue;
                }
                let selected = label != "empty";
                assert_eq!(tx.messages().len(), if selected { 2 } else { 1 }, "{label}");
                assert_eq!(tx.retained_messages().len(), tx.messages().len(), "{label}");
                if selected {
                    assert_eq!(tx.messages()[0].rule_id, 315202);
                    assert_eq!(
                        tx.messages()[0].logdata.as_deref(),
                        Some(format!("TX:{selected_name}|{final_value}").as_str()),
                        "{label}"
                    );
                    assert_eq!(
                        tx.tx_get("echo").unwrap(),
                        Some(final_value.as_bytes()),
                        "{label}"
                    );
                    assert_eq!(
                        tx.tx_get("trail").unwrap(),
                        Some(trail.as_bytes()),
                        "{label}"
                    );
                } else {
                    assert_eq!(tx.tx_get("echo").unwrap(), None);
                    assert_eq!(tx.tx_get("trail").unwrap(), None);
                }
                let later = tx.messages().last().unwrap();
                assert_eq!(later.rule_id, 315203);
                assert_eq!(
                    later.logdata.as_deref(),
                    Some(format!("{final_value}|{trail}").as_str()),
                    "{label}"
                );
            }
        }
    }
}

#[test]
fn original_minimized_positive_pattern_echo_is_native_final_candidate() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/tx-pattern-order/min-selected.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("TX:guava|lychee"));
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("lychee"));
    assert_eq!(tx.tx_get("echo").unwrap(), Some(b"lychee".as_slice()));
}

#[test]
fn positive_tx_retained_message_and_tag_use_final_candidate_without_reordering_actions() {
    for source in [
        include_str!("../../../../verification/tx-pattern-order/fruit-metadata.conf"),
        include_str!("../../../../verification/tx-pattern-order/fruit-whole-metadata.conf"),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some("selection TX:guava|lychee")
        );
        assert_eq!(tx.messages()[0].tags, ["TX:guava|lychee"]);
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("TX:guava|lychee"));
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some("lychee|>[TX:melon|papaya]>[TX:guava|lychee]")
        );
    }
}
