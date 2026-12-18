use modsec::{Engine, LoadErrorKind, Outcome, Request};

const BASE: &str = include_str!("../../../../verification/gaps/T2681-query-tx-append/base.conf");

#[test]
fn ordinary_query_tx_addition_preserves_original_plural_and_replays_assignments() {
    for (source, uri, expected_count, name, value, names, values) in [
        (
            "maple",
            "/plants?tree=cedar",
            "2",
            "TX:LeAf",
            "maple",
            "ARGS_GET:tree",
            "cedar",
        ),
        (
            "maple",
            "/plants?tree=birch",
            "1",
            "TX:LeAf",
            "maple",
            "TX:LeAf",
            "maple",
        ),
        (
            "birch",
            "/plants?tree=cedar",
            "1",
            "ARGS_GET:tree",
            "cedar",
            "ARGS_GET:tree",
            "cedar",
        ),
        (
            "maple", "/plants", "1", "TX:LeAf", "maple", "TX:LeAf", "maple",
        ),
    ] {
        let config = BASE.replace("TX.leaf=maple", &format!("TX.leaf={source}"))
            + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        for (key, expected) in [
            ("leaf", source),
            ("hit", expected_count),
            ("name", name),
            ("value", value),
            ("names", names),
            ("values", values),
        ] {
            assert_eq!(
                tx.tx_get(key).unwrap(),
                Some(expected.as_bytes()),
                "{uri}: {key}"
            );
        }
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(tx.messages()[0].rule_id, 268101);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some(format!("{name}|{value}|{names}|{values}").as_str())
        );
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some(format!("{source}|{expected_count}|{name}|{value}|{names}|{values}").as_str())
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("hit").unwrap(), Some(expected_count.as_bytes()));
    }
}

#[test]
fn query_tx_addition_control_missing_empty_and_transaction_isolation() {
    for source in [
        BASE.to_owned(),
        BASE.to_owned() + "SecRuleUpdateTargetByMsg other-label TX:leaf\n",
    ] {
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/plants?tree=birch"));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
        assert_eq!(tx.tx_get("hit").unwrap(), None);
    }
    for assignment in [
        "",
        "SecAction \"id:268100,phase:1,pass,nolog,setvar:TX.leaf=%{TX.absent}\"\n",
    ] {
        let source = BASE
            .lines()
            .filter(|line| !line.starts_with("SecAction"))
            .collect::<Vec<_>>()
            .join("\n");
        let config =
            format!("{assignment}{source}\nSecRuleUpdateTargetByMsg \"plant-label\" \"TX:leaf\"\n");
        let rules = Engine.load(&config).unwrap();
        for uri in [
            b"/plants?tree=cedar".as_slice(),
            b"/plants?tree=birch",
            b"/plants?tree=cedar",
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
            tx.process_request_headers().unwrap();
            if uri.ends_with(b"cedar") {
                assert_eq!(tx.tx_get("hit").unwrap(), Some(b"1".as_slice()));
                assert_eq!(tx.messages().len(), 2);
            } else {
                assert_eq!(tx.tx_get("hit").unwrap(), None);
                assert!(tx.messages().is_empty());
            }
        }
    }
}

#[test]
fn query_tx_additions_keep_order_and_snapshot_values_for_action_replay() {
    let config = BASE.to_owned()
        + concat!(
            "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n",
            "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n",
        );
    let rules = Engine.load(&config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/plants?tree=cedar"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("hit").unwrap(), Some(b"3".as_slice()));
    assert_eq!(tx.tx_get("name").unwrap(), Some(b"TX:LeAf".as_slice()));
    assert_eq!(
        tx.tx_get("names").unwrap(),
        Some(b"ARGS_GET:tree".as_slice())
    );
}

#[test]
fn query_tx_addition_keeps_unsupported_forms_explicit() {
    for target in [
        "TX",
        "TX:/leaf/",
        "&TX:leaf",
        "!TX:leaf",
        "TX:leaf|TX:other",
        "TX:leaf-name",
    ] {
        let error = Engine
            .load(&(BASE.to_owned() + &format!("SecRuleUpdateTargetByMsg plant-label {target}\n")))
            .unwrap_err();
        assert_eq!(
            error.kind(),
            LoadErrorKind::Unsupported,
            "{target}: {error}"
        );
    }
    for original in ["REQUEST_METHOD", "TX:leaf", "&ARGS_GET:tree"] {
        assert!(
            Engine
                .load(
                    &(BASE.replace("ARGS_GET:tree", original)
                        + "SecRuleUpdateTargetByMsg plant-label TX:leaf\n")
                )
                .is_err()
        );
    }
    for change in [
        BASE.replace("phase:1,pass,log", "phase:1,pass,log,multiMatch"),
        BASE.replace("@rx ^(maple|cedar)$", "!@rx ^(maple|cedar)$"),
    ] {
        assert_eq!(
            Engine
                .load(&(change + "SecRuleUpdateTargetByMsg plant-label TX:leaf\n"))
                .unwrap_err()
                .kind(),
            LoadErrorKind::Unsupported
        );
    }
}

#[test]
fn query_pattern_tx_addition_preserves_repeated_original_metadata() {
    for (leaf, expected_hit, expected_name, expected_value) in [
        ("maple", "3", "TX:LeAf", "maple"),
        ("birch", "2", "ARGS_GET:tree", "maple"),
    ] {
        let config = BASE
            .replace("ARGS_GET:tree", "ARGS_GET:/^tree$/")
            .replace("TX.leaf=maple", &format!("TX.leaf={leaf}"))
            + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/plants?tree=cedar&tree=maple"));
        tx.process_request_headers().unwrap();
        for (key, expected) in [
            ("hit", expected_hit),
            ("name", expected_name),
            ("value", expected_value),
            ("names", "ARGS_GET:tree"),
            ("values", "cedar"),
        ] {
            assert_eq!(
                tx.tx_get(key).unwrap(),
                Some(expected.as_bytes()),
                "{leaf} {key}"
            );
        }
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some(format!("{expected_name}|{expected_value}|ARGS_GET:tree|cedar").as_str())
        );
    }
}

#[test]
fn query_tx_append_literal_key_class_and_case_lookup_match_native() {
    // Native accepts numeric and leading-digit members as well as ordinary
    // identifiers; lookup folds case, while metadata keeps the update spelling.
    for key in ["0", "7leaf", "_leaf", "LeAf"] {
        for assigned in [key.to_owned(), key.to_ascii_uppercase()] {
            let config = BASE
                .replace("TX.leaf=maple", &format!("TX.{assigned}=maple"))
                .replace("%{TX.leaf}", &format!("%{{TX.{key}}}"))
                + &format!("SecRuleUpdateTargetByMsg plant-label TX:{key}\n");
            let rules = Engine.load(&config).unwrap();
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/plants?tree=birch"));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.tx_get(key).unwrap(), Some(b"maple".as_slice()));
            assert_eq!(tx.tx_get("hit").unwrap(), Some(b"1".as_slice()));
            assert_eq!(
                tx.tx_get("name").unwrap(),
                Some(format!("TX:{key}").as_bytes())
            );
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(
                tx.messages()[1].logdata.as_deref(),
                Some(format!("maple|1|TX:{key}|maple|TX:{key}|maple").as_str())
            );
        }
    }
}

#[test]
fn query_tx_append_resolves_after_prior_selector_assignments() {
    for (selector, trace, value, plural) in [
        ("tree", "/cedar/cedar/maple", "maple", "cedar"),
        ("/^tree$/", "/maple/cedar/cedar", "cedar", "maple"),
    ] {
        let config = BASE
            .replace("ARGS_GET:tree", &format!("ARGS_GET:{selector}"))
            .replace(
                "setvar:TX.hit=+1,",
                "setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR},setvar:TX.leaf=birch,setvar:TX.hit=+1,",
            )
            .replace("logdata:'%{TX.leaf}|", "logdata:'%{TX.trace}|%{TX.leaf}|")
            + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\nSecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
        let rules = Engine.load(&config).unwrap();
        for (uri, expected_trace, count, name, value, names, plural) in [
            (
                "/plants?tree=maple&tree=cedar&tree=cedar",
                trace,
                "3",
                "ARGS_GET:tree",
                value,
                "ARGS_GET:tree",
                plural,
            ),
            (
                "/plants?tree=birch",
                "/maple",
                "1",
                "TX:LeAf",
                "maple",
                "TX:LeAf",
                "maple",
            ),
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.tx_get("trace").unwrap(), Some(expected_trace.as_bytes()));
            assert_eq!(tx.tx_get("hit").unwrap(), Some(count.as_bytes()));
            assert_eq!(tx.tx_get("leaf").unwrap(), Some(b"birch".as_slice()));
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(
                tx.messages()[1].logdata.as_deref(),
                Some(
                    format!("{expected_trace}|birch|{count}|{name}|{value}|{names}|{plural}")
                        .as_str()
                )
            );
        }
    }
}

#[test]
fn query_tx_append_replays_captures_before_next_selector_resolution() {
    for (selector, value, plural) in [("tree", "maple", "cedar"), ("/^tree$/", "cedar", "maple")] {
        let config = BASE
            .replace("ARGS_GET:tree", &format!("ARGS_GET:{selector}"))
            .replace(
                "setvar:TX.hit=+1,",
                "capture,setvar:TX.leaf=%{TX.1},setvar:TX.hit=+1,",
            )
            + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\nSecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::with_uri(
            b"GET",
            b"/plants?tree=maple&tree=cedar&tree=cedar",
        ));
        tx.process_request_headers().unwrap();
        for key in ["leaf", "1", "value"] {
            assert_eq!(
                tx.tx_get(key).unwrap(),
                Some(value.as_bytes()),
                "{selector} {key}"
            );
        }
        assert_eq!(tx.tx_get("hit").unwrap(), Some(b"5".as_slice()));
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some(format!("{value}|5|TX:LeAf|{value}|ARGS_GET:tree|{plural}").as_str())
        );
    }
}

#[test]
fn query_tx_append_multiple_rules_take_fresh_transaction_snapshots() {
    let config = BASE.replace(
        "SecRule TX:hit",
        &format!(
            "SecAction \"id:268103,phase:1,pass,nolog,setvar:TX.leaf=cedar\"\n{}\nSecRule TX:hit",
            BASE.lines().nth(2).unwrap().replace("268101", "268104")
        ),
    ) + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\nSecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
    let rules = Engine.load(&config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/plants?tree=cedar&tree=maple&tree=cedar",
    ));
    tx.process_request_headers().unwrap();
    let messages: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| {
            (
                message.rule_id,
                message.message.as_deref(),
                message.logdata.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        messages,
        [
            (
                268101,
                Some("plant-label"),
                Some("TX:LeAf|maple|ARGS_GET:tree|cedar")
            ),
            (
                268104,
                Some("plant-label"),
                Some("TX:LeAf|cedar|ARGS_GET:tree|cedar")
            ),
            (
                268102,
                Some("readback"),
                Some("cedar|10|TX:LeAf|cedar|ARGS_GET:tree|cedar")
            ),
        ]
    );
    assert_eq!(tx.tx_get("hit").unwrap(), Some(b"10".as_slice()));
}

#[test]
fn query_tx_append_selector_local_plural_snapshots_feed_later_tx() {
    for (selector, value) in [
        ("ARGS_GET:tree|ARGS_GET:flower", "cedar"),
        ("\"ARGS_GET:/./\"", "maple"),
    ] {
        let config = BASE.replace("ARGS_GET:tree", selector).replace(
            "setvar:TX.hit=+1,",
            "setvar:TX.leaf=%{MATCHED_VARS},setvar:TX.hit=+1,",
        ) + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\nSecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
        let rules = Engine.load(&config).unwrap();
        let mut tx = rules.transaction(Request::with_uri(
            b"GET",
            b"/plants?tree=maple&tree=cedar&flower=cedar",
        ));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("leaf").unwrap(), Some(value.as_bytes()));
        assert_eq!(tx.tx_get("hit").unwrap(), Some(b"5".as_slice()));
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some(format!("{value}|5|TX:LeAf|{value}|ARGS_GET:tree|{value}").as_str())
        );
    }
    // Only ordinary built-in TX assignments can be planned without invoking
    // extension callbacks or committing unrelated persistent collection effects.
    let config = BASE.replace("setvar:TX.name=", "setvar:RESOURCE.name=")
        + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
    assert_eq!(
        Engine.load(&config).unwrap_err().kind(),
        LoadErrorKind::Unsupported
    );
}

#[test]
fn query_tx_append_pattern_groups_interleaved_original_occurrences() {
    let config = BASE
        .replace("ARGS_GET:tree", "ARGS_GET:/./")
        .replace(
            "setvar:TX.hit=+1,",
            "setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR},setvar:TX.leaf=birch,setvar:TX.hit=+1,",
        )
        .replace("logdata:'%{TX.leaf}|", "logdata:'%{TX.trace}|%{TX.leaf}|")
        + "SecRuleUpdateTargetByMsg plant-label TX:LeAf\nSecRuleUpdateTargetByMsg plant-label TX:LeAf\n";
    let rules = Engine.load(&config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/plants?tree=maple&flower=maple&tree=cedar",
    ));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.tx_get("trace").unwrap(),
        Some(b"/maple/cedar/maple".as_slice())
    );
    assert_eq!(tx.tx_get("hit").unwrap(), Some(b"3".as_slice()));
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:flower|maple|ARGS_GET:tree|maple")
    );
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("/maple/cedar/maple|birch|3|ARGS_GET:flower|maple|ARGS_GET:tree|maple")
    );
}
