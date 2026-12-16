use modsec::{Engine, Header, Outcome, Request};

fn run(name: &[u8], value: &[u8]) -> Outcome {
    let engine = Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:x-fruit-stand \"@streq apple\" \"id:14650,phase:1,pass,nolog,setvar:TX.seen=%{MATCHED_VAR_NAME}\"\nSecRule TX:seen \"@streq REQUEST_HEADERS:X-Fruit-Stand\" \"id:14651,phase:1,deny,status:451\"\n").unwrap();
    let headers = [Header { name, value }];
    let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap()
}

fn response_run(headers: &[Header<'_>]) -> (Outcome, Vec<modsec::RuleMessage>) {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_HEADERS:x-fruit-stand \"@streq apple\" \"id:14652,phase:3,pass,log,msg:'keyed response',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    let mut tx = engine.transaction(Request::new("GET").with_response_headers(headers));
    let outcome = tx.process_response_headers().unwrap();
    (outcome, tx.messages().to_vec())
}

#[test]
fn keyed_header_name_uses_retained_header_spelling() {
    assert_eq!(
        run(b"X-Fruit-Stand", b"apple"),
        Outcome::Deny {
            status: 451,
            rule_id: 14651
        }
    );
    assert_eq!(run(b"x-fruit-stand", b"apple"), Outcome::Continue);
    assert_eq!(run(b"X-Fruit-Stand", b"pear"), Outcome::Continue);
}

#[test]
fn response_keyed_header_reports_physical_name_and_candidate_bytes() {
    for (name, value, matched) in [
        (b"X-Fruit-Stand".as_slice(), b"apple".as_slice(), true),
        (b"x-fruit-stand", b"apple", true),
        (b"X-Fruit-Stand", b"pear", false),
    ] {
        let headers = [Header { name, value }];
        let (outcome, messages) = response_run(&headers);
        assert_eq!(outcome, Outcome::Continue);
        assert_eq!(messages.len(), usize::from(matched));
        if matched {
            assert_eq!(
                messages[0].logdata.as_deref(),
                Some(if name[0] == b'X' {
                    "RESPONSE_HEADERS:X-Fruit-Stand=apple"
                } else {
                    "RESPONSE_HEADERS:x-fruit-stand=apple"
                })
            );
        }
    }
    let (outcome, messages) = response_run(&[]);
    assert_eq!(outcome, Outcome::Continue);
    assert!(messages.is_empty());
}

#[test]
fn duplicate_keyed_headers_choose_the_first_matching_candidate_in_input_order() {
    let upper = Header {
        name: b"X-Fruit-Stand",
        value: b"apple",
    };
    let lower = Header {
        name: b"x-fruit-stand",
        value: b"pear",
    };
    for headers in [[upper, lower], [lower, upper]] {
        let engine = Engine
            .load("SecRuleEngine On\nSecRule REQUEST_HEADERS:x-fruit-stand \"@streq apple\" \"id:14653,phase:1,pass,log,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n")
            .unwrap();
        let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some("REQUEST_HEADERS:X-Fruit-Stand=apple")
        );
    }
}

#[test]
fn duplicate_response_header_matching_value_retains_its_own_spelling() {
    let upper_miss = Header {
        name: b"X-Fruit-Stand",
        value: b"pear",
    };
    let lower_match = Header {
        name: b"x-fruit-stand",
        value: b"apple",
    };
    for headers in [[upper_miss, lower_match], [lower_match, upper_miss]] {
        let (outcome, messages) = response_run(&headers);
        assert_eq!(outcome, Outcome::Continue);
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0].logdata.as_deref(),
            Some("RESPONSE_HEADERS:x-fruit-stand=apple")
        );
    }
}

#[test]
fn keyed_header_identity_survives_value_changing_transform_and_duplicate_candidates() {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:x-fruit-stand \"@streq apple\" \"id:14654,phase:1,pass,log,t:lowercase,logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    let upper_miss = Header {
        name: b"X-Fruit-Stand",
        value: b"pear",
    };
    let transformed = Header {
        name: b"x-fruit-stand",
        value: b"APPLE",
    };
    for headers in [[upper_miss, transformed], [transformed, upper_miss]] {
        let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some("REQUEST_HEADERS:x-fruit-stand=apple")
        );
    }
}

#[test]
fn multiple_keyed_header_groups_keep_each_direct_match_label_and_value_paired() {
    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit-A|REQUEST_HEADERS:X-Fruit-B \"@streq apple\" \"id:14655,phase:1,pass,log,msg:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();
    for (headers, expected) in [
        (
            [
                Header {
                    name: b"X-Fruit-A",
                    value: b"apple",
                },
                Header {
                    name: b"X-Fruit-B",
                    value: b"pear",
                },
            ],
            "REQUEST_HEADERS:X-Fruit-A=apple",
        ),
        (
            [
                Header {
                    name: b"X-Fruit-A",
                    value: b"pear",
                },
                Header {
                    name: b"X-Fruit-B",
                    value: b"apple",
                },
            ],
            "REQUEST_HEADERS:X-Fruit-B=apple",
        ),
    ] {
        let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
    }
}

#[test]
fn interleaved_duplicate_labels_keep_the_matching_value_with_each_group() {
    let engine = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit-A|REQUEST_HEADERS:X-Fruit-B \"@streq apple\" \"id:14656,phase:1,pass,log,msg:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    ))
    .unwrap();
    let a_pear = Header {
        name: b"X-Fruit-A",
        value: b"pear",
    };
    let b_apple = Header {
        name: b"X-Fruit-B",
        value: b"apple",
    };
    let a_apple = Header {
        name: b"X-Fruit-A",
        value: b"apple",
    };
    let b_pear = Header {
        name: b"X-Fruit-B",
        value: b"pear",
    };
    // Interleave duplicate physical labels so selector-group identity, rather
    // than a global name/value search, must determine the retained context.
    for headers in [
        [a_pear, b_apple, a_apple, b_pear],
        [b_pear, a_apple, b_apple, a_pear],
    ] {
        let expected = "REQUEST_HEADERS:X-Fruit-B=apple";
        let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
    }
}

#[test]
fn direct_keyed_union_retains_first_match_of_final_selector_group() {
    for (targets, expected) in [
        (
            "REQUEST_HEADERS:X-Fruit-A|REQUEST_HEADERS:X-Fruit-B",
            "REQUEST_HEADERS:X-Fruit-B=apple",
        ),
        (
            "REQUEST_HEADERS:X-Fruit-B|REQUEST_HEADERS:X-Fruit-A",
            "REQUEST_HEADERS:X-Fruit-A=apple",
        ),
    ] {
        let rule = format!(
            "SecRuleEngine On\nSecRule {targets} \"@streq apple\" \"id:14657,phase:1,pass,log,msg:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}',logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}'\n"
        );
        let engine = Engine.load(&rule).unwrap();
        let a_pear = Header {
            name: b"X-Fruit-A",
            value: b"pear",
        };
        let b_apple = Header {
            name: b"X-Fruit-B",
            value: b"apple",
        };
        let a_apple = Header {
            name: b"X-Fruit-A",
            value: b"apple",
        };
        let b_pear = Header {
            name: b"X-Fruit-B",
            value: b"pear",
        };
        for headers in [
            [a_pear, b_apple, a_apple, b_pear],
            [b_pear, a_apple, b_apple, a_pear],
        ] {
            let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 1);
            assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
        }
    }
}

#[test]
fn keyed_union_plural_readback_for_both_and_single_hits_in_both_target_orders() {
    let a = Header {
        name: b"X-Fruit-A",
        value: b"apple",
    };
    let b = Header {
        name: b"X-Fruit-B",
        value: b"banana",
    };
    let b_miss = Header {
        name: b"X-Fruit-B",
        value: b"pear",
    };
    for (targets, selected, selected_value, plural_names, plural_values) in [
        (
            "REQUEST_HEADERS:X-Fruit-A|REQUEST_HEADERS:X-Fruit-B",
            "REQUEST_HEADERS:X-Fruit-B",
            "banana",
            "REQUEST_HEADERS:X-Fruit-A",
            "apple",
        ),
        (
            "REQUEST_HEADERS:X-Fruit-B|REQUEST_HEADERS:X-Fruit-A",
            "REQUEST_HEADERS:X-Fruit-A",
            "apple",
            "REQUEST_HEADERS:X-Fruit-A",
            "apple",
        ),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {targets} \"@rx ^(apple|banana)$\" \"id:14658,phase:1,pass,log,msg:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}|%{{MATCHED_VARS_NAMES}}=%{{MATCHED_VARS}}',logdata:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}|%{{MATCHED_VARS_NAMES}}=%{{MATCHED_VARS}}',setvar:TX.copy=%{{MATCHED_VARS_NAMES}}\"\nSecAction \"id:14659,phase:1,pass,log,msg:'copy=%{{TX.copy}}'\"\n"
            ))
            .unwrap();
        // Both targets match. Direct context follows candidate evaluation;
        // plural metadata follows the collection projection and may differ
        // from the scalar context. A later rule has no direct context, while
        // the explicitly copied TX value survives.
        for both in [[a, b], [b, a]] {
            let mut tx = rules.transaction(Request::new("GET").with_headers(&both));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 2);
            let expected =
                format!("{selected}={selected_value}|{plural_names}={plural_values}");
            assert_eq!(tx.messages()[0].message.as_deref(), Some(expected.as_str()));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected.as_str()));
            let copied = format!("copy={plural_names}");
            assert_eq!(tx.messages()[1].message.as_deref(), Some(copied.as_str()));
        }

        // With only A matching, both projections identify A.
        let one_hit = [a, b_miss];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&one_hit));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 2);
        let only_a = "REQUEST_HEADERS:X-Fruit-A";
        let expected = format!("{only_a}=apple|{only_a}=apple");
        assert_eq!(tx.messages()[0].message.as_deref(), Some(expected.as_str()));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected.as_str()));
        let copied_a = format!("copy={only_a}");
        assert_eq!(tx.messages()[1].message.as_deref(), Some(copied_a.as_str()));

        // Only B is a hit: the plural projection skips the first declared
        // target when it has no successful candidate.
        let a_miss = Header {
            name: b"X-Fruit-A",
            value: b"pear",
        };
        let only_b = [a_miss, b];
        let mut tx = rules.transaction(Request::new("GET").with_headers(&only_b));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 2);
        let expected = "REQUEST_HEADERS:X-Fruit-B=banana|REQUEST_HEADERS:X-Fruit-B=banana";
        assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
        assert_eq!(
            tx.messages()[1].message.as_deref(),
            Some("copy=REQUEST_HEADERS:X-Fruit-B")
        );
    }
}

#[test]
fn keyed_union_plural_value_and_name_projection_are_independent_of_scalar_match() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit-Kiwi|REQUEST_HEADERS:X-Fruit-Papaya|REQUEST_HEADERS:X-Fruit-Mango \"@rx .+\" \"id:14660,phase:1,pass,log,msg:'%{MATCHED_VAR_NAME}|%{MATCHED_VARS_NAMES}|%{MATCHED_VAR}|%{MATCHED_VARS}',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VARS_NAMES}|%{MATCHED_VAR}|%{MATCHED_VARS}',setvar:TX.copy_name=%{MATCHED_VARS_NAMES},setvar:TX.copy_value=%{MATCHED_VARS}\"\nSecAction \"id:14661,phase:1,pass,log,msg:'copy=%{TX.copy_name}|%{TX.copy_value}'\"\n",
        )
        .unwrap();
    let headers = [
        Header {
            name: b"X-Fruit-Kiwi",
            value: b"kiwi",
        },
        Header {
            name: b"X-Fruit-Papaya",
            value: b"papaya",
        },
        Header {
            name: b"X-Fruit-Mango",
            value: b"mango",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    let expected = "REQUEST_HEADERS:X-Fruit-Mango|REQUEST_HEADERS:X-Fruit-Kiwi|mango|kiwi";
    assert_eq!(tx.messages()[0].message.as_deref(), Some(expected));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected));
    assert_eq!(
        tx.messages()[1].message.as_deref(),
        Some("copy=REQUEST_HEADERS:X-Fruit-Kiwi|kiwi")
    );
}

#[test]
fn native_three_label_fixture_matches_public_plural_readback_controls() {
    const CONFIG: &str =
        include_str!("../../../verification/gaps/T1576-native/target-order-matrix/triple-abc.conf");
    let rules = Engine.load(CONFIG).unwrap();
    for reverse in [false, true] {
        for mode in ["both", "only-kiwi", "only-papaya", "miss", "absent", "both"] {
            let fruits = [
                (b"X-Kiwi".as_slice(), b"kiwi".as_slice()),
                (b"X-Papaya".as_slice(), b"papaya".as_slice()),
                (b"X-Mango".as_slice(), b"mango".as_slice()),
            ];
            let headers: Vec<_> = if mode == "absent" {
                Vec::new()
            } else {
                let mut selected: Vec<_> = fruits
                    .iter()
                    .map(|(name, value)| {
                        let value = match mode {
                            "both" => *value,
                            "only-kiwi" if *name == b"X-Kiwi" => *value,
                            "only-papaya" if *name == b"X-Papaya" => *value,
                            _ => b"pear",
                        };
                        Header { name, value }
                    })
                    .collect();
                if reverse {
                    selected.reverse();
                }
                selected
            };
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            if mode == "both" {
                assert_eq!(tx.messages().len(), 2);
                let first = "sn=REQUEST_HEADERS:X-Mango;pn=REQUEST_HEADERS:X-Kiwi;sv=mango;pv=kiwi";
                let second = "sn=;pn=;sv=;pv=;copy_sn=REQUEST_HEADERS:X-Mango;copy_pn=REQUEST_HEADERS:X-Kiwi;copy_sv=mango;copy_pv=kiwi";
                assert_eq!(tx.messages()[0].message.as_deref(), Some(first));
                assert_eq!(tx.messages()[0].logdata.as_deref(), Some(first));
                assert_eq!(tx.messages()[1].message.as_deref(), Some(second));
                assert_eq!(tx.messages()[1].logdata.as_deref(), Some(second));
            } else if mode == "only-kiwi" || mode == "only-papaya" {
                assert_eq!(tx.messages().len(), 2);
                let (name, value) = if mode == "only-kiwi" {
                    ("REQUEST_HEADERS:X-Kiwi", "kiwi")
                } else {
                    ("REQUEST_HEADERS:X-Papaya", "papaya")
                };
                let first = format!("sn={name};pn={name};sv={value};pv={value}");
                let second = format!(
                    "sn=;pn=;sv=;pv=;copy_sn={name};copy_pn={name};copy_sv={value};copy_pv={value}"
                );
                assert_eq!(tx.messages()[0].message.as_deref(), Some(first.as_str()));
                assert_eq!(tx.messages()[0].logdata.as_deref(), Some(first.as_str()));
                assert_eq!(tx.messages()[1].message.as_deref(), Some(second.as_str()));
                assert_eq!(tx.messages()[1].logdata.as_deref(), Some(second.as_str()));
            } else {
                assert_eq!(tx.messages().len(), 1);
                let empty = "sn=;pn=;sv=;pv=;copy_sn=;copy_pn=;copy_sv=;copy_pv=";
                assert_eq!(tx.messages()[0].message.as_deref(), Some(empty));
                assert_eq!(tx.messages()[0].logdata.as_deref(), Some(empty));
            }
        }
    }
}
