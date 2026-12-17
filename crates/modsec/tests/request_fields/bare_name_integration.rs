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
