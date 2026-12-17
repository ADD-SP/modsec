use modsec::{Engine, Outcome, Request};
use std::fs;

#[test]
fn current_rule_logdata_expands_tx_for_ordinary_rules_and_preserves_controls() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:logdata \"@streq fruit=apple\" \"id:61002,phase:1,pass,log,msg:'dynamic-hit',logdata:'fruit=%{TX.fruit}'\"\n",
            "SecRule RULE:logdata \"@streq literal-fruit\" \"id:61004,phase:1,pass,log,msg:'literal-hit',logdata:'literal-fruit'\"\n",
            "SecRule RULE:logdata \"@streq fruit=\" \"id:61006,phase:1,pass,log,msg:'absent-is-empty',logdata:'fruit=%{TX.absent}'\"\n",
        ))
        .unwrap();

    for (fruit, expected_id) in [
        (b"apple".as_slice(), Some(61002)),
        (b"pear".as_slice(), None),
        (b"plum".as_slice(), Some(61006)),
    ] {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.tx_set("fruit", fruit).unwrap();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        assert_eq!(
            expected_id.is_some_and(|id| ids.contains(&id)),
            expected_id.is_some(),
            "{ids:?}"
        );
    }
}

#[test]
fn inherited_parent_logdata_is_expanded_when_later_chain_member_selects_it() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:fruit \"@streq apple\" \"id:61010,phase:1,pass,chain,log,logdata:'fruit=%{TX.fruit}'\"\n",
            "SecRule RULE:logdata \"@streq fruit=apple\" \"log,msg:'inherited-hit'\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:61011,phase:1,pass,chain,log,logdata:'fruit=%{TX.fruit}'\"\n",
            "SecRule RULE:logdata \"@streq fruit=apple\" \"log,msg:'must-not-match'\"\n",
        ))
        .unwrap();

    for (fruit, should_match) in [(b"apple".as_slice(), true), (b"pear".as_slice(), false)] {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.tx_set("fruit", fruit).unwrap();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages()
                .iter()
                .any(|message| message.message.as_deref() == Some("inherited-hit")),
            should_match
        );
    }
}

#[test]
fn retained_logdata_treats_rule_message_as_empty_in_projection_context() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975930,phase:1,pass,log,msg:'longan',logdata:'self=%{RULE:msg}'\"\n",
        ))
        .unwrap();

    for method in ["PATCH", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let matched = method == "PATCH";
        assert_eq!(tx.messages().len(), usize::from(matched));
        if matched {
            let event = &tx.messages()[0];
            assert_eq!(event.message.as_deref(), Some("longan"));
            assert_eq!(event.logdata.as_deref(), Some("self="));
        }
    }
}

#[test]
fn dotted_rule_message_assignment_is_distinct_from_retained_logdata_projection() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975970,phase:1,pass,nolog,msg:'plum-%{TX.fruit}',setvar:TX.copied=%{RULE.msg},logdata:'self=%{RULE.msg}'\"\n",
        "SecRule TX:copied \"@streq plum-pear\" \"id:975971,phase:1,pass,log,msg:'copy-readback',logdata:'copy=%{TX.copied}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("PATCH"));
    tx.tx_set("fruit", b"pear").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let records = tx.messages();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].rule_id, 975971);
    assert_eq!(records[0].message.as_deref(), Some("copy-readback"));
    assert_eq!(records[0].logdata.as_deref(), Some("copy=plum-pear"));

    let mut miss = rules.transaction(Request::new("GET"));
    miss.tx_set("fruit", b"pear").unwrap();
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
}

#[test]
fn measured_rule_message_assignment_alias_spellings_keep_member_case_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975980,phase:1,pass,nolog,msg:'%{TX.fruit}',setvar:TX.dot=%{rule.msg},setvar:TX.colon=%{rule:msg},setvar:TX.upper=%{RULE.MSG}\"\n",
            "SecRule TX:dot \"@streq feijoa\" \"id:975981,phase:1,pass,log,msg:'dot-copy'\"\n",
            "SecRule TX:colon \"@streq feijoa\" \"id:975982,phase:1,pass,log,msg:'colon-copy'\"\n",
            "SecRule &TX:upper \"@eq 1\" \"id:975983,phase:1,pass,log,msg:'upper-present'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("PATCH"));
    tx.tx_set("fruit", b"feijoa").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.rule_id)
        .collect();
    assert_eq!(ids, [975981, 975982, 975983]);
}

#[test]
fn dotted_rule_logdata_assignment_uses_native_missing_tx_interpolation() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975984,phase:1,pass,nolog,logdata:'%{TX.missing}',setvar:TX.copy=%{RULE.logdata}\"\n",
            "SecRule &TX:copy \"@eq 1\" \"id:975985,phase:1,pass,log,msg:'copy-present'\"\n",
            "SecRule TX:copy \"@streq ''\" \"id:975986,phase:1,pass,log,msg:'copy-empty'\"\n",
            "SecRule TX:copy \"@rx ^$\" \"id:975987,phase:1,pass,log,msg:'copy-is-empty'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("PATCH"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [975985, 975987]
    );
}

#[test]
fn lower_case_rule_logdata_assignment_aliases_project_declared_value() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:976000,phase:1,pass,nolog,logdata:'fruit=%{TX.fruit}',setvar:TX.dot=%{rule.logdata},setvar:TX.colon=%{rule:logdata},setvar:TX.mixed=%{rUlE.LoGdAtA},setvar:TX.upper=%{RULE.LOGDATA}\"\n",
            "SecRule TX:dot \"@streq fruit=pear\" \"id:976001,phase:1,pass,log,msg:'dot-readback'\"\n",
            "SecRule TX:colon \"@streq fruit=pear\" \"id:976002,phase:1,pass,log,msg:'colon-readback'\"\n",
            "SecRule &TX:mixed \"@eq 1\" \"id:976003,phase:1,pass,log,msg:'mixed-member-is-empty'\"\n",
            "SecRule &TX:upper \"@eq 1\" \"id:976004,phase:1,pass,log,msg:'upper-member-is-empty'\"\n",
        ))
        .unwrap();

    for (method, fruit, expected) in [
        (
            "PATCH",
            Some(b"pear".as_slice()),
            vec![976001, 976002, 976003, 976004],
        ),
        ("PATCH", None, vec![976003, 976004]),
        ("GET", Some(b"pear".as_slice()), Vec::new()),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        if let Some(fruit) = fruit {
            tx.tx_set("fruit", fruit).unwrap();
        }
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
        assert_eq!(ids, expected);
    }
}

#[test]
fn mixed_ascii_rule_family_case_projects_lowercase_logdata_for_targets_and_assignments() {
    // Family matching is ASCII-insensitive, while the member remains exact.
    // Dot and colon macro spellings must select the ordinary SecRule's own
    // projected logdata; assignment variants read it at the same action point.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:979801,phase:1,pass,nolog,logdata:'fruit=%{TX.fruit}',setvar:TX.dot=%{rUlE.logdata}\"\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:979803,phase:1,pass,nolog,logdata:'fruit=%{TX.fruit}',setvar:TX.colon=%{RuLe:logdata}\"\n",
            "SecRule &TX:dot \"@eq 1\" \"id:979804,phase:1,pass,log,msg:'dot-present'\"\n",
            "SecRule TX:dot \"@streq fruit=pear\" \"id:979805,phase:1,pass,log,msg:'dot-value'\"\n",
            "SecRule &TX:colon \"@eq 1\" \"id:979806,phase:1,pass,log,msg:'colon-present'\"\n",
            "SecRule TX:colon \"@streq fruit=pear\" \"id:979807,phase:1,pass,log,msg:'colon-value'\"\n",
            "SecRule &TX:empty \"@eq 1\" \"id:979808,phase:1,pass,log,msg:'uppercase-member-present'\"\n",
            "SecRule TX:empty \"@rx ^$\" \"id:979809,phase:1,pass,log,msg:'uppercase-member-empty'\"\n",
            "SecRule &TX:mixed \"@eq 1\" \"id:979810,phase:1,pass,log,msg:'mixed-member-present'\"\n",
            "SecRule TX:mixed \"@rx ^$\" \"id:979811,phase:1,pass,log,msg:'mixed-member-empty'\"\n",
            "SecAction \"id:979812,phase:1,pass,nolog,setvar:TX.empty=%{rUlE.LOGDATA},setvar:TX.mixed=%{RULE.logData}\"\n",
        ))
        .unwrap();

    for (fruit, expected) in [
        (
            Some(b"pear".as_slice()),
            &[979804, 979805, 979806, 979807][..],
        ),
        (Some(b"plum".as_slice()), &[979804, 979806][..]),
        (None, &[979804, 979806][..]),
    ] {
        let mut tx = rules.transaction(Request::new("PATCH"));
        if let Some(fruit) = fruit {
            tx.tx_set("fruit", fruit).unwrap();
        }
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        assert_eq!(ids, expected);
        let projected = fruit.map_or(b"fruit=".as_slice(), |value| {
            if value == b"pear" {
                b"fruit=pear"
            } else {
                b"fruit=plum"
            }
        });
        assert_eq!(tx.tx_get("dot").unwrap(), Some(projected));
        assert_eq!(tx.tx_get("colon").unwrap(), Some(projected));
        assert_eq!(tx.tx_get("empty").unwrap(), Some(b"".as_slice()));
        assert_eq!(tx.tx_get("mixed").unwrap(), Some(b"".as_slice()));
    }
}

#[test]
fn public_native_979801_979803_dot_and_colon_fixtures_match_across_transactions() {
    use modsec::Header;

    let fixtures = [
        include_str!("../../../../verification/gaps/evidence/T1802/fixtures/original-dot.conf"),
        include_str!("../../../../verification/gaps/evidence/T1802/fixtures/original-colon.conf"),
    ];
    let inputs = include_str!("../../../../verification/gaps/evidence/T1802/fixtures/inputs.tsv");
    for fixture in fixtures {
        let rules = Engine.load(fixture).unwrap();
        for row in inputs.lines() {
            let mut fields = row.split('\t');
            let _label = fields.next().unwrap();
            let method = fields.next().unwrap();
            let uri = fields.next().unwrap();
            let fruit = fields.next().unwrap();
            let expected: &[u64] = if method == "PUT" {
                &[979801, 979803]
            } else {
                &[]
            };
            let headers = [
                Header {
                    name: b"Host",
                    value: b"fruit.invalid",
                },
                Header {
                    name: b"X-Fruit",
                    value: fruit.as_bytes(),
                },
            ];
            let response_headers = [Header {
                name: b"Content-Type",
                value: b"text/plain",
            }];
            let mut tx = rules.transaction(
                Request::with_uri(method.as_bytes(), uri.as_bytes())
                    .with_headers(&headers)
                    .with_response_headers(&response_headers),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("copy").unwrap().is_some(), method == "PUT");
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            let ids: Vec<_> = tx
                .messages()
                .iter()
                .map(|message| message.rule_id)
                .collect();
            assert_eq!(ids, expected);
            if method == "PUT" {
                assert_eq!(tx.tx_get("copy").unwrap(), Some(b"tamarind".as_slice()));
                assert_eq!(tx.messages()[0].logdata.as_deref(), Some("tamarind"));
                assert_eq!(tx.messages()[1].logdata.as_deref(), Some("tamarind"));
            } else {
                assert_eq!(tx.tx_get("copy").unwrap(), None);
                assert!(tx.messages().is_empty());
            }
        }
    }
}

#[test]
fn rule_logdata_projection_covers_ascii_family_member_delimiter_and_state_matrix() {
    let mut families = Vec::new();
    for casing in 0..16 {
        let family: String = "RULE"
            .chars()
            .enumerate()
            .map(|(index, character)| {
                if casing & (1 << index) == 0 {
                    character.to_ascii_lowercase()
                } else {
                    character
                }
            })
            .collect();
        families.push(family);
    }

    let mut cases = 0;
    for family in &families {
        for separator in [".", ":"] {
            for member in ["logdata", "LOGDATA", "LogData", "unknown"] {
                for source_kind in ["rule", "action"] {
                    for initial in ["missing", "empty", "present"] {
                        let mut config = String::from("SecRuleEngine On\n");
                        if initial == "empty" {
                            config.push_str(
                                "SecAction \"id:981001,phase:1,pass,nolog,setvar:TX.fruit=%{TX.absent}\"\n",
                            );
                        } else if initial == "present" {
                            config.push_str(
                                "SecAction \"id:981001,phase:1,pass,nolog,setvar:TX.fruit=tamarind\"\n",
                            );
                        }
                        let source = if source_kind == "rule" {
                            "SecRule REQUEST_METHOD \"@streq PUT\""
                        } else {
                            "SecAction"
                        };
                        config.push_str(&format!(
                            "{source} \"id:981010,phase:1,pass,log,msg:'rambutan',logdata:'crate-%{{TX.fruit}}',setvar:TX.copy=%{{{family}{separator}{member}}},setvar:TX.fruit=salak,setvar:TX.follow=%{{TX.fruit}}\"\n"
                        ));
                        config.push_str(
                            "SecRule TX:copy \"@streq crate-tamarind\" \"id:981020,phase:2,pass,log,msg:'later-read'\"\n",
                        );
                        let rules = Engine.load(&config).unwrap_or_else(|error| {
                            panic!("fixture should load ({family}{separator}{member}, {source_kind}, {initial}): {error}")
                        });
                        for method in ["PUT", "GET", "PUT"] {
                            let mut tx = rules
                                .transaction(Request::with_uri(method.as_bytes(), b"/orchard"));
                            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                            let matched = source_kind == "action" || method == "PUT";
                            let expected_copy = if !matched {
                                None
                            } else if source_kind == "rule" && member == "logdata" {
                                Some(if initial == "present" {
                                    b"crate-tamarind".as_slice()
                                } else {
                                    b"crate-".as_slice()
                                })
                            } else {
                                Some(b"".as_slice())
                            };
                            assert_eq!(
                                tx.tx_get("copy").unwrap(),
                                expected_copy,
                                "{family}{separator}{member}, {source_kind}, {initial}, {method}"
                            );
                            if matched {
                                assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"salak".as_slice()));
                                assert_eq!(tx.tx_get("follow").unwrap(), Some(b"salak".as_slice()));
                                assert_eq!(
                                    tx.messages()[0].logdata.as_deref(),
                                    Some("crate-salak")
                                );
                            } else {
                                assert_eq!(
                                    tx.tx_get("fruit").unwrap(),
                                    match initial {
                                        "present" => Some(b"tamarind".as_slice()),
                                        "empty" => Some(b"".as_slice()),
                                        _ => None,
                                    }
                                );
                                assert!(tx.messages().is_empty());
                            }
                            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
                            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
                            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
                            let later_read = tx
                                .messages()
                                .iter()
                                .any(|message| message.rule_id == 981020);
                            assert_eq!(
                                later_read,
                                expected_copy == Some(b"crate-tamarind".as_slice())
                            );
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 768);
}

#[test]
fn secaction_missing_match_logdata_assignment_continues() {
    // The public v3.0.17 paired fixture shows this SecAction has no match
    // context, but still expands MATCHED_VAR to empty and executes setvar.
    // Strict missing MATCHED_VAR errors are covered separately for ordinary
    // SecRule operator operands in dynamic_string_operands.rs.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:975987,phase:1,pass,nolog,logdata:'%{MATCHED_VAR}',setvar:TX.copy=%{RULE.logdata}\"\n",
            "SecRule &TX:copy \"@eq 1\" \"id:975988,phase:1,pass,log,msg:'copy-present'\"\n",
            "SecRule TX:copy \"@rx ^$\" \"id:975989,phase:1,pass,log,msg:'copy-empty'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [975988, 975989]
    );
}

#[test]
fn secaction_rule_logdata_assignment_is_empty_even_for_literal_declaration() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:976010,phase:1,pass,nolog,logdata:'plum',setvar:TX.copy=%{RULE.logdata}\"\n",
            "SecRule &TX:copy \"@eq 1\" \"id:976011,phase:1,pass,log,msg:'copy-present'\"\n",
            "SecRule TX:copy \"@rx ^$\" \"id:976012,phase:1,pass,log,msg:'copy-empty'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [976011, 976012]
    );
}

#[test]
fn paired_native_fixture_matrix_loads_and_runs_through_later_phases() {
    let fixture_dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/T1782/configs"
    );
    let entries = fs::read_dir(fixture_dir).unwrap();
    let mut count = 0;
    for entry in entries {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        let expected_load = !path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("11-");
        let loaded = Engine.load(&text);
        assert_eq!(loaded.is_ok(), expected_load, "{}", path.display());
        let Ok(rules) = loaded else {
            count += 1;
            continue;
        };
        for uri in ["/apple", "/pear"] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
            assert!(
                ids.contains(&9106) || ids.contains(&9107),
                "{} {uri}: {ids:?}",
                path.display()
            );
            assert!(
                ids.contains(&9102) || ids.contains(&9103),
                "{} {uri}: {ids:?}",
                path.display()
            );
            if uri == "/apple"
                && path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("01-match")
            {
                assert!(ids.contains(&9105), "{}: {ids:?}", path.display());
            }
        }
        count += 1;
    }
    assert_eq!(count, 480);
}

#[test]
fn unknown_rule_member_in_retained_logdata_expands_empty_without_masking_other_errors() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@streq PATCH" "id:975940,phase:1,pass,log,msg:'apricot',logdata:'self=%{RULE:unknown}tail'"#,
            "\n",
        ))
        .unwrap();

    for method in ["PATCH", "GET", "PATCH"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == "PATCH" {
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("self=tail"));
        } else {
            assert!(tx.messages().is_empty());
        }
    }
}

#[test]
fn retained_logdata_rule_member_family_is_case_and_delimiter_insensitive() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:975950,phase:1,pass,log,msg:'fruit',logdata:'a=%{RULE:unknown};b=%{rUlE:GuAvA};c=%{RULE.guava};d=%{RULE}'\"\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975951,phase:1,pass,log,msg:'rule-hit',logdata:'x%{RULE:unknown}y'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("PATCH"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let data: Vec<_> = tx
        .messages()
        .iter()
        .map(|message| message.logdata.as_deref())
        .collect();
    assert_eq!(data, [Some("a=;b=;c=;d="), Some("xy")]);
}

#[test]
fn retained_logdata_rejects_unknown_families_and_empty_rule_selectors_at_load() {
    for macro_text in [
        "%{REQUEST_BASENMAE}",
        "%{RULE:}",
        "%{RULE.}",
        "%{ORCHARD.logdata}",
        "%{ORCHARD:logdata}",
        "%{orchard}",
    ] {
        let rule = format!(
            "SecRuleEngine On\nSecAction \"id:975960,phase:1,pass,log,msg:'fruit',logdata:'{macro_text}'\"\n"
        );
        let error = Engine.load(&rule).expect_err(macro_text);
        assert_eq!(error.line(), 2, "{macro_text}");
        assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax, "{macro_text}");
    }
}

#[test]
fn guarded_fruit_assignment_dotted_logdata_flows_to_later_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:975990,phase:1,pass,nolog,logdata:'fruit=%{TX.fruit}',setvar:TX.copy=%{RULE.logdata}\"\n",
            "SecRule TX:copy \"@streq fruit=pear\" \"id:975991,phase:1,pass,log,msg:'retained-copy',logdata:'downstream=%{TX.copy}'\"\n",
        ))
        .unwrap();

    let mut missing = rules.transaction(Request::new("PATCH"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(missing.messages().is_empty());

    let mut present = rules.transaction(Request::new("PATCH"));
    present.tx_set("fruit", b"pear").unwrap();
    assert_eq!(
        present.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(present.messages().len(), 1);
    assert_eq!(present.messages()[0].rule_id, 975991);
    assert_eq!(
        present.messages()[0].message.as_deref(),
        Some("retained-copy")
    );
    assert_eq!(
        present.messages()[0].logdata.as_deref(),
        Some("downstream=fruit=pear")
    );
}
