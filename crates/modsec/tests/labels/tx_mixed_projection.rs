use modsec::{Engine, Outcome, Request};

#[test]
fn mixed_projection_admission_order_and_downstream_echo() {
    let tx = ">[TX:melon|papaya]>[TX:guava|lychee]";
    let query = ">[ARGS_GET:pear|plum]>[ARGS_GET:pear|peach]";
    for (fixture, post, get, last) in [
        (
            "tx-first",
            format!("{tx}{query}"),
            query,
            "ARGS_GET:pear|peach",
        ),
        (
            "query-first",
            format!("{query}{tx}"),
            query,
            "TX:guava|lychee",
        ),
        ("case", format!("{tx}{query}"), query, "ARGS_GET:pear|peach"),
        (
            "upper-pattern",
            format!("{tx}{query}"),
            query,
            "ARGS_GET:pear|peach",
        ),
        (
            "stored-spelling",
            format!(">[TX:Melon|papaya]>[TX:GUAVA|lychee]{query}"),
            query,
            "ARGS_GET:pear|peach",
        ),
        (
            "sensitive-miss",
            query.to_owned(),
            query,
            "ARGS_GET:pear|peach",
        ),
        (
            "sensitive-hit",
            format!(">[TX:Melon|papaya]>[TX:GUAVA|lychee]{query}"),
            query,
            "ARGS_GET:pear|peach",
        ),
        ("unrelated", tx.to_owned(), "", "TX:guava|lychee"),
        (
            "filtered",
            ">[TX:melon|papaya]".to_owned(),
            "",
            "TX:melon|papaya",
        ),
        (
            "exclude-first",
            format!("{query}>[TX:melon|papaya]"),
            query,
            "TX:melon|papaya",
        ),
        ("query-excluded", tx.to_owned(), "", "TX:guava|lychee"),
        (
            "query-single",
            query.to_owned(),
            query,
            "ARGS_GET:pear|peach",
        ),
        ("missing", String::new(), "", ""),
    ] {
        let source = std::fs::read_to_string(format!(
            "{}/../../verification/tx-mixed-projection/{fixture}.conf",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let rules = Engine.load(&source).unwrap();
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut transaction =
                rules.transaction(Request::with_uri(method, b"/fruit?pear=peach&pear=plum"));
            assert_eq!(
                transaction.process_request_headers().unwrap(),
                Outcome::Continue
            );
            let expected = if method == b"POST" {
                post.as_str()
            } else {
                get
            };
            let messages = transaction.retained_messages();
            assert_eq!(
                messages.len(),
                if expected.is_empty() { 1 } else { 2 },
                "{fixture}"
            );
            assert_eq!(
                transaction.tx_get("trail").unwrap(),
                (!expected.is_empty()).then_some(expected.as_bytes()),
                "{fixture}"
            );
            if !expected.is_empty() {
                let final_value = if method == b"GET" {
                    "ARGS_GET:pear|peach"
                } else {
                    last
                };
                assert_eq!(messages[0].rule_id, 315302);
                assert_eq!(
                    messages[0].message.as_deref(),
                    Some(final_value),
                    "{fixture}"
                );
                assert_eq!(
                    messages[0].logdata.as_deref(),
                    Some(final_value),
                    "{fixture}"
                );
            }
            assert_eq!(messages.last().unwrap().rule_id, 315303);
            assert_eq!(
                messages.last().unwrap().logdata.as_deref(),
                Some(expected),
                "{fixture}"
            );
        }
    }
}

#[test]
fn original_empty_tx_residual_is_admitted_without_messages() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/tx-pattern-exclusion/other-family.conf"
        ))
        .unwrap();
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.retained_messages().is_empty());
    }
}
