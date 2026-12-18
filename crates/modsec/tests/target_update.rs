#[path = "target_update_group/action_update.rs"]
mod action_update;
#[path = "target_update_group/bare_id_target.rs"]
mod bare_id_target;
#[path = "target_update_group/literal_percent_assignment.rs"]
mod literal_percent_assignment;
#[path = "target_update_group/metadata_exclusions.rs"]
mod metadata_exclusions;
#[path = "target_update_group/outer_quoted_targets.rs"]
mod outer_quoted_targets;
#[path = "target_update_group/query_tx_append.rs"]
mod query_tx_append;
#[path = "target_update_group/tagged_detector_route.rs"]
mod tagged_detector_route;
#[path = "target_update_group/target_exclusions.rs"]
mod target_exclusions;

use modsec::{Argument, ConfigSource, Engine, Header, Outcome, Request};

#[test]
fn single_quoted_logdata_preserves_inner_double_quotes_through_readback() {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:31940,phase:1,pass,log,msg:'fruit',logdata:'fruit \"label\"',setvar:TX.fruit=plum\"\n",
            "SecRule TX:fruit \"@streq plum\" \"id:31941,phase:1,pass,log,msg:'readback',logdata:'%{TX.fruit}'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:31942,phase:1,pass,log,msg:'comma',logdata:'fruit, \"label\"'\"\n",
        ))
        .expect("ordinary double quotes inside single-quoted logdata load");
    let mut tx = engine.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(messages[0].logdata.as_deref(), Some("fruit \"label\""));
    assert_eq!(messages[1].logdata.as_deref(), Some("plum"));
    assert_eq!(messages[2].logdata.as_deref(), Some("fruit, \"label\""));
}

#[test]
fn empty_single_quoted_bymsg_selector_is_accepted_without_matching_missing_message() {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Seed \"@streq plum\" \"id:31900,phase:1,pass,log,setvar:TX.hit=seen\"\n",
            "SecRule TX:hit \"@streq seen\" \"id:31901,phase:2,pass,log,msg:'readback'\"\n",
            "SecRuleUpdateTargetByMsg '' \"ARGS_GET:added\"\n",
        ))
        .expect("native accepts an empty quoted ByMsg selector");
    let headers = [Header {
        name: b"X-Seed",
        value: b"plum",
    }];
    let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [31900]
    );
    tx.process_request_body().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [31900, 31901]
    );
    assert_eq!(
        tx.readback(b"TX:hit").unwrap().unwrap()[0].bytes.as_ref(),
        b"seen"
    );
}

#[test]
fn single_quoted_multiword_bymsg_selector_requires_double_quotes() {
    use modsec::LoadErrorKind;

    for (selector, accepted, selects_label) in [
        ("'golden damson'", false, false),
        ("'golden\tdamson'", false, false),
        ("'golden\rdamson'", false, false),
        ("'golden\ndamson'", false, false),
        ("\"golden damson\"", true, true),
        ("'golden'", true, false),
        ("''", true, false),
    ] {
        let config = format!(
            "SecRuleEngine On\nSecRule ARGS_GET:source \"@streq plum\" \"id:31902,phase:1,pass,log,msg:'golden damson',setvar:TX.hit=seen\"\nSecRuleUpdateTargetByMsg {selector} ARGS_GET:added\n"
        );
        match Engine.load(&config) {
            Ok(engine) => {
                assert!(accepted, "selector {selector:?} unexpectedly accepted");
                let mut tx =
                    engine.transaction(Request::with_uri(b"GET", b"/fruit?source=pear&added=plum"));
                tx.process_request_headers().unwrap();
                assert_eq!(
                    tx.readback(b"TX:hit").unwrap().is_some(),
                    selects_label,
                    "selector {selector:?} match execution"
                );
                assert_eq!(
                    tx.messages().iter().any(|m| m.rule_id == 31902),
                    selects_label
                );
            }
            Err(error) => {
                assert!(
                    !accepted,
                    "selector {selector:?} unexpectedly rejected: {error}"
                );
                assert_eq!(error.kind(), LoadErrorKind::Syntax, "{selector:?}");
            }
        }
    }
}

#[test]
fn message_target_update_adds_one_named_resource_member_to_header_rule() {
    for (id, fruit, header, update, expected) in [
        (31901, Some("pear"), "plum", "\"RESOURCE:label\"", 1),
        (31902, Some("pear"), "pear", "RESOURCE:label", 2),
        (31903, None, "pear", "RESOURCE:label", 1),
        (31904, Some("fig"), "pear", "RESOURCE:label", 1),
        // The message selector is exact and case-sensitive.
        (31905, Some("pear"), "plum", "RESOURCE:label", 0),
    ] {
        let mut rules = format!(
            "SecRuleEngine On\nSecAction \"id:{},phase:1,pass,nolog,initcol:resource=fruit-box,setvar:TX.hits=0\"\n",
            id + 100
        );
        if let Some(fruit) = fruit {
            rules.push_str(&format!(
                "SecAction \"id:{},phase:1,pass,nolog,setvar:RESOURCE.label={fruit}\"\n",
                id + 101
            ));
        }
        let msg = if id == 31905 {
            "Fruit-label"
        } else {
            "fruit-label"
        };
        rules.push_str(&format!(
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:{id},phase:1,pass,log,msg:'{msg}',setvar:TX.hits=+1,setvar:TX.matched=%{{MATCHED_VAR_NAME}}\"\n"
        ));
        rules.push_str(&format!(
            "SecRuleUpdateTargetByMsg 'fruit-label' {update}\n"
        ));
        rules.push_str(&format!(
            "SecRule TX:matched \"@streq RESOURCE:fruit-box::::label\" \"id:{},phase:2,pass,log,msg:'later-label'\"\n",
            id + 102
        ));
        rules.push_str(&format!(
            "SecRule TX:hits \"@eq {expected}\" \"id:{},phase:2,pass,log,msg:'later-hit-count'\"\n",
            id + 103
        ));
        let rules = Engine.load(&rules).unwrap_or_else(|error| {
            panic!("scoped RESOURCE update failed to load for {id}: {error}")
        });
        let headers = [Header {
            name: b"X-Fruit",
            value: header.as_bytes(),
        }];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let first = tx.messages().iter().filter(|m| m.rule_id == id).count();
        assert_eq!(first, usize::from(expected > 0), "rule id {id}");
        if expected > 0 {
            assert_eq!(
                tx.readback(b"TX:matched").unwrap().unwrap()[0]
                    .bytes
                    .as_ref(),
                if id == 31901 || id == 31902 {
                    b"RESOURCE:fruit-box::::label".as_slice()
                } else {
                    b"REQUEST_HEADERS:X-Fruit".as_slice()
                },
                "rule id {id} retains target metadata"
            );
        } else {
            assert_eq!(tx.readback(b"TX:matched").unwrap(), None, "rule id {id}");
        }
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().any(|m| m.rule_id == id + 102),
            id == 31901 || id == 31902,
            "later phase observes selected label for {id}"
        );
        assert!(
            tx.messages().iter().any(|m| m.rule_id == id + 103),
            "later phase observes candidate effect count for {id}"
        );
    }
}

#[test]
fn message_target_update_rejects_resource_patterns_and_empty_members() {
    for target in ["RESOURCE:", "RESOURCE:/fruit.*/", "!RESOURCE:label"] {
        let err = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:31906,phase:1,pass,log,msg:'fruit-label'\"\nSecRuleUpdateTargetByMsg 'fruit-label' '{target}'\n"
            ))
            .unwrap_err();
        assert!(!err.to_string().is_empty(), "{target}");
    }

    // This increment does not broaden the separately constrained scalar-TX
    // target-update form.
    let err = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:fruit \"@streq pear\" \"id:31907,phase:1,pass,log,msg:'fruit-label'\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' 'RESOURCE:label'\n",
        ))
        .unwrap_err();
    assert!(!err.to_string().is_empty(), "{err}");
}

#[test]
fn message_target_addition_retains_original_regex_candidate() {
    // Keep the original name-pattern candidate when compiling the exact-name
    // message addition. Each scenario has fresh transaction state.
    for (id, original, added, expected) in [
        (
            31970,
            Some((b"fruit".as_slice(), b"pear".as_slice())),
            Some((b"extra".as_slice(), b"pear".as_slice())),
            2,
        ),
        (
            31971,
            Some((b"fruit".as_slice(), b"pear".as_slice())),
            None,
            1,
        ),
        (
            31972,
            None,
            Some((b"extra".as_slice(), b"pear".as_slice())),
            1,
        ),
        (31973, None, None, 0),
    ] {
        let rule = format!(
            "SecAction \"id:{id},phase:1,pass,nolog,setvar:TX.hits=0\"\nSecRule ARGS_GET:/^fr/ \"@streq pear\" \"id:{},phase:1,pass,nolog,msg:'fruit-pattern',setvar:TX.hits=+1\"\n",
            id + 100
        );
        let update = "SecRuleUpdateTargetByMsg 'fruit-pattern' \"ARGS_GET:extra\"\n";
        let rules = Engine
            .load(&format!("SecRuleEngine On\n{rule}{update}"))
            .unwrap();
        let mut args = Vec::new();
        if let Some((name, value)) = original {
            args.push(Argument { name, value });
        }
        if let Some((name, value)) = added {
            args.push(Argument { name, value });
        }
        let mut tx =
            rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert!(
            messages.is_empty(),
            "nolog suppresses messages for rule id {id}"
        );
        let state = tx.readback(b"TX:hits").unwrap().unwrap();
        assert_eq!(
            state[0].bytes.as_ref(),
            expected.to_string().as_bytes(),
            "rule id {id}"
        );
    }
}

#[test]
fn message_target_pattern_addition_preserves_metadata_order_and_later_tx_effects() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:31980,phase:1,pass,nolog,setvar:TX.hits=0,setvar:TX.saved=empty\"\n",
            "SecRule ARGS_GET:/^fruit_/ \"@streq PEAR\" \"id:31981,phase:1,pass,log,msg:'fruit-label',setvar:TX.hits=+1,setvar:TX.saved=%{MATCHED_VAR},setvar:TX.saved_name=%{MATCHED_VAR_NAME}\"\n",
            "SecRule TX:saved \"@rx .+\" \"id:31982,phase:2,pass,log,msg:'later-witness',logdata:'%{TX.hits}|%{TX.saved}|%{TX.saved_name}'\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' \"ARGS_GET:extra\"\n",
        ))
        .unwrap();

    // Native retains the physical key of the original pattern candidate.
    for (uri, expected_hits, expected_name) in [
        (
            b"/orchard?fruit_7=PEAR".as_slice(),
            b"1".as_slice(),
            Some(b"ARGS_GET:fruit_7".as_slice()),
        ),
        (
            b"/orchard?extra=PEAR".as_slice(),
            b"1".as_slice(),
            Some(b"ARGS_GET:extra".as_slice()),
        ),
        (
            b"/orchard?fruit_7=PEAR&extra=PEAR".as_slice(),
            b"2".as_slice(),
            Some(b"ARGS_GET:extra".as_slice()),
        ),
        (
            b"/orchard?fruit_7=FIG&extra=FIG".as_slice(),
            b"0".as_slice(),
            None,
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let header_messages = tx.messages();
        assert_eq!(header_messages.len(), usize::from(expected_name.is_some()));
        if let Some(expected_name) = expected_name {
            assert_eq!(header_messages[0].rule_id, 31981);
            assert_eq!(header_messages[0].message.as_deref(), Some("fruit-label"));
            assert_eq!(
                tx.readback(b"TX:saved").unwrap().unwrap()[0].bytes.as_ref(),
                b"PEAR"
            );
            assert_eq!(
                tx.readback(b"TX:saved_name").unwrap().unwrap()[0]
                    .bytes
                    .as_ref(),
                expected_name
            );
        }

        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let all_messages = tx.messages();
        if let Some(expected_name) = expected_name {
            assert_eq!(all_messages.len(), 2);
            assert_eq!(all_messages[1].rule_id, 31982);
            assert_eq!(all_messages[1].message.as_deref(), Some("later-witness"));
            assert_eq!(
                all_messages[1].logdata.as_deref(),
                Some(
                    format!(
                        "{}|PEAR|{}",
                        std::str::from_utf8(expected_hits).unwrap(),
                        std::str::from_utf8(expected_name).unwrap()
                    )
                    .as_str()
                )
            );
        } else {
            assert_eq!(all_messages.len(), 1);
            assert_eq!(all_messages[0].rule_id, 31982);
            assert_eq!(all_messages[0].logdata.as_deref(), Some("0|empty|"));
        }
    }
}

#[test]
fn message_target_update_accepts_plain_message_operand_and_is_effective() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateTargetByMsg fruit-added \"ARGS_GET:added\"\n",
            "SecRule ARGS_GET:original \"@streq pear\" \"id:31990,phase:1,pass,log,msg:'fruit-added'\"\n",
            "SecRule ARGS_GET:added \"@streq pear\" \"id:31992,phase:1,pass,log,msg:'added-fruit',setvar:TX.observed=%{MATCHED_VAR}\"\n",
            "SecRule TX:observed \"@streq pear\" \"id:31991,phase:1,pass,log,msg:'later-fruit'\"\n",
        ))
        .expect("plain static message selector loads");
    let args = [
        Argument {
            name: b"original",
            value: b"plum",
        },
        Argument {
            name: b"added",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert_eq!(ids, [31990, 31992, 31991]);
    assert!(
        tx.messages()
            .iter()
            .any(|message| message.message.as_deref() == Some("fruit-added"))
    );
}

#[test]
fn message_target_update_accepts_ascii_case_keyword_and_bare_named_target() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "secruleupdatetargetbymsg KiWi args_get:BASKET\n",
            "SecRule ARGS_GET:seed \"@streq pear\" \"id:31996,phase:1,pass,log,msg:'KiWi'\"\n",
            "SecRule ARGS_GET:basket \"@streq pear\" \"id:31997,phase:1,pass,log,msg:'basket hit',setvar:TX.readback=%{MATCHED_VAR_NAME}\"\n",
            "SecRule TX:readback \"@streq ARGS_GET:basket\" \"id:31998,phase:1,pass,log,msg:'later readback',logdata:'%{TX.readback}'\"\n",
        ))
        .expect("ASCII-insensitive directive keyword and bare target load");
    let args = [
        Argument {
            name: b"seed",
            value: b"pear",
        },
        Argument {
            name: b"basket",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert_eq!(ids, [31996, 31997, 31998]);
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("ARGS_GET:basket"));

    // The directive keyword is ASCII-insensitive; its message selector is not.
    let case_mismatch = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SeCrUlEuPdAtEtArGeTbYmSg kiwi \"ARGS_GET:basket\"\n",
            "SecRule ARGS_GET:seed \"@streq pear\" \"id:31999,phase:1,pass,log,msg:'KiWi'\"\n",
        ))
        .expect("quoted target and mixed-case directive load");
    let mismatch_args = [
        Argument {
            name: b"seed",
            value: b"plum",
        },
        Argument {
            name: b"basket",
            value: b"pear",
        },
    ];
    let mut tx = case_mismatch
        .transaction(Request::new("GET").with_argument_sources(Some(&mismatch_args), None));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [],
        "lowercase message selector must not match KiWi"
    );
}

#[test]
fn message_target_update_normalizes_added_argument_identity_like_native() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:seed \"@streq pear\" \"id:31993,phase:1,pass,log,msg:'KiWi',setvar:TX.target=%{MATCHED_VAR_NAME}\"\n",
            "SecRuleUpdateTargetByMsg KiWi args_get:TRAY\n",
            "SecRule TX:target \"@streq ARGS_GET:tray\" \"id:31994,phase:1,pass,log,msg:'target readback',logdata:'%{TX.target}'\"\n",
        ))
        .expect("mixed-case family and selector on ByMsg target load");
    let args = [
        Argument {
            name: b"seed",
            value: b"plum",
        },
        Argument {
            name: b"tray",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert_eq!(ids, [31993, 31994]);
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("ARGS_GET:tray"));
}

#[test]
fn message_target_update_uses_physical_query_name_for_match_identity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateTargetByMsg \"orchard label\" ARGS_GET:crate\n",
            "SecRule ARGS_GET:twig \"@streq apricot\" \"id:31985,phase:1,pass,log,msg:'orchard label',setvar:TX.name=%{MATCHED_VAR_NAME},logdata:'%{MATCHED_VAR_NAME}'\"\n",
            "SecRule TX:name \"@streq ARGS_GET:CRATE\" \"id:31986,phase:1,pass,log,msg:'physical uppercase name'\"\n",
        ))
        .expect("ordinary named ByMsg target loads");

    // Exact public counterexample: GET /orchard?CRATE=apricot. Keep the
    // original twig target as a simultaneous hit to exercise both sources.
    let mut upper = rules.transaction(Request::with_uri(
        b"GET",
        b"/orchard?twig=apricot&CRATE=apricot",
    ));
    assert_eq!(upper.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        upper.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:CRATE")
    );
    assert_eq!(
        upper.readback(b"TX:name").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS_GET:CRATE"
    );
    assert_eq!(
        upper
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [31985, 31986]
    );

    let mut lower = rules.transaction(Request::with_uri(
        b"GET",
        b"/orchard?twig=apricot&crate=apricot",
    ));
    assert_eq!(lower.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        lower.readback(b"TX:name").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"ARGS_GET:crate"
    );
    assert_eq!(
        lower
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [31985]
    );

    let mut miss = rules.transaction(Request::with_uri(
        b"GET",
        b"/orchard?twig=apricot&CRATE=guava",
    ));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        miss.messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [31985],
        "fresh transaction only matches its original target"
    );
}

#[test]
fn message_pattern_addition_coexists_with_id_target_update() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:/^fruit_/ \"@streq PEAR\" \"id:31983,phase:1,pass,log,msg:'fruit-label',setvar:TX.hits=+1\"\n",
            "SecRuleUpdateTargetById 31983 \"ARGS_GET:by_id\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' \"ARGS_GET:by_msg\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/orchard?fruit_7=PEAR&by_id=PEAR&by_msg=PEAR",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 31983);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit-label"));
    assert_eq!(
        tx.readback(b"TX:hits").unwrap().unwrap()[0].bytes.as_ref(),
        b"3"
    );
}

#[test]
fn response_header_count_alias_is_not_a_rule_target_or_update_target() {
    assert!(Engine
        .load("SecRuleEngine On\nSecRule RESPONSE_HEADERS_COUNT \"@eq 0\" \"id:31990,phase:3,pass\"\n")
        .is_err());
    assert!(Engine
        .load("SecRuleEngine On\nSecRule &RESPONSE_HEADERS_COUNT \"@eq 0\" \"id:31991,phase:3,pass\"\n")
        .is_err());
    assert!(Engine
        .load("SecRuleEngine On\nSecRule TX:fruit \"@streq x\" \"id:31992,phase:1,pass,msg:'fruit label'\"\nSecRuleUpdateTargetByMsg \"fruit label\" RESPONSE_HEADERS_COUNT\n")
        .is_err());
    assert!(Engine
        .load("SecRuleEngine On\nSecRule TX:fruit \"@streq x\" \"id:31993,phase:1,pass,msg:'fruit label'\"\nSecRuleUpdateTargetByMsg \"fruit label\" &RESPONSE_HEADERS_COUNT\n")
        .is_err());
    // Stock count targets continue to compile; the host scalar is deliberately
    // not projected into the rule target namespace.
    assert!(
        Engine
            .load(
                "SecRuleEngine On\nSecRule &RESPONSE_HEADERS \"@eq 0\" \"id:31994,phase:3,pass\"\n"
            )
            .is_ok()
    );
}

#[test]
fn message_target_update_adds_header_to_exact_message_matches_only() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Color \"@streq red\" \"id:31003,phase:1,deny,status:405,msg:'other label'\"\n",
        "SecRule REQUEST_HEADERS:X-Color \"@streq red\" \"id:31001,phase:1,deny,status:403,msg:'fruit label'\"\n",
        "SecRule REQUEST_HEADERS:X-Color \"@streq red\" \"id:31002,phase:1,deny,status:404,msg:'fruit label'\"\n",
        "SecRuleUpdateTargetByMsg \"fruit label\" \"REQUEST_HEADERS:X-Fruit\"\n",
    )).unwrap();
    let request = || {
        Request::new("GET").with_headers(&[
            Header {
                name: b"X-Color",
                value: b"blue",
            },
            Header {
                name: b"X-Fruit",
                value: b"red",
            },
        ])
    };
    let mut tx = rules.transaction(request());
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 31001
        }
    );
    let mut original = rules.transaction(Request::new("GET").with_headers(&[Header {
        name: b"X-Color",
        value: b"red",
    }]));
    assert_eq!(
        original.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 31003
        }
    );
    let mut nonmatching = rules.transaction(Request::new("GET").with_headers(&[Header {
        name: b"X-Fruit",
        value: b"red",
    }]));
    assert_eq!(
        nonmatching.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 31001
        }
    );
}

#[test]
fn scalar_message_update_adds_literal_header_without_replacing_tx_target() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule TX:fruit \"@streq red\" \"id:31021,phase:1,pass,log,msg:'fruit label',setvar:TX.hits=+1\"\n",
        "SecRuleUpdateTargetByMsg \"fruit label\" REQUEST_HEADERS:X-Fruit\n",
        "SecRule TX:hits \"@streq 1\" \"id:31022,phase:1,pass,log,msg:'later'\"\n",
    )).unwrap();
    let run = |headers: &[(&[u8], &[u8])]| {
        let headers: Vec<_> = headers
            .iter()
            .map(|(name, value)| Header { name, value })
            .collect();
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        (
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            tx.tx_get("hits").unwrap().map(<[u8]>::to_vec),
        )
    };

    assert_eq!(run(&[]), (vec![], None)); // neither target
    assert_eq!(
        run(&[(b"X-Fruit", b"red")]),
        (vec![31021, 31022], Some(b"1".to_vec()))
    ); // added only
    assert_eq!(run(&[(b"X-Fruit", b"blue")]), (vec![], None));
    assert_eq!(
        run(&[(b"x-fruit", b"red")]),
        (vec![31021, 31022], Some(b"1".to_vec()))
    );
    assert_eq!(
        run(&[(b"X-Fruit", b"blue"), (b"X-Fruit", b"red")]),
        (vec![31021, 31022], Some(b"1".to_vec()))
    );
    assert_eq!(
        run(&[(b"X-Fruit", b"red"), (b"X-Fruit", b"blue")]),
        (vec![31021, 31022], Some(b"1".to_vec()))
    );
    assert_eq!(
        run(&[(b"X-Fruit", b"red"), (b"X-Fruit", b"red")]),
        (vec![31021], Some(b"2".to_vec()))
    );

    // Both the original scalar TX candidate and the added header candidate
    // match. The scalar action runs once per matching candidate; the later
    // rule observes the resulting TX value in the same transaction.
    let mut both = rules.transaction(Request::new("GET").with_headers(&[Header {
        name: b"X-Fruit",
        value: b"red",
    }]));
    both.tx_set("fruit", b"red").unwrap();
    assert_eq!(both.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(both.tx_get("hits").unwrap(), Some(&b"2"[..]));
    assert_eq!(
        both.messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        vec![31021]
    );

    let original = Engine.load("SecRuleEngine On\nSecRule TX:fruit \"@streq red\" \"id:31023,phase:1,pass,log,msg:'other label'\"\nSecRuleUpdateTargetByMsg \"fruit label\" REQUEST_HEADERS:X-Fruit\n").unwrap();
    let mut tx = original.transaction(Request::new("GET").with_headers(&[Header {
        name: b"X-Fruit",
        value: b"red",
    }]));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty()); // exact message selector does not match

    let original_only = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:seed \"@streq yes\" \"id:31024,phase:1,pass,setvar:TX.fruit=red\"\n",
            "SecRule TX:fruit \"@streq red\" \"id:31025,phase:1,pass,log,msg:'fruit label'\"\n",
            "SecRuleUpdateTargetByMsg \"fruit label\" \"REQUEST_HEADERS:X-Fruit\"\n",
        ))
        .unwrap();
    let mut tx = original_only.transaction(Request::new("GET"));
    tx.tx_set("seed", b"yes").unwrap();
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().any(|m| m.rule_id == 31025));
}

#[test]
fn scalar_message_header_additions_replay_native_projection_order_and_spelling() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:31951,phase:1,pass,nolog,setvar:TX.kernel=lime,setvar:TX.path=start\"\n",
            "SecRule TX:kernel \"@streq rambutan\" \"id:31952,phase:1,pass,log,msg:'QuInCe',setvar:TX.path=%{TX.path}/%{MATCHED_VAR_NAME}\"\n",
            "SecRuleUpdateTargetByMsg QuInCe REQUEST_HEADERS:X-Quince\n",
            "SecRule TX:path \"@streq start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE\" \"id:31953,phase:2,pass,log,msg:'native-order'\"\n",
        ))
        .expect("ordinary scalar message header addition loads");
    let mut transaction = rules.transaction(Request::new("POST").with_headers(&[
        Header {
            name: b"X-QUINCE",
            value: b"rambutan",
        },
        Header {
            name: b"X-Quince",
            value: b"rambutan",
        },
    ]));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        transaction.tx_get("path").unwrap(),
        Some(&b"start/REQUEST_HEADERS:X-Quince/REQUEST_HEADERS:X-QUINCE"[..])
    );
    assert_eq!(
        transaction
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [31952]
    );
    assert_eq!(
        transaction.process_request_body().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        transaction
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [31952, 31953]
    );
}

#[test]
fn message_target_update_rejects_malformed_and_unsupported_forms_structurally() {
    use modsec::LoadErrorKind;

    Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetByMsg '' REQUEST_HEADERS:X-Fruit\n")
        .expect("empty quoted ByMsg selector is accepted");
    let double_empty = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetByMsg \"\" REQUEST_HEADERS:X-Fruit\n")
        .expect_err("native rejects the distinct empty double-quoted selector");
    assert_eq!(double_empty.kind(), LoadErrorKind::Syntax);

    let single_quoted_target = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetByMsg KiWi 'ARGS_GET:basket'\n")
        .expect_err("native rejects a single-quoted target operand");
    assert_eq!(single_quoted_target.kind(), LoadErrorKind::Syntax);
    assert_eq!(single_quoted_target.line(), 2);

    // Public #1091 counterexample: the directive keyword and message selector
    // are accepted independently; only the single-quoted target is rejected.
    let public_single_quoted_target = Engine
        .load("SecRuleEngine On\nSECRULEUPDATETARGETBYMSG 'LoQuAt' 'ARGS_GET:crate'\n")
        .expect_err("the public native counterexample must remain rejected");
    assert_eq!(public_single_quoted_target.kind(), LoadErrorKind::Syntax);
    assert_eq!(public_single_quoted_target.line(), 2);

    // A single-quoted message selector followed by a bare target is distinct
    // syntax and remains supported.
    Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetByMsg 'LoQuAt' ARGS_GET:crate\n")
        .expect("single-quoted message selector with bare target remains supported");

    for target in [
        "!REQUEST_HEADERS:X-Fruit",
        "REQUEST_HEADERS",
        "REQUEST_HEADERS:/X-Fruit/",
        "ARGS_GET:/fruit/",
    ] {
        let error = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule TX:fruit \"@streq GET\" \"id:31011,phase:1,pass,msg:'fruit label'\"\nSecRuleUpdateTargetByMsg \"fruit label\" \"{target}\"\n"
            ))
            .expect_err("unsupported target must be rejected");
        assert_eq!(
            error.kind(),
            LoadErrorKind::Unsupported,
            "{target}: {error}"
        );
    }

    Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:fruit \"@streq GET\" \"id:31012,phase:1,pass,msg:'fruit label'\"\n",
            "SecRuleUpdateTargetByMsg \"fruit label\" \"REQUEST_HEADERS:X-Fruit\"\n",
        ))
        .expect("single literal request header is supported for scalar TX rules");

    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:fruit \"@gt 2\" \"id:31014,phase:1,pass,msg:'fruit label'\"\n",
            "SecRuleUpdateTargetByMsg \"fruit label\" \"ARGS_GET:added\"\n",
        ))
        .expect_err("unmeasured non-string scalar TX update operators must fail explicitly");
    assert_eq!(error.kind(), LoadErrorKind::Unsupported);

    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:fruit \"!@streq pear\" \"id:31013,phase:1,pass,msg:'fruit label'\"\n",
            "SecRuleUpdateTargetByMsg \"fruit label\" \"ARGS_GET:added\"\n",
        ))
        .expect_err("negated scalar TX target updates must not be approximated");
    assert_eq!(error.kind(), LoadErrorKind::Unsupported);
}

#[test]
fn message_update_on_scalar_tx_adds_named_arguments_without_replacing_original() {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/T2224-scalar-target-update/rules.conf"
        ))
        .expect("ordinary scalar TX rule accepts a positive named argument update");

    let run = |uri: &[u8]| {
        let mut transaction = rules.transaction(Request::with_uri(b"GET", uri));
        assert_eq!(
            transaction.process_request_headers().unwrap(),
            Outcome::Continue
        );
        transaction
            .messages()
            .iter()
            .filter(|message| message.rule_id == 31982)
            .map(|message| {
                (
                    message.rule_id,
                    message.message.clone(),
                    message.logdata.clone(),
                    message.tags.clone(),
                    message.version.clone(),
                    message.revision.clone(),
                )
            })
            .collect::<Vec<_>>()
    };

    let original_only = run(b"/?seed=pear");
    assert_eq!(original_only.len(), 1);
    assert_eq!(original_only[0].0, 31982);
    assert!(
        original_only[0]
            .2
            .as_deref()
            .unwrap()
            .contains("TX:fruit=pear")
    );

    let added_only = run(b"/?seed=plum&added=pear");
    assert_eq!(added_only.len(), 1);
    assert!(
        added_only[0]
            .2
            .as_deref()
            .unwrap()
            .contains("ARGS_GET:added=pear")
    );
    assert_eq!(added_only[0].3, vec!["orchard-target"]);
    assert_eq!(added_only[0].4.as_deref(), Some("orchard-v1"));
    assert_eq!(added_only[0].5.as_deref(), Some("7"));
    assert_eq!(
        added_only[0].2.as_deref(),
        Some("ARGS_GET:added=pear|ARGS_GET:added=pear")
    );

    let both = run(b"/?seed=pear&added=pear");
    assert_eq!(
        both.len(),
        1,
        "a rule with two hits emits one ordered message"
    );
    let both_nonmatching_added = run(b"/?seed=pear&added=plum");
    assert_eq!(
        both_nonmatching_added.len(),
        1,
        "original TX target remains active"
    );
    let multiple_hits = run(b"/?seed=plum&added=plum&added=pear&added=pear");
    assert_eq!(multiple_hits.len(), 1);

    let absent = run(b"/?seed=pear");
    assert_eq!(
        absent.len(),
        1,
        "the original scalar remains a candidate without the added label"
    );
    let mut count_control = rules.transaction(Request::with_uri(
        b"GET",
        b"/?seed=plum&added=plum&added=plum",
    ));
    count_control.process_request_headers().unwrap();
    assert_eq!(count_control.messages().len(), 1);
    assert_eq!(count_control.messages()[0].rule_id, 31989);
    assert_eq!(
        count_control.messages()[0].message.as_deref(),
        Some("count-control")
    );
    let no_match_rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:seed \"@rx .+\" \"id:31985,phase:1,pass,nolog,setvar:TX.fruit=%{MATCHED_VAR}\"\n",
        "SecRule TX.fruit \"@streq pear\" \"id:31986,phase:1,pass,log,msg:'fruit label'\"\n",
        "SecRuleUpdateTargetByMsg \"fruit label\" \"ARGS_GET:added\"\n",
    )).unwrap();
    let mut no_match =
        no_match_rules.transaction(Request::with_uri(b"GET", b"/?seed=plum&added=plum"));
    no_match.process_request_headers().unwrap();
    assert!(no_match.messages().is_empty());
    let changed_label = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:31983,phase:1,pass,setvar:TX.other=pear\"\n",
        "SecRule TX.other \"@streq pear\" \"id:31984,phase:1,pass,log,msg:'other label'\"\n",
        "SecRuleUpdateTargetByMsg \"fruit label\" \"ARGS_GET:added\"\n",
    ));
    assert!(
        changed_label.is_ok(),
        "an absent message label leaves the unrelated rule untouched"
    );
}

#[test]
fn scalar_tx_message_addition_replays_ordinary_tx_effects_per_match() {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/T2224-scalar-target-update/minimal.conf"
        ))
        .expect("scalar TX rule accepts a named form target update");
    let query = [Argument {
        name: b"vine",
        value: b"guava",
    }];
    let form = [Argument {
        name: b"crate",
        value: b"lychee",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket?vine=guava")
            .with_argument_sources(Some(&query), Some(&form)),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("hits").unwrap(), Some(b"2".as_slice()));
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [426611, 426612]
    );
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("2"));
    let mut fresh = rules.transaction(Request::with_uri(b"POST", b"/basket?vine=plum"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("hits").unwrap(), Some(b"0".as_slice()));

    let phase4 = Engine
        .load(concat!(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n",
            "SecAction \"id:426614,phase:1,pass,nolog,setvar:TX.hits=2\"\n",
            "SecRule TX.hits \"@streq 2\" \"id:426615,phase:4,pass,log,msg:'fruit-phase-four',setvar:TX.readback=%{TX.hits}\"\n",
        ))
        .unwrap();
    let response_headers = [Header {
        name: b"Content-Type",
        value: b"text/plain",
    }];
    let mut response_tx = phase4.transaction(
        Request::new("GET")
            .with_response_headers(&response_headers)
            .with_response_body(b"ordinary fruit body"),
    );
    response_tx.process_request_headers().unwrap();
    response_tx.process_response_headers().unwrap();
    response_tx.process_response_body().unwrap();
    assert_eq!(
        response_tx.tx_get("readback").unwrap(),
        Some(b"2".as_slice())
    );
}

#[test]
fn scalar_tx_target_replay_preserves_bymsg_physical_argument_identity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:426616,phase:1,pass,nolog,setvar:TX.fruit=guava,setvar:TX.hits=0\"\n",
            "SecRule TX.fruit \"@streq guava\" \"id:426617,phase:2,pass,log,msg:'replayed-fruit',setvar:TX.hits=+1,setvar:TX.last_name=%{MATCHED_VAR_NAME}\"\n",
            "SecRuleUpdateTargetByMsg 'replayed-fruit' \"ARGS_GET:vine\"\n",
        ))
        .expect("scalar TX target accepts ByMsg named argument addition");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?VINE=guava"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("hits").unwrap(), Some(b"2".as_slice()));
    assert_eq!(
        tx.tx_get("last_name").unwrap(),
        Some(b"ARGS_GET:VINE".as_slice()),
        "TX replay must not replace ByMsg identity with the normalized selector"
    );
    assert_eq!(tx.messages().len(), 1);

    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/basket?VINE=plum"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("hits").unwrap(), Some(b"1".as_slice()));
    assert_eq!(
        fresh.tx_get("last_name").unwrap(),
        Some(b"TX:fruit".as_slice())
    );
}

#[test]
fn message_update_on_scalar_tx_rejects_unmatched_multimatch_cardinality() {
    let error = Engine
        .load(include_str!(
            "../../../verification/gaps/T2224-scalar-target-update/multimatch.conf"
        ))
        .expect_err("measured native multiMatch creates an unsupported message multiplicity");
    assert_eq!(error.kind(), modsec::LoadErrorKind::Unsupported);
}

#[test]
fn scalar_tx_added_candidate_metadata_round_trips_in_ordered_messages() {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/T2224-scalar-target-update/rules.conf"
        ))
        .unwrap();
    let mut transaction = rules.transaction(Request::with_uri(b"GET", b"/?seed=pear&added=pear"));
    transaction.process_request_headers().unwrap();
    let messages = transaction.messages();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].rule_id, 31982);
    assert_eq!(messages[0].message.as_deref(), Some("quince-ledger"));
    assert_eq!(messages[0].tags, vec!["orchard-target"]);
    assert_eq!(messages[0].version.as_deref(), Some("orchard-v1"));
    assert_eq!(messages[0].revision.as_deref(), Some("7"));
    assert_eq!(
        transaction.message_logdata_bytes(0),
        Some(b"ARGS_GET:added=pear|TX:fruit=pear".as_slice()),
        "plural metadata must preserve both ordered original and added candidates"
    );
    assert_eq!(messages[1].rule_id, 31990);
    assert_eq!(
        transaction.message_logdata_bytes(1),
        Some(b"ARGS_GET:added/pear".as_slice())
    );
}

#[test]
fn tag_target_update_adds_literal_argument_to_matching_rule_only() {
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:30001,phase:1,deny,status:403,tag:'fruit-tag'\"\nSecRule ARGS:color \"@streq blue\" \"id:30002,phase:1,deny,status:404,tag:'other-tag'\"\nSecRuleUpdateTargetByTag 'fruit-tag' \"ARGS:fruit\"\n").unwrap();
    let mut matched = rules.transaction(Request::new("GET").with_arguments(&[
        Argument {
            name: b"color",
            value: b"green",
        },
        Argument {
            name: b"fruit",
            value: b"blue",
        },
    ]));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 30001
        }
    );
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:30003,phase:1,deny,status:405,tag:'other-tag'\"\nSecRuleUpdateTargetByTag 'fruit-tag' \"ARGS:fruit\"\n").unwrap();
    let mut unrelated = rules.transaction(Request::new("GET").with_arguments(&[Argument {
        name: b"fruit",
        value: b"blue",
    }]));
    assert_eq!(
        unrelated.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn tag_target_update_accepts_native_bare_exclusion_operands_and_changes_candidates() {
    let variants = [
        "!ARGS",
        "!ARGS:'/.*y$/'",
        "!ARGS:'/k.*/'",
        "!ARGS:/ke/",
        "!ARGS:'/(?!ref)/'",
        "!ARGS:'/^ref/'",
        "!ARGS:ref",
    ];
    for (index, target) in variants.iter().enumerate() {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule ARGS \"@contains value\" \"id:{},phase:1,deny,status:403,tag:test\"\nSecRuleUpdateTargetByTag test {target}\n",
                31_000 + index
            ))
            .unwrap_or_else(|error| panic!("accepted native target {target:?}: {error}"));
        if *target == "!ARGS" {
            let mut tx = rules.transaction(Request::new("GET").with_arguments(&[Argument {
                name: b"key",
                value: b"value",
            }]));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        }
    }
}

#[test]
fn message_target_update_adds_named_get_argument_and_keeps_original_candidate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:original \"@streq fruit\" \"id:31980,phase:1,pass,nolog,msg:'fruit-message',setvar:TX.fruit=matched\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-message' \"ARGS_GET:added\"\n",
        ))
        .unwrap();

    let mut added = rules.transaction(Request::new("GET").with_argument_sources(
        Some(&[
            Argument {
                name: b"original",
                value: b"plain",
            },
            Argument {
                name: b"added",
                value: b"fruit",
            },
        ]),
        None,
    ));
    assert_eq!(added.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        added.readback(b"TX:fruit").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"matched"
    );

    let mut original = rules.transaction(Request::new("GET").with_argument_sources(
        Some(&[Argument {
            name: b"original",
            value: b"fruit",
        }]),
        None,
    ));
    assert_eq!(
        original.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        original.readback(b"TX:fruit").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"matched"
    );

    let mut absent = rules.transaction(Request::new("GET").with_argument_sources(
        Some(&[Argument {
            name: b"other",
            value: b"fruit",
        }]),
        None,
    ));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(absent.readback(b"TX:fruit").unwrap(), None);
}

#[test]
fn named_target_updates_by_identity_tag_and_message_cover_ordinary_argument_families() {
    // Public-API execution controls: the update is an additional candidate, not
    // a replacement. Duplicate fields and duplicate update declarations retain
    // candidate semantics, and each transaction starts with isolated TX state.
    for (index, selector) in ["ARGS", "ARGS_GET", "ARGS_POST"].into_iter().enumerate() {
        let id = 32000 + index as u32;
        for (update, label) in [
            (
                format!("SecRuleUpdateTargetById {id} \"{selector}:added\""),
                "by-id",
            ),
            (
                format!("SecRuleUpdateTargetByTag 'fruit-tag' \"{selector}:added\""),
                "by-tag",
            ),
            (
                format!("SecRuleUpdateTargetByMsg 'fruit-message' \"{selector}:added\""),
                "by-msg",
            ),
        ] {
            let source = format!(
                "SecRuleEngine On\n{update}\nSecRule {selector}:original|{selector}:original \"@streq fruit\" \"id:{id},phase:1,pass,nolog,tag:'fruit-tag',msg:'fruit-message',t:lowercase,setvar:TX.label=hit\"\n{update}\n"
            );
            let rules = Engine
                .load_sources(&[ConfigSource::new("fruit.conf", &source)])
                .unwrap();
            assert_eq!(
                rules.rule_origin(u64::from(id)).unwrap().line(),
                3,
                "{label}/{selector}"
            );
            let added_args = [
                Argument {
                    name: b"added",
                    value: b"FRUIT",
                },
                Argument {
                    name: b"original",
                    value: b"plain",
                },
            ];
            let mut added_only = rules.transaction(
                Request::new("GET").with_argument_sources(Some(&added_args), Some(&added_args)),
            );
            assert_eq!(
                added_only.process_request_headers().unwrap(),
                Outcome::Continue,
                "{label}/{selector}"
            );
            assert_eq!(
                added_only.readback(b"TX:label").unwrap().unwrap()[0]
                    .bytes
                    .as_ref(),
                b"hit"
            );
            let original_args = [
                Argument {
                    name: b"added",
                    value: b"plain",
                },
                Argument {
                    name: b"original",
                    value: b"FRUIT",
                },
            ];
            let mut original_only = rules.transaction(
                Request::new("GET")
                    .with_argument_sources(Some(&original_args), Some(&original_args)),
            );
            original_only.process_request_headers().unwrap();
            assert_eq!(
                original_only.readback(b"TX:label").unwrap().unwrap()[0]
                    .bytes
                    .as_ref(),
                b"hit"
            );
            let miss_args = [
                Argument {
                    name: b"added",
                    value: b"plain",
                },
                Argument {
                    name: b"original",
                    value: b"plain",
                },
            ];
            let mut miss = rules.transaction(
                Request::new("GET").with_argument_sources(Some(&miss_args), Some(&miss_args)),
            );
            miss.process_request_headers().unwrap();
            assert_eq!(
                miss.readback(b"TX:label").unwrap(),
                None,
                "{label}/{selector}"
            );
            // Repeated matching values and a fresh transaction remain safe.
            let repeated_args = [
                Argument {
                    name: b"added",
                    value: b"fruit",
                },
                Argument {
                    name: b"added",
                    value: b"fruit",
                },
            ];
            let mut repeated = rules.transaction(
                Request::new("GET")
                    .with_argument_sources(Some(&repeated_args), Some(&repeated_args)),
            );
            repeated.process_request_headers().unwrap();
            assert_eq!(
                repeated.readback(b"TX:label").unwrap().unwrap()[0]
                    .bytes
                    .as_ref(),
                b"hit"
            );
            let mut fresh = rules.transaction(
                Request::new("GET").with_argument_sources(Some(&miss_args), Some(&miss_args)),
            );
            fresh.process_request_headers().unwrap();
            assert_eq!(fresh.readback(b"TX:label").unwrap(), None);
        }
    }
}

#[test]
fn message_named_args_target_retains_added_candidate_metadata() {
    for (index, update) in [
        "SecRuleUpdateTargetById 32020 \"ARGS:added\"",
        "SecRuleUpdateTargetByTag 'fruit-tag' \"ARGS:added\"",
        "SecRuleUpdateTargetByMsg 'fruit-message' \"ARGS:added\"",
    ]
    .into_iter()
    .enumerate()
    {
        let id = 32020 + index as u64;
        let rule = format!(
            "SecRule ARGS_GET:original \"@streq apple\" \"id:{id},phase:2,pass,log,t:none,tag:'fruit-tag',msg:'fruit-message',setvar:TX.fruit=%{{MATCHED_VAR_NAME}},logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}'\""
        );
        let source = format!("SecRuleEngine On\n{rule}\n{update}\n");
        let rules = Engine
            .load_sources(&[ConfigSource::new("fruit.conf", &source)])
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(
            b"GET",
            b"/fruit?original=apple&added=apple",
        ));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1, "{update}");
        // Target-update provenance and the independent retained-message channel
        // must both observe the same evaluated candidate metadata.
        assert_eq!(tx.retained_messages().len(), 1, "{update}");
        assert_eq!(
            tx.retained_messages()[0].logdata.as_deref(),
            Some("ARGS:added=apple"),
            "{update}"
        );
        assert_eq!(
            tx.message_contexts()[0].origin.as_ref().unwrap().line,
            2,
            "{update}"
        );
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some("ARGS:added=apple"),
            "{update}"
        );
        assert_eq!(
            tx.readback(b"TX:fruit").unwrap().unwrap()[0].bytes.as_ref(),
            b"ARGS:added",
            "{update}"
        );
    }
}

#[test]
fn nonmatching_added_selector_preserves_projected_metadata_for_multiple_original_matches() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@rx ^(pear|apple)$\" \"id:32030,phase:2,pass,log,msg:'fruit-label',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' \"ARGS_GET:added\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?fruit=pear&fruit=apple&added=plum",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|apple")
    );

    // A present matching addition can satisfy the rule, but plural metadata
    // retains the native collection projection from the original candidates.
    let mut added_hit = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?fruit=pear&fruit=apple&added=apple",
    ));
    added_hit.process_request_headers().unwrap();
    added_hit.process_request_body().unwrap();
    assert_eq!(
        added_hit.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|apple")
    );

    // An update whose named field is absent follows the same unchanged
    // original-only projection; a present nonmatching field is not required.
    let mut absent_added =
        rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=pear&fruit=apple"));
    absent_added.process_request_headers().unwrap();
    absent_added.process_request_body().unwrap();
    assert_eq!(
        absent_added.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|apple")
    );

    let mut no_match =
        rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=plum&added=plum"));
    no_match.process_request_headers().unwrap();
    no_match.process_request_body().unwrap();
    assert!(no_match.messages().is_empty());

    // With two original matches, the projection retains the last value rather
    // than source-first; the added selector is present but nonmatching.
    let control = Engine
        .load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@rx ^(pear|apple)$\" \"id:32031,phase:2,pass,log,msg:'fruit-label',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'\"\n")
        .unwrap();
    let mut control_tx =
        control.transaction(Request::with_uri(b"GET", b"/fruit?fruit=pear&fruit=apple"));
    control_tx.process_request_headers().unwrap();
    control_tx.process_request_body().unwrap();
    assert_eq!(
        control_tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|apple")
    );
}

#[test]
fn message_target_update_selects_added_scalar_and_original_plural_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit \"@rx ^(pear|apple)$\" \"id:32032,phase:2,pass,log,msg:'fruit-label',setvar:TX.scalar_name=%{MATCHED_VAR_NAME},setvar:TX.scalar_value=%{MATCHED_VAR},logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' \"ARGS_GET:added\"\n",
        ))
        .unwrap();

    // The original and added targets both match, but carry distinct values.
    // Scalar match fields identify the selected added candidate, while plural
    // fields retain the original target's collection projection.
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?fruit=pear&added=apple"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("scalar_name").unwrap(),
        Some(b"ARGS_GET:added".as_slice())
    );
    assert_eq!(
        tx.tx_get("scalar_value").unwrap(),
        Some(b"apple".as_slice())
    );
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|pear")
    );
}

#[test]
fn added_selector_projection_keeps_distinct_original_candidate_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit|ARGS_GET:citrus \"@rx ^(pear|apple)$\" \"id:32032,phase:2,pass,log,msg:'fruit-label',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' \"ARGS_GET:added\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?fruit=pear&citrus=apple&added=plum",
    ));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|pear")
    );
}

#[test]
fn added_selector_projection_is_not_query_source_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET:fruit|ARGS_GET:citrus \"@rx ^(pear|apple)$\" \"id:32130,phase:2,pass,log,msg:'fruit-label',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'\"\n",
            "SecRuleUpdateTargetByMsg 'fruit-label' \"ARGS_GET:added\"\n",
        ))
        .unwrap();

    // The URI order deliberately puts citrus/apple before fruit/pear, while
    // the declared selector order is fruit then citrus. Both original
    // candidates match and the added selector is present but misses.
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?citrus=apple&fruit=pear&added=plum",
    ));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|pear")
    );

    // An original-only fresh ruleset is the control for the retained
    // projection; it must select the same original candidate.
    let control = Engine
        .load("SecRuleEngine On\nSecRule ARGS_GET:fruit|ARGS_GET:citrus \"@rx ^(pear|apple)$\" \"id:32131,phase:2,pass,log,msg:'fruit-label',logdata:'%{MATCHED_VARS_NAMES}|%{MATCHED_VARS}'\"\n")
        .unwrap();
    let mut control_tx =
        control.transaction(Request::with_uri(b"GET", b"/fruit?citrus=apple&fruit=pear"));
    control_tx.process_request_headers().unwrap();
    control_tx.process_request_body().unwrap();
    assert_eq!(
        control_tx.messages()[0].logdata.as_deref(),
        Some("ARGS_GET:fruit|pear")
    );
}

#[test]
fn tag_target_updates_match_exact_tag_and_preserve_appended_candidate_order() {
    use modsec::{Observer, PhaseEvent, RuleObservation};
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Debug, Default)]
    struct Seen(Arc<Mutex<Vec<modsec::RuleId>>>);
    impl Observer for Seen {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_rule_context(&self, event: RuleObservation) {
            self.0.lock().unwrap().push(event.rule.rule_id);
        }
    }
    // Directives affect prior and subsequent declarations. Tag matching is
    // exact and case-sensitive; the prefix and differently-cased labels stay untouched.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS:apple \"@streq red\" \"id:30101,phase:1,pass,nolog,tag:fruit\"\n",
            "SecRule ARGS:apple \"@streq red\" \"id:30102,phase:1,pass,nolog,tag:Fruit\"\n",
            "SecRule ARGS:apple \"@streq red\" \"id:30103,phase:1,pass,nolog,tag:fruit-prefix\"\n",
            "SecRuleUpdateTargetByTag \"fruit\" \"ARGS:pear\"\n",
            "SecRule ARGS:apple \"@streq red\" \"id:30104,phase:1,pass,nolog,tag:fruit\"\n",
            "SecRuleUpdateTargetByTag \"fruit\" \"ARGS:plum\"\n",
        ))
        .unwrap();
    let seen = Seen::default();
    let rules = rules.with_phase_observer(seen.clone());
    let args = [
        Argument {
            name: b"apple",
            value: b"green",
        },
        Argument {
            name: b"pear",
            value: b"red",
        },
        Argument {
            name: b"plum",
            value: b"red",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(*seen.0.lock().unwrap(), vec![30101, 30102, 30103, 30104]);

    // Distinguish real target application from merely parsing and retaining
    // the directive: only the exact, case-sensitive tag can match the red pear.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS:apple \"@streq red\" \"id:30105,phase:1,deny,status:403,tag:fruit\"\n",
        "SecRule ARGS:apple \"@streq red\" \"id:30106,phase:1,deny,status:404,tag:Fruit\"\n",
        "SecRule ARGS:apple \"@streq red\" \"id:30107,phase:1,deny,status:405,tag:fruit-prefix\"\n",
        "SecRuleUpdateTargetByTag \"fruit\" \"ARGS:pear\"\n",
    )).unwrap();
    let args = [
        Argument {
            name: b"apple",
            value: b"green",
        },
        Argument {
            name: b"pear",
            value: b"red",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 30105
        }
    );

    // A positive action makes the added selectors observable. Multiple updates
    // append in directive order; duplicate selectors are retained, not deduped.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS:apple \"@streq red\" \"id:30111,phase:1,deny,status:403,tag:fruit\"\n",
            "SecRuleUpdateTargetByTag \"fruit\" \"ARGS:pear\"\n",
            "SecRuleUpdateTargetByTag \"fruit\" \"ARGS:pear\"\n",
        ))
        .unwrap();
    let args = [Argument {
        name: b"pear",
        value: b"red",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 30111
        }
    );
}

#[test]
fn tag_target_update_rejects_bad_targets_and_unsupported_matched_rules() {
    for target in ["ARGS", "REQUEST_METHOD", "BOGUS:pear"] {
        let config = format!(
            "SecRuleEngine On\nSecRule ARGS:apple \"@streq red\" \"id:30121,phase:1,pass,tag:fruit\"\nSecRuleUpdateTargetByTag \"fruit\" \"{target}\"\n"
        );
        assert!(Engine.load(&config).is_err(), "{target}");
    }
}

#[test]
fn tag_target_update_appends_multiple_positive_argument_selectors_in_order() {
    let engine = Engine.load(
        "SecRuleEngine On\nSecRule ARGS:apple \"@streq red\" \"id:30122,phase:1,deny,status:403,tag:fruit\"\nSecRuleUpdateTargetByTag fruit \"ARGS:pear|ARGS:plum\"\n"
    ).expect("multiple ordinary request argument additions load");
    for name in [b"pear".as_slice(), b"plum".as_slice()] {
        let args = [
            Argument {
                name: b"apple",
                value: b"blue",
            },
            Argument {
                name,
                value: b"red",
            },
        ];
        let mut tx = engine.transaction(Request::new("GET").with_arguments(&args));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 30122
            }
        );
    }
}

#[test]
fn target_update_metadata_targets_match_as_in_v3_0_17() {
    let cases = [
        (
            "REQUEST_PROTOCOL",
            "HTTP/1.1",
            "REQUEST_PROTOCOL",
            false,
            Request::new("GET").with_protocol(b"1.1"),
            Request::new("GET").with_protocol(b"2.0"),
        ),
        (
            "REQUEST_LINE",
            "GET /fruit HTTP/1.1",
            "REQUEST_LINE",
            false,
            Request::with_uri(b"GET", b"/fruit")
                .with_protocol(b"1.1")
                .with_request_line(b"GET /fruit HTTP/1.1"),
            Request::with_uri(b"GET", b"/other")
                .with_protocol(b"1.1")
                .with_request_line(b"GET /other HTTP/1.1"),
        ),
        (
            "RESPONSE_CONTENT_TYPE",
            "text/plain",
            "RESPONSE_CONTENT_TYPE",
            true,
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&[Header {
                    name: b"Content-Type",
                    value: b"text/plain",
                }]),
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&[Header {
                    name: b"Content-Type",
                    value: b"application/json",
                }]),
        ),
        (
            "RESPONSE_HEADERS:X-Fruit",
            "apple",
            "RESPONSE_HEADERS:X-Fruit",
            true,
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&[Header {
                    name: b"X-Fruit",
                    value: b"apple",
                }]),
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&[Header {
                    name: b"X-Fruit",
                    value: b"pear",
                }]),
        ),
    ];
    for (index, (target, condition, update_target, response, positive, negative)) in
        cases.into_iter().enumerate()
    {
        let phase = if response { 3 } else { 1 };
        let base = "REQUEST_METHOD";
        for (is_positive, request) in [(true, positive), (false, negative)] {
            let id = 20901 + index as u64;
            let direct = Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRule {target} \"@streq {condition}\" \"id:{id},phase:{phase},deny,status:493\"\n"
                ))
                .unwrap();
            let mut direct_tx = direct.transaction(request);
            if response {
                assert_eq!(
                    direct_tx.process_request_headers().unwrap(),
                    Outcome::Continue
                );
                assert_eq!(
                    direct_tx.process_response_headers().unwrap(),
                    if is_positive {
                        Outcome::Deny {
                            status: 493,
                            rule_id: id,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
            } else {
                assert_eq!(
                    direct_tx.process_request_headers().unwrap(),
                    if is_positive {
                        Outcome::Deny {
                            status: 493,
                            rule_id: id,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
            }

            // Keep the same operator operand as the direct control. The method
            // candidate is the GET method, not this metadata operand, so the
            // original target does not match; only an added target can deny.
            let update = Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRule {base} \"@streq {condition}\" \"id:{id},phase:{phase},deny,status:493\"\nSecRuleUpdateTargetById {id} \"{update_target}\"\n"
                ))
                .unwrap();
            let mut update_tx = update.transaction(request);
            if response {
                assert_eq!(
                    update_tx.process_request_headers().unwrap(),
                    Outcome::Continue
                );
                assert_eq!(
                    update_tx.process_response_headers().unwrap(),
                    if is_positive {
                        Outcome::Deny {
                            status: 493,
                            rule_id: id,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
            } else {
                assert_eq!(
                    update_tx.process_request_headers().unwrap(),
                    if is_positive {
                        Outcome::Deny {
                            status: 493,
                            rule_id: id,
                        }
                    } else {
                        Outcome::Continue
                    }
                );
            }
        }
    }
}

#[test]
fn startup_remove_by_id_applies_to_rules_declared_later_too() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19101,phase:1,deny,status:403\"\nSecRuleRemoveById 19101\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19102,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19102
        }
    );
}

#[test]
fn startup_remove_by_id_supports_ranges_unmatched_and_preserves_unselected_rules() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19110,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19111,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19112,phase:1,deny,status:403\"\nSecRuleRemoveById 19110-19111\nSecRuleRemoveById 99999\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19112
        }
    );
}

#[test]
fn startup_remove_by_id_range_removes_later_rules_but_preserves_unselected_rule() {
    let rules = Engine.load("SecRuleEngine On\nSecRuleRemoveById 19120-19121\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19120,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19121,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19122,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19122
        }
    );
}

#[test]
fn startup_remove_by_id_rejects_reversed_and_empty_ranges() {
    for directive in ["19122-19120", "19120-", "-19120", "19120,,19121"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRuleRemoveById {directive}\n"
                ))
                .is_err(),
            "{directive}"
        );
    }
}

#[test]
fn startup_remove_by_id_rejects_invalid_selection() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleRemoveById 19101-nope\n")
            .is_err()
    );
}

#[test]
fn target_update_adds_an_effective_target_to_an_earlier_rule() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19001,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19001 \"ARGS:fruit\"\n",
        )
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19001
        }
    );
}

#[test]
fn target_update_accepts_bare_scalar_operand_and_keeps_following_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS:color \"@streq blue\" \"id:19031,phase:1,pass,log,msg:'base'\"\n",
            "SecRuleUpdateTargetById 19031 REQUEST_METHOD\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:19032,phase:1,deny,status:419\""
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 19032
        }
    );
}

#[test]
fn target_update_rebuilds_compiled_candidates_for_exclusion_rules() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS:color|!ARGS:blocked \"@streq blue\" \"id:19007,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19007 \"ARGS:fruit\"\n",
        )
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19007
        }
    );
}

#[test]
fn exclusion_after_added_target_applies_to_scalar_only_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq blue\" \"id:19991,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19991 \"ARGS:fruit|!ARGS:fruit\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    // The original scalar method candidate does not match, while the newly
    // added fruit candidate does; exclusion must suppress that candidate.
    let mut tx = rules.transaction(Request::new("POST").with_arguments(&arguments));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    // Without the exclusion the same fruit candidate is a positive control.
    let positive_control = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq blue\" \"id:19992,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19992 \"ARGS:fruit\"\n")
        .unwrap();
    let mut tx = positive_control.transaction(Request::new("POST").with_arguments(&arguments));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19992,
        }
    );

    // The original scalar target remains active after the update.
    let mut tx = rules.transaction(Request::new("blue"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19991,
        }
    );
}

#[test]
fn target_update_reports_malformed_and_missing_targets() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateTargetById 19002 \"ARGS:fruit\"\n")
            .is_ok()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateTargetById 19002 \"BOGUS:fruit\"\n")
            .unwrap_err()
            .to_string()
            .contains("unsupported variable")
    );
    assert!(Engine
        .load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19003,phase:1,deny\"\nSecRuleUpdateTargetById 19003 \"ARGS:\"\n")
        .is_err());
}

#[test]
fn target_update_excludes_named_candidate_without_hiding_other_selectors() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS:color|ARGS:fruit \"@streq blue\" \"id:19008,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19008 \"!ARGS:fruit\"\n")
        .unwrap();
    let arguments = [
        Argument {
            name: b"fruit",
            value: b"blue",
        },
        Argument {
            name: b"color",
            value: b"blue",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19008
        }
    );
}

#[test]
fn target_update_exclusion_before_definition_and_additions_keep_candidate_identity() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19009 \"ARGS:fruit|!ARGS:fruit\"\nSecRule ARGS:color \"@streq blue\" \"id:19009,phase:1,deny,status:403\"\n")
        .unwrap();
    let fruit = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&fruit));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let color = [Argument {
        name: b"color",
        value: b"blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&color));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19009
        }
    );
}

#[test]
fn target_update_excludes_named_cookie_candidate() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_COOKIES:color|REQUEST_COOKIES:fruit \"@streq blue\" \"id:19010,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19010 \"!REQUEST_COOKIES:fruit\"\n")
        .unwrap();
    let fruit_header = [Header {
        name: b"Cookie",
        value: b"fruit=blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&fruit_header));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let color_header = [Header {
        name: b"Cookie",
        value: b"color=blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&color_header));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19010
        }
    );
}

#[test]
fn unmatched_positive_update_is_ineffective_and_other_rules_still_run() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19012 \"ARGS:fruit\"\nSecRule ARGS:fruit \"@streq blue\" \"id:19013,phase:1,deny,status:403\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19013
        }
    );
}

#[test]
fn target_update_before_definition_adds_target_to_later_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19004 \"ARGS:fruit\"\nSecRule ARGS:color \"@streq blue\" \"id:19004,phase:1,deny,status:403\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19004
        }
    );
}

#[test]
fn target_update_rejects_unsupported_variable_families() {
    let err = Engine
        .load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19005,phase:1,deny\"\nSecRuleUpdateTargetById 19005 \"BOGUS:fruit\"\n")
        .unwrap_err();
    assert!(err.to_string().contains("unsupported variable"));
}

#[test]
fn target_update_rejects_selectors_on_scalar_variables() {
    let err = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:19006,phase:1,deny\"\nSecRuleUpdateTargetById 19006 \"REQUEST_METHOD:fruit\"\n")
        .unwrap_err();
    assert!(err.to_string().contains("unsupported variable"));
}

#[test]
fn args_names_update_selects_argument_names_not_values() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD|ARGS_NAMES \"@streq fruit\" \"id:20801,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20801 \"ARGS_NAMES:fruit\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"label",
            value: b"fruit",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 20801
        }
    );

    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq fruit\" \"id:20802,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20802 \"ARGS_NAMES:fruit\"\n").unwrap();
    let args = [Argument {
        name: b"label",
        value: b"fruit",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn args_names_updates_preserve_order_duplicates_and_empty_labels() {
    // Both duplicate names are candidates; the empty name is a real name, not
    // an absent selector. A later exclusion removes only the named candidate.
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq fruit\" \"id:20803,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20803 \"ARGS_NAMES:fruit|ARGS_NAMES:fruit\"\nSecRuleUpdateTargetById 20803 \"!ARGS_NAMES:fruit\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq fruit\" \"id:20804,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20804 \"ARGS_NAMES:fruit|ARGS_NAMES:fruit\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 20804
        }
    );
}

#[test]
fn args_names_negative_update_suppresses_candidate_and_empty_selector_is_valid() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD|ARGS_NAMES \"@streq fruit\" \"id:20805,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20805 \"!ARGS_NAMES:fruit\"\n").unwrap();
    let args = [Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:20806,phase:1,deny\"\nSecRuleUpdateTargetById 20806 \"ARGS_NAMES:\"\n").is_err());
}

#[test]
fn startup_remove_by_metadata_selectors_filter_all_declarations_and_preserve_order() {
    use modsec::{Observer, PhaseEvent, RuleObservation};
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Debug, Default)]
    struct Events(Arc<Mutex<Vec<(u8, modsec::RuleId)>>>);
    impl Observer for Events {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_rule_context(&self, event: RuleObservation) {
            self.0
                .lock()
                .unwrap()
                .push((event.phase, event.rule.rule_id));
        }
    }
    let events = Events::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:19201,phase:1,pass,log,msg:apple,tag:fruit\"\n",
        "SecRuleRemoveByTag fruit\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:19202,phase:1,pass,log,msg:pear,tag:fruit\"\n",
        "SecRuleRemoveByMsg \"apple label\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:19203,phase:1,pass,log,msg:pear,tag:other\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:19204,phase:1,pass,log,msg:pineapple,tag:fruitful\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:19205,phase:2,pass,log,msg:phase-two,tag:other\"\n",
    )).unwrap().with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        *events.0.lock().unwrap(),
        vec![(1, 19203), (1, 19204), (2, 19205)]
    );
}

#[test]
fn startup_remove_by_msg_quoted_multiword_matches_native_and_is_transaction_local() {
    let fixture = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7101,phase:1,pass,msg:'keep pear label'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7102,phase:1,pass,msg:'remove pear label'\"\n",
    );
    let positive = Engine.load(fixture).unwrap();
    let mut actual = Vec::new();
    for method in ["GET", "POST", "GET"] {
        let mut tx = positive.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        actual.push(tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>());
    }
    assert_eq!(actual, vec![vec![7101, 7102], vec![], vec![7101, 7102]]);

    // Exact public T865 counterexample: ordinary quoted multiword selector.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7101,phase:1,pass,msg:'keep pear label'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7102,phase:1,pass,msg:'remove pear label'\"\n",
            "SecRuleRemoveByMsg \"remove pear label\"\n",
        ))
        .unwrap();
    let mut actual = Vec::new();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        actual.push(tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>());
    }
    assert_eq!(actual, vec![vec![7101], vec![], vec![7101]]);
}

#[test]
fn startup_remove_by_msg_selector_error_controls() {
    for directive in [
        "SecRuleRemoveByMsg",
        "SecRuleRemoveByMsg \"\"",
        "SecRuleRemoveByMsg \"unterminated",
        "SecRuleRemoveByMsg \"two\" trailing",
        "SecRuleRemoveByMsg \"a\"b\"",
    ] {
        assert!(
            Engine
                .load(&format!("SecRuleEngine On\n{directive}\n"))
                .is_err(),
            "{directive}"
        );
    }
    // The legacy unquoted one-word form remains supported.
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleRemoveByMsg pear\n")
            .is_ok()
    );
}

#[test]
fn startup_remove_by_metadata_supports_unmatched_and_repeated_selectors_and_rejects_empty() {
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    #[derive(Clone, Debug)]
    struct Ids(std::sync::Arc<std::sync::Mutex<Vec<modsec::RuleId>>>);
    impl modsec::Observer for Ids {
        fn on_phase(&self, _: modsec::PhaseEvent) {}
        fn on_rule_context(&self, event: modsec::RuleObservation) {
            self.0.lock().unwrap().push(event.rule.rule_id);
        }
    }
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleRemoveByTag fruit\nSecRuleRemoveByTag fruit\nSecRuleRemoveByMsg missing\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:19211,phase:1,pass,nolog,tag:fruit\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:19212,phase:1,pass,nolog,tag:control\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:19213,phase:1,pass,nolog,msg:missing,tag:fruit\"\n",
        ))
        .unwrap().with_phase_observer(Ids(events.clone()));
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(*events.lock().unwrap(), vec![19212]);
    for directive in ["SecRuleRemoveByTag", "SecRuleRemoveByMsg"] {
        assert!(
            Engine
                .load(&format!("SecRuleEngine On\n{directive}\n"))
                .is_err()
        );
    }
}

mod retained_projection_supplement {
    use modsec::{Engine, Outcome, Request};

    fn check_fixture(updated: &str, control: &str, cases: &str, expected: &str, ids: [u64; 2]) {
        let updated = Engine.load(updated).unwrap();
        let control = Engine.load(control).unwrap();
        let mut count = 0;
        for line in cases.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let is_updated = fields[0] == "updated";
            let rules = if is_updated { &updated } else { &control };
            let mut tx = rules.transaction(Request::with_uri(b"GET", fields[2].as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            if fields[1] == "all-miss" {
                assert!(tx.messages().is_empty(), "{}", fields[1]);
            } else {
                assert_eq!(tx.messages().len(), 1, "{}", fields[1]);
                let message = &tx.messages()[0];
                assert_eq!(message.rule_id, ids[usize::from(!is_updated)]);
                assert_eq!(message.message.as_deref(), Some("fruit-label"));
                assert_eq!(message.logdata.as_deref(), Some(expected), "{}", fields[1]);
            }
            count += 1;
        }
        assert_eq!(count, 5);
    }

    #[test]
    fn public_shared_name_cases() {
        check_fixture(
            include_str!("fixtures/t1864-retained/shared/updated.conf"),
            include_str!("fixtures/t1864-retained/shared/control.conf"),
            include_str!("fixtures/t1864-retained/shared/cases.tsv"),
            "ARGS_GET:fruit|apple",
            [32030, 32031],
        );
    }

    #[test]
    fn public_distinct_name_cases() {
        check_fixture(
            include_str!("fixtures/t1864-retained/distinct/updated.conf"),
            include_str!("fixtures/t1864-retained/distinct/control.conf"),
            include_str!("fixtures/t1864-retained/distinct/cases.tsv"),
            "ARGS_GET:fruit|pear",
            [32032, 32033],
        );
    }

    #[test]
    fn public_distinct_new_pair_cases() {
        check_fixture(
            include_str!("fixtures/t1864-retained/new-pair/updated.conf"),
            include_str!("fixtures/t1864-retained/new-pair/control.conf"),
            include_str!("fixtures/t1864-retained/new-pair/cases.tsv"),
            "ARGS_GET:fruit|fig",
            [32130, 32131],
        );
    }
}

#[test]
fn emitted_message_origins_follow_native_target_update_scanner_lines() {
    let cases = [
        (
            "by-message-before",
            "SecRuleUpdateTargetByMsg 'fruit-message' \"ARGS_GET:added\"",
            &[][..],
            false,
            3usize,
        ),
        (
            "by-tag-after",
            "SecRuleUpdateTargetByTag 'fruit-tag' \"ARGS_GET:added\"",
            &[][..],
            true,
            3,
        ),
        (
            "by-id-before-crlf",
            "SecRuleUpdateTargetById 32903 \"ARGS_GET:added\"",
            &["", ""][..],
            false,
            3,
        ),
        (
            "by-message-space-blank",
            "SecRuleUpdateTargetByMsg 'fruit-message' \"ARGS_GET:added\"",
            &["  ", ""][..],
            false,
            5,
        ),
        (
            "unknown-message",
            "SecRuleUpdateTargetByMsg 'unknown-label' \"ARGS_GET:added\"",
            &[][..],
            false,
            3,
        ),
        (
            "repeated",
            "SecRuleUpdateTargetByMsg 'fruit-message' \"ARGS_GET:added\"\nSecRuleUpdateTargetByTag 'fruit-tag' \"ARGS_GET:added\"",
            &[][..],
            false,
            3,
        ),
    ];
    for (index, (name, update, blank_rows, after_rule, expected_reported_first)) in
        cases.into_iter().enumerate()
    {
        let id = 32903 + index as u64;
        let rule = format!(
            "SecRule ARGS_GET:original \"@streq apple\" \"id:{id},phase:1,pass,log,tag:'fruit-tag',msg:'fruit-message',setvar:TX.fruit=apple\""
        );
        let readback = format!(
            "SecRule TX:fruit \"@streq apple\" \"id:{},phase:1,pass,log,msg:'fruit-readback'\"",
            id + 100
        );
        let mut lines = vec!["SecRuleEngine On".to_owned(), "# fruit".to_owned()];
        if after_rule {
            lines.push(rule.clone());
            lines.extend(update.lines().map(str::to_owned));
        } else {
            lines.extend(update.lines().map(str::to_owned));
            lines.extend(blank_rows.iter().map(|row| (*row).to_owned()));
            lines.push(rule.clone());
        }
        lines.push(readback);
        let separator = if name == "by-id-before-crlf" {
            "\r\n"
        } else {
            "\n"
        };
        let source = format!("{}{}", lines.join(separator), separator);
        let rules = Engine
            .load_sources(&[ConfigSource::new("fruit-origin.conf", &source)])
            .unwrap();
        let physical = rules.rule_origin(id).unwrap().line();
        let mut tx = rules.transaction(Request::with_uri(
            b"GET",
            b"/fruit?original=apple&added=pear",
        ));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{name}"
        );
        assert_eq!(tx.messages().len(), 2, "{name}");
        assert_eq!(
            tx.message_contexts()[0].origin.as_ref().unwrap().line,
            expected_reported_first,
            "{name}"
        );
        assert_eq!(
            tx.message_contexts()[1].origin.as_ref().unwrap().line,
            expected_reported_first + 1,
            "{name}"
        );
        assert_eq!(rules.rule_origin(id).unwrap().line(), physical, "{name}");
        assert_eq!(
            physical,
            lines.iter().position(|line| line == &rule).unwrap() + 1,
            "{name}"
        );
    }
}

#[path = "target_update_group/combined_args_append.rs"]
mod combined_args_append;
