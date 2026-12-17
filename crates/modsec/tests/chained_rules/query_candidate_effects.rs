use modsec::{Engine, Outcome, Request};

#[test]
#[ignore = "Open gap: interior query-member multiMatch propagation is measured to differ from native v3.0.17; retained as a regression witness, not a claimed pass."]
fn interior_query_chain_multi_match_remains_an_open_native_difference() {
    let source = "SecRuleEngine On\n\
        SecAction \"id:207920,phase:1,pass,nolog,setvar:tx.n=0\"\n\
        SecRule REQUEST_METHOD \"@streq GET\" \"id:2079201,phase:1,pass,nolog,chain\"\n\
        SecRule ARGS_GET:fruit \"@rx ^(Guava|guava)$\" \"id:207921,phase:1,log,msg:parent,logdata:'n=%{TX.n};capture=%{TX.1}',capture,multiMatch,t:none,t:lowercase,setvar:tx.n=+1,chain\"\n\
        SecRule ARGS_GET:gate \"@streq open\" \"id:207922,phase:1,log,msg:child,logdata:'n=%{TX.n};capture=%{TX.1}'\"\n\
        SecRule REQUEST_METHOD \"@streq GET\" \"id:207923,phase:1,pass,log,msg:witness,logdata:'n=%{TX.n};capture=%{TX.1}'\n";
    let rules = Engine.load(source).unwrap();

    for (uri, gate_opens) in [
        ("/fruit?fruit=Guava&gate=closed", false),
        ("/fruit?fruit=Guava&fruit=guava&gate=closed", false),
        ("/fruit?fruit=Guava&gate=open", true),
        ("/fruit?fruit=Guava&fruit=guava&gate=open", true),
        ("/fruit?fruit=plum&gate=open", true),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{uri}"
        );
        let parents: Vec<_> = tx
            .messages()
            .iter()
            .filter(|m| m.rule_id == 207921)
            .collect();
        let expected_parent_rounds = if uri.contains("fruit=Guava&fruit=guava") {
            2
        } else if uri.contains("fruit=Guava") {
            1
        } else {
            0
        };
        assert_eq!(parents.len(), expected_parent_rounds, "{uri}");
        assert_eq!(
            parents
                .iter()
                .map(|m| m.logdata.as_deref().unwrap())
                .collect::<Vec<_>>(),
            match expected_parent_rounds {
                0 => vec![],
                1 => vec!["n=1;capture=Guava"],
                _ => vec!["n=1;capture=Guava", "n=2;capture=guava"],
            },
            "{uri}"
        );
        assert_eq!(
            tx.messages().iter().filter(|m| m.rule_id == 207922).count(),
            usize::from(gate_opens),
            "{uri}"
        );
        let witness = tx.messages().iter().find(|m| m.rule_id == 207923).unwrap();
        let final_n = if expected_parent_rounds == 0 {
            "0"
        } else {
            "2"
        };
        let final_capture = if expected_parent_rounds == 2 {
            "guava"
        } else if expected_parent_rounds == 1 {
            "Guava"
        } else {
            ""
        };
        assert_eq!(
            witness.logdata.as_deref(),
            Some(format!("n={final_n};capture={final_capture}").as_str()),
            "{uri}"
        );
    }
}

#[test]
fn query_chain_starter_commits_each_success_before_late_gate() {
    let rules = Engine
        .load(include_str!(
            "query_candidate_effects/starter_multimatch.conf"
        ))
        .unwrap();
    let cases = [
        (
            "/basket?harvest=Guava&gate=open",
            2,
            Some(
                "n2;child1;capture=guava;path=seed>Guava>guava;pairs=start[seed/Guava][seed>Guava/guava]",
            ),
        ),
        (
            "/basket?harvest=Guava&gate=closed",
            2,
            Some(
                "n2;child1;capture=guava;path=seed>Guava>guava;pairs=start[seed/Guava][seed>Guava/guava]",
            ),
        ),
        (
            "/basket?harvest=plum&gate=open",
            0,
            Some("n0;child0;capture=seed;path=seed;pairs=start"),
        ),
    ];

    for (uri, expected_parent_count, expected_late) in cases {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{uri}"
        );
        let parent_messages: Vec<_> = tx
            .messages()
            .iter()
            .filter(|message| message.rule_id == 213501)
            .collect();
        assert_eq!(parent_messages.len(), expected_parent_count, "{uri}");
        assert_eq!(
            parent_messages
                .iter()
                .map(|message| message.logdata.as_deref().unwrap())
                .collect::<Vec<_>>(),
            if expected_parent_count == 0 {
                vec![]
            } else {
                vec![
                    "n1;child0;capture=Guava;path=seed>Guava;pairs=start[seed/Guava]",
                    "n2;child0;capture=guava;path=seed>Guava>guava;pairs=start[seed/Guava][seed>Guava/guava]",
                ]
            },
            "{uri}"
        );
        let late = tx
            .messages()
            .iter()
            .find(|message| message.rule_id == 213511);
        assert_eq!(
            late.map(|message| message.logdata.as_deref().unwrap()),
            expected_late,
            "{uri}"
        );
        assert_eq!(
            tx.messages()
                .iter()
                .any(|message| message.rule_id == 213516),
            uri.contains("gate=open"),
            "{uri}"
        );
        assert_eq!(
            tx.tx_get("n").unwrap().unwrap_or_default(),
            if expected_parent_count == 0 {
                &b"0"[..]
            } else {
                &b"2"[..]
            },
            "{uri}"
        );
        assert_eq!(
            tx.tx_get("pairs").unwrap().unwrap_or_default(),
            if expected_parent_count == 0 {
                &b"start"[..]
            } else {
                &b"start[seed/Guava][seed>Guava/guava]"[..]
            },
            "{uri}"
        );
        let before_body = tx.messages().to_vec();
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Continue,
            "{uri}"
        );
        assert_eq!(
            &tx.messages()[..before_body.len()],
            before_body.as_slice(),
            "{uri}"
        );
    }
}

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
        assert_eq!(tx.tx_get("simple").unwrap(), simple, "{uri}");
        let expected = if chain == 1 {
            Some(b"GET".as_slice())
        } else {
            Some(b"seed".as_slice())
        };
        assert_eq!(tx.tx_get("seen").unwrap(), expected, "{uri}");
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
