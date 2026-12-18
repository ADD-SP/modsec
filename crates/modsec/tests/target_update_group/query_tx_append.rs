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
