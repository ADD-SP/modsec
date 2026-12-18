use modsec::{Engine, Outcome, Request};

const FRUIT: &str = include_str!("../../../../verification/whole-tx/fruit.conf");

#[test]
fn whole_tx_values_actions_later_reads_and_transaction_isolation() {
    let rules = Engine.load(FRUIT).unwrap();
    for method in [b"POST".as_slice(), b"GET", b"POST"] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
        println!(
            "method={} messages={ids:?}",
            String::from_utf8_lossy(method)
        );
        if method == b"POST" {
            assert_eq!(ids, [248002, 248003, 248005, 248006, 248007]);
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("TX:apple|pear"));
            assert_eq!(tx.messages()[1].logdata.as_deref(), Some("TX:plum|guava"));
            assert_eq!(tx.tx_get("later").unwrap(), Some(b"melon".as_slice()));
            let all = tx.readback(b"TX").unwrap().unwrap();
            assert_eq!(all.len(), 3);
        } else {
            assert_eq!(ids, [248008]);
            assert_eq!(tx.tx_get("later").unwrap(), None);
            assert!(tx.readback(b"TX").unwrap().unwrap().is_empty());
        }
    }
}

#[test]
fn whole_tx_empty_collection_and_transformed_values() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/whole-tx/boundary.conf"
        ))
        .unwrap();
    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert!(empty.messages().is_empty());
    let mut assigned = rules.transaction(Request::with_uri(b"POST", b"/fruit"));
    assert_eq!(
        assigned.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        assigned
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [248010, 248011, 248012]
    );
    assert_eq!(assigned.tx_get("apple").unwrap(), Some(b"PEAR".as_slice()));
}

#[test]
fn whole_tx_actual_record_rules_fixture_is_loadable_and_empty_collection_is_safe() {
    // Keep the originally reported pair intact: the second condition is a
    // whole-TX collection target with implicit phase and no explicit action.
    let rules = Engine
        .load(
            "secruleengine On\n\
             secrule REQUEST_HEADERS \"@contains PHPSESSID\" \"id:1,t:lowercase,t:none,msg:'This is a test, %{REQUEST_HEADERS:Accept}%'\"\n\
             secrule TX \"@contains to_test\" \"id:2,t:lowercase,t:none\"\n",
        )
        .unwrap();
    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert!(empty.messages().is_empty());

    let headers = [modsec::Header {
        name: b"Cookie",
        value: b"PHPSESSID=to_test",
    }];
    let mut populated = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(
        populated.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let ids: Vec<_> = populated
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert_eq!(ids, [1]);
}

#[test]
fn whole_tx_does_not_admit_invalid_selectors_or_actions() {
    for target in ["TX:", "TX.", "TX:/"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {target} \"@streq pear\" \"id:248020,phase:1,pass\"\n"
                ))
                .is_err(),
            "{target}"
        );
    }
    assert!(
        Engine
            .load("SecRule TX \"@streq pear\" \"id:248021,phase:1,pass,fruitAction\"\n")
            .is_err()
    );
}

#[test]
fn whole_tx_multiple_matches_retain_final_logdata_without_changing_action_replay() {
    for (label, input, expected) in [
        (
            "multiple",
            include_str!("../../../../verification/whole-tx-logdata/multiple.conf"),
            "apricot",
        ),
        (
            "repeated",
            include_str!("../../../../verification/whole-tx-logdata/repeated.conf"),
            "pear",
        ),
        (
            "single",
            include_str!("../../../../verification/whole-tx-logdata/single.conf"),
            "apricot",
        ),
        (
            "empty",
            include_str!("../../../../verification/whole-tx-logdata/empty.conf"),
            "",
        ),
    ] {
        let rules = Engine.load(input).unwrap();
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            println!(
                "case={label} method={} messages={:?} echo={:?}",
                String::from_utf8_lossy(method),
                tx.messages(),
                tx.tx_get("echo").unwrap()
            );
            if method == b"POST" {
                assert_eq!(
                    tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                    [249602, 249603]
                );
                assert_eq!(
                    tx.messages()[0].logdata.as_deref(),
                    Some(format!("TX:fig|{expected}").as_str()),
                    "{label}"
                );
                assert_eq!(
                    tx.messages()[1].logdata.as_deref(),
                    Some(format!("TX:echo|{expected}").as_str()),
                    "{label}"
                );
                assert_eq!(
                    tx.tx_get("echo").unwrap(),
                    Some(expected.as_bytes()),
                    "{label}"
                );
            } else {
                assert!(tx.messages().is_empty());
                assert!(tx.readback(b"TX").unwrap().unwrap().is_empty());
            }
        }
    }
}

#[test]
fn whole_tx_distinct_names_follow_native_bucket_groups_not_lexical_sort() {
    for (label, input, name, value) in [
        (
            "public",
            include_str!("../../../../verification/whole-tx-identity/public.conf"),
            "mango",
            "kiwi",
        ),
        (
            "reverse",
            include_str!("../../../../verification/whole-tx-identity/reverse.conf"),
            "plum",
            "guava",
        ),
        (
            "collision",
            include_str!("../../../../verification/whole-tx-identity/collision.conf"),
            "fig",
            "apricot",
        ),
        (
            "update",
            include_str!("../../../../verification/whole-tx-identity/update.conf"),
            "mango",
            "kiwi",
        ),
        (
            "recreate",
            include_str!("../../../../verification/whole-tx-identity/recreate.conf"),
            "plum",
            "pear",
        ),
    ] {
        let rules = Engine.load(input).unwrap();
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/fruit"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            println!(
                "case={label} method={} messages={:?} echo={:?}",
                String::from_utf8_lossy(method),
                tx.messages(),
                tx.tx_get("echo").unwrap()
            );
            if method == b"POST" {
                assert_eq!(
                    tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                    [249612, 249613],
                    "{label}"
                );
                assert_eq!(
                    tx.messages()[0].logdata.as_deref(),
                    Some(format!("TX:{name}|{value}").as_str()),
                    "{label}"
                );
                assert_eq!(
                    tx.messages()[1].logdata.as_deref(),
                    Some(format!("TX:echo|{value}").as_str()),
                    "{label}"
                );
                assert_eq!(
                    tx.tx_get("echo").unwrap(),
                    Some(value.as_bytes()),
                    "{label}"
                );
            } else {
                assert!(tx.messages().is_empty(), "{label}");
                assert!(tx.readback(b"TX").unwrap().unwrap().is_empty(), "{label}");
            }
        }
    }
}
