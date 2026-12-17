use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_positive_union_order_effects_and_readback() {
    for (fixture, trail, last) in [
        (
            "literal-pattern",
            ">[TX:pOmElO|plum]>[TX:Pomelo|plum]",
            "TX:Pomelo|plum",
        ),
        (
            "pattern-literal",
            ">[TX:Pomelo|plum]>[TX:pOmElO|plum]",
            "TX:pOmElO|plum",
        ),
        (
            "duplicate",
            ">[TX:pOmElO|plum]>[TX:pOmElO|plum]",
            "TX:pOmElO|plum",
        ),
        (
            "patterns",
            ">[TX:Pomelo|plum]>[TX:Guava|pear]>[TX:Pomelo|plum]",
            "TX:Pomelo|plum",
        ),
        (
            "literals",
            ">[TX:pOmElO|plum]>[TX:GuAvA|pear]",
            "TX:GuAvA|pear",
        ),
        (
            "reverse",
            ">[TX:GuAvA|pear]>[TX:pOmElO|plum]",
            "TX:pOmElO|plum",
        ),
        ("missing", "", ""),
        (
            "mixed-case",
            ">[TX:PoMeLo|plum]>[TX:Pomelo|plum]",
            "TX:Pomelo|plum",
        ),
    ] {
        println!("file={fixture}");
        let source = std::fs::read_to_string(format!(
            "{}/../../verification/tx-positive-union/{fixture}.conf",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let rules = Engine.load(&source).unwrap();
        println!("load=accepted");
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx =
                rules.transaction(Request::with_uri(method, b"/fruit?pear=peach&pear=plum"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let expected = if method == b"POST" { trail } else { "" };
            assert_eq!(
                tx.tx_get("trail").unwrap(),
                (!expected.is_empty()).then_some(expected.as_bytes()),
                "{fixture}"
            );
            let messages = tx.retained_messages();
            assert_eq!(
                messages.len(),
                if expected.is_empty() { 1 } else { 2 },
                "{fixture}"
            );
            if !expected.is_empty() {
                assert_eq!(messages[0].message.as_deref(), Some(last), "{fixture}");
                assert_eq!(messages[0].logdata.as_deref(), Some(last), "{fixture}");
            }
            assert_eq!(
                messages.last().unwrap().logdata.as_deref(),
                Some(expected),
                "{fixture}"
            );
            for m in messages {
                println!(
                    "id={} message={:?} data={:?}",
                    m.rule_id, m.message, m.logdata
                );
            }
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            for m in tx
                .retained_messages()
                .iter()
                .filter(|m| m.rule_id >= 981204)
            {
                assert_eq!(m.logdata.as_deref(), Some(expected), "{fixture}");
                println!(
                    "id={} message={:?} data={:?}",
                    m.rule_id, m.message, m.logdata
                );
            }
            assert_eq!(
                tx.retained_messages().len(),
                if expected.is_empty() { 3 } else { 4 }
            );
        }
    }
}

#[test]
fn lone_slash_selector_preserves_single_target_rejection() {
    assert!(
        Engine
            .load("SecRule TX:/ \"@streq pear\" \"id:248020,phase:1,pass\"\n")
            .is_err()
    );
}
