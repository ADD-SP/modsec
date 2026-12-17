use modsec::{Engine, Outcome, Request};

#[test]
fn original_bare_and_query_reductions_accept_without_rewriting_selectors() {
    for source in [
        include_str!("../../../../verification/tx-bare-query-exclusion/original-bare-dot.conf"),
        include_str!("../../../../verification/tx-bare-query-exclusion/original-bare-colon.conf"),
        include_str!("../../../../verification/tx-bare-query-exclusion/original-query-dot.conf"),
        include_str!("../../../../verification/tx-bare-query-exclusion/original-query-colon.conf"),
    ] {
        let rules = Engine.load(source).unwrap();
        for method in ["POST", "GET", "POST", "GET"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert!(tx.retained_messages().is_empty());
        }
    }
}

#[test]
fn whole_and_query_projections_preserve_effect_order_exclusions_and_isolation() {
    let melon = ">[TX:Melon|papaya]";
    let fern = ">[TX:Fern|lychee]";
    let query = ">[ARGS_GET:plum|plum]>[ARGS_GET:plum|peach]";
    for (case, post, get, post_echo, get_echo) in [
        ("bare", melon.to_owned(), "", "papaya", ""),
        ("bare-first", melon.to_owned(), "", "papaya", ""),
        ("bare-absent", format!("{melon}{fern}"), "", "lychee", ""),
        ("bare-control", format!("{melon}{fern}"), "", "lychee", ""),
        ("bare-all", String::new(), "", "", ""),
        ("query", query.to_owned(), query, "peach", "peach"),
        ("query-first", query.to_owned(), query, "peach", "peach"),
        ("query-control", query.to_owned(), query, "peach", "peach"),
        ("query-excluded", String::new(), "", "", ""),
        ("mixed", format!("{melon}{query}"), query, "peach", "peach"),
        (
            "pattern",
            format!("{melon}{query}"),
            query,
            "peach",
            "peach",
        ),
    ] {
        for spelling in ["dot", "colon"] {
            let source = std::fs::read_to_string(format!(
                "{}/../../verification/tx-bare-query-exclusion/{case}-{spelling}.conf",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap();
            let rules = Engine.load(&source).unwrap();
            for method in ["POST", "GET", "POST", "GET"] {
                let mut tx = rules.transaction(Request::with_uri(
                    method.as_bytes(),
                    b"/fruit?plum=peach&plum=plum",
                ));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let post_method = method == "POST";
                let trail = if post_method { post.as_str() } else { get };
                let echo = if post_method { post_echo } else { get_echo };
                for (key, expected) in [
                    ("melon", if post_method { "papaya" } else { "" }),
                    ("fern", if post_method { "lychee" } else { "" }),
                    ("trail", trail),
                    ("echo", echo),
                ] {
                    assert_eq!(
                        tx.tx_get(key).unwrap(),
                        (!expected.is_empty()).then_some(expected.as_bytes()),
                        "{case}-{spelling}-{method}-{key}"
                    );
                }
                assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
                let messages = tx.retained_messages();
                assert_eq!(messages.len(), if trail.is_empty() { 1 } else { 3 });
                let later = messages.iter().find(|m| m.rule_id == 861403).unwrap();
                let expected = format!(
                    "{trail};{echo};{};{}",
                    if post_method { "papaya" } else { "" },
                    if post_method { "lychee" } else { "" }
                );
                assert_eq!(later.logdata.as_deref(), Some(expected.as_str()));
                if !trail.is_empty() {
                    assert_eq!(messages[0].rule_id, 861402);
                    assert_eq!(messages[2].rule_id, 861404);
                    assert_eq!(messages[2].logdata.as_deref(), Some(echo));
                }
            }
        }
    }
}
