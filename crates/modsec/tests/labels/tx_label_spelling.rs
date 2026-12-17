use modsec::{Engine, Outcome, Request};

#[test]
fn first_created_spelling_survives_case_only_updates_in_rule_projections() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/tx-label-spelling/garden.conf"
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let actual: Vec<_> = tx
            .messages()
            .iter()
            .map(|m| (m.rule_id, m.logdata.as_deref()))
            .collect();
        println!("garden {actual:?}");
        assert_eq!(
            actual,
            [
                (256302, Some("TX:mint=leaf")),
                (256304, Some("TX:mint=leaf")),
                (256305, Some("TX:Rose=bloom")),
                (256306, Some("TX:ROSE=bloom")),
                (256307, Some("bloom|bloom|leaf")),
            ]
        );
        assert_eq!(tx.tx_get("rose").unwrap(), Some(b"bloom".as_slice()));
        // Host readback is a normalized keyed view, not rule evaluation.
        let view = tx.readback(b"TX").unwrap().unwrap();
        assert_eq!(
            view.iter().map(|v| v.key.unwrap()).collect::<Vec<_>>(),
            [b"mint".as_slice(), b"rose"]
        );
    }
}

#[test]
fn selected_labels_actions_order_and_later_reads_agree_for_garden_variants() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/tx-label-spelling/"
    );
    for (case, path, final_name, value) in [
        ("single", ">TX:Rose", "Rose", "petal"),
        ("update", ">TX:Rose", "Rose", "petal"),
        ("case", ">TX:Rose", "Rose", "petal"),
        ("lower", ">TX:rose", "rose", "petal"),
        ("reverse", ">TX:rOSE", "rOSE", "petal"),
        ("recreate", ">TX:rOSE", "rOSE", "petal"),
        ("pair", ">TX:Rose>TX:mint", "mint", "petal"),
        ("collision", ">TX:Rose>TX:sore>TX:mint", "mint", "petal"),
        (
            "folded-collision",
            ">TX:Rose>TX:SoRe>TX:mint",
            "mint",
            "petal",
        ),
        ("bare", ">TX:Rose", "Rose", "petal"),
        ("relative", ">TX:Rose", "Rose", "2"),
    ] {
        for kind in ["whole", "pattern"] {
            let source = std::fs::read_to_string(format!("{root}{case}-{kind}.conf")).unwrap();
            let rules = Engine.load(&source).unwrap();
            for method in [b"POST".as_slice(), b"GET", b"POST"] {
                let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                if method == b"GET" {
                    assert!(tx.messages().is_empty(), "{case}-{kind}");
                    assert!(tx.readback(b"TX").unwrap().unwrap().is_empty());
                    continue;
                }
                let messages = tx.messages();
                assert_eq!(
                    messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                    [256311, 256312]
                );
                assert_eq!(
                    messages[0].logdata.as_deref(),
                    Some(format!("TX:{final_name}={value}").as_str()),
                    "{case}-{kind}"
                );
                assert_eq!(
                    messages[1].logdata.as_deref(),
                    Some(format!("stem{path}|{value}|{value}").as_str()),
                    "{case}-{kind}"
                );
                assert_eq!(tx.tx_get("rOsE").unwrap(), Some(value.as_bytes()));
            }
        }
    }
}

#[test]
fn mixed_case_labels_do_not_relax_host_identifier_validation() {
    let mut state = modsec::state::TransactionState::default();
    state.set("TX.Rose", "petal").unwrap();
    state.set_bytes("rOSE", b"bloom".to_vec()).unwrap();
    assert_eq!(state.get("ROSE").unwrap(), Some(b"bloom".as_slice()));
    assert_eq!(state.remove("rose").unwrap(), Some(b"bloom".to_vec()));
    assert_eq!(state.get("Rose").unwrap(), None);
    for invalid in ["", "TX.", "rose leaf"] {
        assert!(state.set(invalid, "petal").is_err());
        assert!(state.get(invalid).is_err());
    }
}

#[test]
fn native_default_caseless_patterns_preserve_explicit_sensitive_controls() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/tx-label-spelling/"
    );
    for (case, selected) in [
        ("lower-upper-pattern", Some("rose")),
        ("mixed-lower-pattern", Some("Rose")),
        ("insensitive-pattern", Some("Rose")),
        ("sensitive-hit-pattern", Some("Rose")),
        ("sensitive-miss-pattern", None),
        ("lower-sensitive-miss-pattern", None),
    ] {
        let source = std::fs::read_to_string(format!("{root}{case}.conf")).unwrap();
        let rules = Engine.load(&source).unwrap();
        for method in [b"POST".as_slice(), b"GET", b"POST"] {
            let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            if method == b"GET" {
                assert!(tx.messages().is_empty(), "{case}");
                continue;
            }
            let actual: Vec<_> = tx
                .messages()
                .iter()
                .map(|message| (message.rule_id, message.logdata.clone()))
                .collect();
            let mut expected = Vec::new();
            let mut path = "stem".to_owned();
            if let Some(label) = selected {
                expected.push((256311, Some(format!("TX:{label}=petal"))));
                path.push_str(&format!(">TX:{label}"));
            }
            expected.push((256312, Some(format!("{path}|petal|petal"))));
            assert_eq!(actual, expected, "{case}");
            assert_eq!(tx.tx_get("ROSE").unwrap(), Some(b"petal".as_slice()));
        }
    }
}
