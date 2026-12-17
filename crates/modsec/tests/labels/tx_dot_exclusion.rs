use modsec::{Engine, Outcome, Request, target_list};

#[test]
fn populated_dot_and_colon_exclusions_agree_on_selection_readbacks_and_echo() {
    let query = ">[ARGS_GET:pear|plum]>[ARGS_GET:pear|peach]";
    let melon = ">[TX:Melon|papaya]";
    for (case, post, get, final_post) in [
        ("tx-only", melon.to_owned(), "", "papaya"),
        ("mixed", format!("{melon}{query}"), query, "peach"),
        ("exclude-first", format!("{query}{melon}"), query, "papaya"),
        ("missing", format!("{melon}>[TX:Kiwi|lychee]"), "", "lychee"),
        ("all", String::new(), "", ""),
        ("query-excluded", melon.to_owned(), "", "papaya"),
    ] {
        for syntax in ["dot", "colon"] {
            let source = std::fs::read_to_string(format!(
                "{}/../../verification/tx-dot-exclusion/{case}-{syntax}.conf",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap();
            let rules = Engine.load(&source).unwrap();
            for method in ["POST", "GET", "POST"] {
                let mut tx = rules.transaction(Request::with_uri(
                    method.as_bytes(),
                    b"/fruit?pear=peach&pear=plum",
                ));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                // Selection excludes a candidate, not the underlying TX entry.
                assert_eq!(
                    tx.tx_get("melon").unwrap(),
                    (method == "POST").then_some(b"papaya".as_slice())
                );
                assert_eq!(
                    tx.tx_get("kiwi").unwrap(),
                    (method == "POST").then_some(b"lychee".as_slice())
                );
                let trail = if method == "POST" { post.as_str() } else { get };
                let echo = if trail.is_empty() {
                    ""
                } else if method == "GET" {
                    "peach"
                } else {
                    final_post
                };
                assert_eq!(
                    tx.tx_get("trail").unwrap(),
                    (!trail.is_empty()).then_some(trail.as_bytes()),
                    "{case}-{syntax}-{method}"
                );
                assert_eq!(
                    tx.tx_get("echo").unwrap(),
                    (!echo.is_empty()).then_some(echo.as_bytes())
                );
                let messages = tx.retained_messages();
                assert_eq!(messages.len(), if trail.is_empty() { 1 } else { 3 });
                let later = messages.iter().find(|m| m.rule_id == 315303).unwrap();
                assert_eq!(later.logdata.as_deref(), Some(trail));
                if !echo.is_empty() {
                    let consumer = messages.last().unwrap();
                    assert_eq!(consumer.rule_id, 315304);
                    assert_eq!(consumer.logdata.as_deref(), Some(echo));
                }
            }
        }
    }
}

#[test]
fn public_reduction_and_generated_target_spans_preserve_dot_alias() {
    let source = include_str!("../../../../verification/tx-dot-exclusion/original.conf");
    let rules = Engine.load(source).unwrap();
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.retained_messages().is_empty());
    }
    let source = "TX:/^[mk]/|!tX.Kiwi|ARGS_GET:pear";
    let targets = target_list::parse(source).unwrap();
    assert_eq!(targets.len(), 3);
    assert_eq!(targets[1].variable, "tX");
    assert_eq!(targets[1].selector, Some("Kiwi"));
    assert!(targets[1].excluded);
    assert_eq!(&source[targets[1].span.clone()], "!tX.Kiwi");
    // No unrelated family or positive-selector normalization is introduced.
    assert_eq!(
        target_list::parse("!ARGS_GET.pear").unwrap()[0].variable,
        "ARGS_GET.pear"
    );
    assert_eq!(
        target_list::parse("TX.Kiwi").unwrap()[0].variable,
        "TX.Kiwi"
    );
}
