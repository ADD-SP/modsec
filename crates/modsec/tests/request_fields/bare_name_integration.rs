use modsec::{Engine, Outcome, Request};

#[test]
fn bare_name_replay_coexists_with_mixed_starter_and_whole_tx_retained_slots() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/args-names-effects/integration/fruit.conf"
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(
            b"Salak",
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava",
        ));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        for (key, value) in [
            ("hits", "3"),
            ("mixed", "2"),
            ("whole", "yes"),
            ("rounds", "2"),
            ("child", "1"),
        ] {
            assert_eq!(tx.tx_get(key).unwrap(), Some(value.as_bytes()), "{key}");
        }
        let messages = tx.messages();
        assert_eq!(
            messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [239302, 239303, 239304, 239305, 239305]
        );
        assert_eq!(
            messages[0].logdata.as_deref(),
            Some("ARGS_NAMES:nashi=nashi")
        );
        assert_eq!(messages[1].logdata.as_deref(), Some("REQUEST_METHOD=Salak"));
        assert_eq!(
            messages[2].logdata.as_deref(),
            Some("TX:saved=ARGS_NAMES:nashi")
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some(
                "3|ARGS_NAMES:nashi|seed/ARGS_NAMES:Nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi"
            )
        );
    }
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/grove?pear=fig"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("hits").unwrap(), Some(b"0".as_slice()));
    assert_eq!(fresh.tx_get("saved").unwrap(), None);
    assert!(fresh.messages().is_empty());
}

#[test]
fn bare_name_order_coexists_with_latest_main_scalar_uri_starter_slots() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/args-names-effects/latest-main/combined.conf"
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(
            b"Salak",
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava",
        ));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [239302, 239303, 239304, 239305, 239305, 239307, 239307]
        );
        assert_eq!(tx.messages()[5].logdata.as_deref(), Some("1:/grove"));
        assert_eq!(tx.messages()[6].logdata.as_deref(), Some("2:/grove"));
        for (key, value) in [
            ("hits", "3"),
            ("mixed", "2"),
            ("uri_rounds", "2"),
            ("uri_child", "1"),
        ] {
            assert_eq!(tx.tx_get(key).unwrap(), Some(value.as_bytes()), "{key}");
        }
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().last().unwrap().logdata.as_deref(),
            Some("2|1|ARGS_NAMES:nashi")
        );
    }
    // A fresh lowercase URI has one starter success even with a closed child gate.
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/grove?pear=fig"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("uri_rounds").unwrap(), Some(b"1".as_slice()));
    assert_eq!(fresh.tx_get("uri_child").unwrap(), None);
    assert_eq!(fresh.tx_get("saved").unwrap(), None);
    assert_eq!(
        fresh
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [239307]
    );
}

#[test]
fn bare_name_order_preserves_integrated_interior_rounds_and_whole_tx_identity() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/args-names-effects/main-350a14e/combined.conf"
        ))
        .unwrap();
    for method in [b"Salak".as_slice(), b"GET", b"Salak"] {
        let uri = if method == b"Salak" {
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava".as_slice()
        } else {
            b"/grove?pear=fig".as_slice()
        };
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == b"Salak" {
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [
                    239302, 239303, 239304, 239305, 239305, 239307, 239307, 239310, 239310, 239310,
                    239312, 239313
                ]
            );
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some("ARGS_NAMES:nashi=nashi")
            );
            assert_eq!(tx.messages()[7].message, None);
            assert_eq!(tx.messages()[8].logdata, None);
            assert_eq!(tx.messages()[9].logdata.as_deref(), Some("2|yes"));
            assert_eq!(tx.messages()[10].logdata.as_deref(), Some("TX:mango|kiwi"));
            assert_eq!(tx.messages()[11].logdata.as_deref(), Some("TX:echo|kiwi"));
            for (key, value) in [
                ("interior", "2"),
                ("leaf", "yes"),
                ("echo", "kiwi"),
                ("hits", "3"),
            ] {
                assert_eq!(tx.tx_get(key).unwrap(), Some(value.as_bytes()), "{key}");
            }
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some("2|1|ARGS_NAMES:nashi")
            );
        } else {
            assert_eq!(tx.tx_get("interior").unwrap(), Some(b"0".as_slice()));
            for key in ["leaf", "echo", "saved", "mango"] {
                assert_eq!(tx.tx_get(key).unwrap(), None, "{key}");
            }
            assert_eq!(tx.tx_get("1").unwrap(), Some(b"/grove".as_slice()));
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [239307]
            );
        }
    }
}

#[test]
fn bare_name_order_preserves_standalone_uri_rounds_and_cumulative_context() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/args-names-effects/main-86a3e63/combined.conf"
        ))
        .unwrap();
    for method in [b"Salak".as_slice(), b"GET", b"Salak"] {
        let uri = if method == b"Salak" {
            b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava".as_slice()
        } else {
            b"/grove?pear=fig".as_slice()
        };
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == b"Salak" {
            let messages = tx.messages();
            assert_eq!(
                messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [
                    239302, 239303, 239304, 239305, 239305, 239307, 239307, 239310, 239310, 239310,
                    239312, 239313, 239314, 239314
                ]
            );
            assert_eq!(messages[7].message, None);
            assert_eq!(messages[8].logdata, None);
            assert_eq!(messages[9].logdata.as_deref(), Some("2|yes"));
            assert_eq!(messages[10].logdata.as_deref(), Some("TX:mango|kiwi"));
            assert_eq!(messages[11].logdata.as_deref(), Some("TX:echo|kiwi"));
            assert_eq!(
                messages[12].logdata.as_deref(),
                Some("1|Medlar|ARGS_NAMES:nashi")
            );
            assert_eq!(
                messages[13].logdata.as_deref(),
                Some("2|medlar|ARGS_NAMES:nashi")
            );
            assert_eq!(tx.tx_get("solo").unwrap(), Some(b"2".as_slice()));
            assert_eq!(tx.tx_get("1").unwrap(), Some(b"medlar".as_slice()));
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some("2|medlar|kiwi|ARGS_NAMES:nashi")
            );
        } else {
            for key in ["solo", "saved", "echo"] {
                assert_eq!(tx.tx_get(key).unwrap(), None, "{key}");
            }
            assert_eq!(tx.tx_get("1").unwrap(), Some(b"/grove".as_slice()));
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [239307]
            );
        }
    }
}

#[test]
fn bare_name_order_preserves_plural_identity_empty_tx_and_terminal_metadata() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/args-names-effects/main-f23f562/combined.conf"
        ))
        .unwrap();
    for positive in [true, false, true] {
        let (method, uri) = if positive {
            (
                b"Salak".as_slice(),
                b"/grove?Nectarine=pear&nashi=fig&nectarine=plum&basket=Medlar&harvest=Guava"
                    .as_slice(),
            )
        } else {
            (b"GET".as_slice(), b"/grove?pear=fig".as_slice())
        };
        let mut tx = rules.transaction(Request::with_uri(method, uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if positive {
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [
                    239302, 239303, 239304, 239305, 239305, 239307, 239307, 239310, 239310, 239310,
                    239312, 239313, 239314, 239314, 239316, 239320
                ]
            );
            assert_eq!(
                tx.messages()[14].logdata.as_deref(),
                Some("MATCHED_VARS:ARGS_GET:basket|Medlar")
            );
            let terminal = &tx.messages()[15];
            assert_eq!(terminal.accuracy, Some(4));
            assert_eq!(terminal.logdata.as_deref(), Some("ARGS_NAMES:nashi|nashi"));
            assert_eq!(tx.tx_get("hits").unwrap(), Some(b"3".as_slice()));
            assert_eq!(tx.tx_get("echo").unwrap(), Some(b"kiwi".as_slice()));
            assert_eq!(
                tx.tx_get("trace").unwrap(),
                Some(b"seed/ARGS_NAMES:Nectarine/ARGS_NAMES:nectarine/ARGS_NAMES:nashi".as_slice())
            );
        } else {
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [239307]
            );
            for key in ["plural", "echo", "saved"] {
                assert_eq!(tx.tx_get(key).unwrap(), None, "{key}");
            }
        }
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        if positive {
            assert_eq!(
                tx.messages().last().unwrap().logdata.as_deref(),
                Some("TX:plural|MATCHED_VARS:ARGS_GET:basket")
            );
        }
        // The empty negative selector never matches, and the terminal metadata
        // token owns both its nolog suffix and the later SecAction declaration.
        assert!(
            !tx.messages()
                .iter()
                .any(|m| [239318, 239321].contains(&m.rule_id))
        );
    }
}
