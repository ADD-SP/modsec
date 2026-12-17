use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_query_chain_candidate_effects() {
    let cases = [
        (
            "starter",
            "/fruit?fruit=pears&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=plums&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=plums&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=apple&gate=plums",
            "hits=1;children=0;labels=seed-pears;childlabel=none;capture=pears",
            false,
        ),
        (
            "starter",
            "/fruit?fruit=apple&fruit=apple&gate=plums",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "starter",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "starter",
            "/fruit?fruit=pears&fruit=plums&gate=pears",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "starter",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=plums&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=plums&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-plums;childlabel=plums;capture=plums",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=apple&gate=plums",
            "hits=1;children=0;labels=seed-pears;childlabel=none;capture=pears",
            false,
        ),
        (
            "middle",
            "/fruit?fruit=apple&fruit=apple&gate=plums",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "middle",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "middle",
            "/fruit?fruit=pears&fruit=plums&gate=pears",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "middle",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=plums&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-plums;childlabel=plums;capture=plums",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=pears&gate=plums",
            "hits=2;children=1;labels=seed-pears-pears;childlabel=pears;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=plums&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-plums;childlabel=plums;capture=plums",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=apple&fruit=plums&gate=plums",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=apple&gate=plums",
            "hits=1;children=0;labels=seed-pears;childlabel=none;capture=pears",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=apple&fruit=apple&gate=plums",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "later_miss",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
        (
            "later_miss",
            "/fruit?fruit=pears&fruit=plums&gate=pears",
            "hits=2;children=1;labels=seed-plums-pears;childlabel=pears;capture=pears",
            true,
        ),
        (
            "later_miss",
            "/fruit",
            "hits=0;children=0;labels=seed;childlabel=none;capture=",
            false,
        ),
    ];
    for body_access in [false, true] {
        for fixture in ["starter", "middle", "later_miss"] {
            let source = match fixture {
                "starter" => include_str!("query_candidate_effects/starter.conf"),
                "middle" => include_str!("query_candidate_effects/middle.conf"),
                _ => include_str!("query_candidate_effects/later_miss.conf"),
            };
            let source = if body_access {
                source.replace("SecRequestBodyAccess Off", "SecRequestBodyAccess On")
            } else {
                source.to_string()
            };
            let rules = Engine.load(&source).unwrap();
            for &(name, uri, expected, chain) in &cases {
                if name != fixture {
                    continue;
                }
                let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let after = tx.messages().iter().find(|m| m.rule_id == 207902).unwrap();
                assert_eq!(after.logdata.as_deref(), Some(expected), "{fixture} {uri}");
                assert_eq!(
                    tx.messages().iter().filter(|m| m.rule_id == 207901).count(),
                    usize::from(chain),
                    "{fixture} {uri}"
                );
                for field in expected.split(';') {
                    let (key, value) = field.split_once('=').unwrap();
                    let key = if key == "capture" { "1" } else { key };
                    let actual = tx.tx_get(key).unwrap().unwrap_or_default();
                    assert_eq!(actual, value.as_bytes(), "{fixture} {uri} {key}");
                }
                let retained = tx.messages().to_vec();
                assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(&tx.messages()[..retained.len()], retained.as_slice());
                assert_eq!(
                    tx.messages().iter().filter(|m| m.rule_id == 207903).count(),
                    usize::from(body_access)
                );
                if body_access {
                    assert_eq!(
                        tx.messages().last().unwrap().logdata.as_deref(),
                        Some(expected)
                    );
                }
            }
        }
    }
}

#[test]
fn ordinary_query_chain_rejects_invalid_rule_source() {
    let error = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS_GET:fruit \"@rx [\" \"id:207904,phase:1,pass,chain\"\nSecRule TX.hits \"@eq 2\" \"pass\"\n",
        )
        .expect_err("malformed regular expression must be rejected during load");
    assert!(!error.to_string().is_empty());
}

#[test]
fn negated_query_chain_applies_effects_per_effectively_matching_candidate() {
    let source = "SecRuleEngine On\n\
        SecAction \"id:207910,phase:1,pass,nolog,setvar:tx.hits=0,setvar:tx.children=0,setvar:tx.labels=seed\"\n\
        SecRule ARGS_GET:fruit \"!@streq kiwi\" \"id:207911,phase:1,pass,log,msg:'root',logdata:'hits=%{tx.hits};children=%{tx.children};labels=%{tx.labels}',setvar:tx.hits=+1,setvar:'tx.labels=%{tx.labels}-%{MATCHED_VAR}',chain\"\n\
        SecRule TX:hits \"@eq 2\" \"chain\"\n\
        SecRule ARGS_GET:gate \"@streq open\" \"setvar:tx.children=+1\"\n\
        SecRule REQUEST_METHOD \"@streq GET\" \"id:207912,phase:1,pass,log,msg:'witness',logdata:'hits=%{tx.hits};children=%{tx.children};labels=%{tx.labels}'\n";
    let middle_source = source
        .replace(
            "SecRule ARGS_GET:fruit",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:207913,phase:1,nolog,chain\"\n        SecRule ARGS_GET:fruit",
        )
        .replace("phase:1,pass,log,msg:", "phase:1,log,msg:");
    for (variant, source) in [source, middle_source.as_str()].into_iter().enumerate() {
        let rules = Engine.load(source).unwrap();
        for (uri, expected, root_count) in [
            (
                "/fruit?fruit=skip&fruit=skip&gate=open",
                "hits=2;children=1;labels=seed-skip-skip",
                1,
            ),
            (
                "/fruit?fruit=kiwi&fruit=skip&gate=open",
                "hits=1;children=0;labels=seed-skip",
                0,
            ),
            (
                "/fruit?fruit=kiwi&fruit=kiwi&gate=open",
                "hits=0;children=0;labels=seed",
                0,
            ),
            (
                "/fruit?fruit=skip&fruit=kiwi&fruit=mango&gate=open",
                "hits=2;children=1;labels=seed-mango-skip",
                1,
            ),
            (
                "/fruit?fruit=mango&fruit=kiwi&fruit=skip&gate=open",
                "hits=2;children=1;labels=seed-skip-mango",
                1,
            ),
            (
                "/fruit?fruit=skip&fruit=skip&gate=closed",
                "hits=2;children=0;labels=seed-skip-skip",
                0,
            ),
            ("/fruit", "hits=0;children=0;labels=seed", 0),
            ("/fruit?fruit=", "hits=1;children=0;labels=seed-", 0),
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            tx.process_request_headers().unwrap();
            let root = tx
                .messages()
                .iter()
                .find(|m| m.rule_id == 207911 || m.rule_id == 207913);
            if variant == 0 {
                assert_eq!(root.is_some(), root_count == 1, "{uri}");
            }
            let witness = tx.messages().iter().find(|m| m.rule_id == 207912).unwrap();
            assert_eq!(witness.logdata.as_deref(), Some(expected), "{uri}");
        }
    }
}

#[test]
fn positive_pattern_selected_query_chain_updates_later_tx_state() {
    let source = r#"SecRuleEngine On
SecAction "id:207920,phase:1,pass,nolog,setvar:TX.seen=seed"
SecRule ARGS_GET:/^basket_/ "@streq MANGO" "id:207921,phase:1,pass,log,msg:'pattern-chain',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',chain"
SecRule REQUEST_METHOD "@streq GET" "setvar:TX.seen=%{MATCHED_VAR}"
SecRule TX:seen "@streq GET" "id:207922,phase:2,pass,log,msg:'later-tx',logdata:'%{TX.seen}'"
SecRule ARGS_GET:/^fruit_/ "@streq PEAR" "id:207923,phase:1,pass,log,msg:'other-family',chain"
SecRule REQUEST_METHOD "@streq GET" "setvar:TX.other=%{MATCHED_VAR}"
SecRule ARGS_GET:/^basket_/ "@streq PLUM" "id:207924,phase:1,pass,nolog,setvar:TX.simple=%{MATCHED_VAR}"
"#;
    let rules = Engine.load(source).unwrap();
    for (uri, chain, other) in [
        ("/fruit?basket_02=MANGO&basket_11=PLUM", 1, 0),
        ("/fruit?basket_02=LYCHEE&basket_11=PLUM", 0, 0),
        ("/fruit?fruit_02=PEAR", 0, 1),
        ("/fruit?crate=MANGO", 0, 0),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{uri}"
        );
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 207921).count(),
            chain,
            "{uri}"
        );
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 207923).count(),
            other,
            "{uri}"
        );
        let simple = if uri.contains("basket_11=PLUM") {
            Some(b"PLUM".as_slice())
        } else {
            None
        };
        assert_eq!(
            tx.tx_get("simple").unwrap().as_ref().map(Vec::as_slice),
            simple,
            "{uri}"
        );
        let expected = if chain == 1 {
            Some(b"GET".as_slice())
        } else {
            Some(b"seed".as_slice())
        };
        assert_eq!(
            tx.tx_get("seen").unwrap().as_ref().map(Vec::as_slice),
            expected,
            "{uri}"
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Continue,
            "{uri}"
        );
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 207922).count(),
            chain,
            "{uri}"
        );
        if chain == 1 {
            assert_eq!(
                tx.messages()
                    .iter()
                    .find(|m| m.rule_id == 207921)
                    .unwrap()
                    .logdata
                    .as_deref(),
                Some("REQUEST_METHOD=GET"),
                "{uri}"
            );
            assert_eq!(
                tx.messages()
                    .iter()
                    .find(|m| m.rule_id == 207922)
                    .unwrap()
                    .logdata
                    .as_deref(),
                Some("GET"),
                "{uri}"
            );
        }
    }
}
