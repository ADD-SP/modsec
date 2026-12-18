use modsec::{Argument, Engine, Header, LoadErrorKind, Outcome, Request};

// Related argument projection, variable and count suites share this process.
#[path = "request_count/arguments.rs"]
mod arguments;
#[path = "request_count/capture_readback.rs"]
mod capture_readback;
#[path = "request_count/count_addition_prototype.rs"]
mod count_addition_prototype;
#[path = "request_count/host_selectors.rs"]
mod host_selectors;
#[path = "request_count/readback.rs"]
mod readback;
#[path = "request_count/regex_admission.rs"]
mod regex_admission;
#[path = "request_count/request_variable_rules.rs"]
mod request_variable_rules;
#[path = "request_count/scalar_inputs.rs"]
mod scalar_inputs;
#[path = "request_count/variables.rs"]
mod variables;

#[test]
fn slash_query_plural_setvar_copies_keep_physical_match_context() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET_NAMES:/^p/ \"@rx ^p\" \"id:240804,phase:1,pass,log,msg:'fruit',logdata:'%{MATCHED_VAR}|%{MATCHED_VAR_NAME}|%{MATCHED_VARS}|%{MATCHED_VARS_NAMES}',setvar:tx.scalar=%{MATCHED_VAR},setvar:tx.pluralv=%{MATCHED_VARS},setvar:tx.pluraln=%{MATCHED_VARS_NAMES}\"\n",
        "SecAction \"id:240820,phase:1,pass,log,msg:'immediate',logdata:'%{TX.scalar}|%{TX.pluralv}|%{TX.pluraln}'\"\n",
        "SecAction \"id:240821,phase:2,pass,log,msg:'later',logdata:'%{TX.scalar}|%{TX.pluralv}|%{TX.pluraln}'\"\n",
    ))
    .expect("plural-copy fixture loads");
    let cases: [(&[Argument<'_>], &str, &str); 4] = [
        (
            &[
                Argument {
                    name: b"persimmon",
                    value: b"APPLE",
                },
                Argument {
                    name: b"papaya",
                    value: b"PEAR",
                },
                Argument {
                    name: b"persimmon",
                    value: b"PLUM",
                },
            ],
            "papaya|persimmon|ARGS_GET_NAMES:persimmon",
            "papaya|persimmon|ARGS_GET_NAMES:persimmon",
        ),
        (
            &[
                Argument {
                    name: b"papaya",
                    value: b"PLUM",
                },
                Argument {
                    name: b"persimmon",
                    value: b"PEAR",
                },
                Argument {
                    name: b"papaya",
                    value: b"APPLE",
                },
            ],
            "persimmon|papaya|ARGS_GET_NAMES:papaya",
            "persimmon|papaya|ARGS_GET_NAMES:papaya",
        ),
        (
            &[Argument {
                name: b"persimmon",
                value: b"APPLE",
            }],
            "persimmon|persimmon|ARGS_GET_NAMES:persimmon",
            "persimmon|persimmon|ARGS_GET_NAMES:persimmon",
        ),
        (
            &[Argument {
                name: b"basket",
                value: b"PEAR",
            }],
            "||",
            "||",
        ),
    ];
    for (args, immediate, later) in cases {
        let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(args), None));
        tx.process_request_headers().expect("headers process");
        let first = tx.messages();
        if immediate == "||" {
            assert_eq!(first.len(), 1);
            assert_eq!(first[0].logdata.as_deref(), Some("||"));
            tx.process_request_body().expect("body process");
            assert_eq!(
                tx.messages()
                    .last()
                    .and_then(|message| message.logdata.as_deref()),
                Some("||")
            );
            continue;
        }
        assert_eq!(
            first[0].logdata.as_deref(),
            Some(match args.len() {
                3 =>
                    if args[0].name == b"persimmon" {
                        "papaya|ARGS_GET_NAMES:papaya|persimmon|ARGS_GET_NAMES:persimmon"
                    } else {
                        "persimmon|ARGS_GET_NAMES:persimmon|papaya|ARGS_GET_NAMES:papaya"
                    },
                _ => "persimmon|ARGS_GET_NAMES:persimmon|persimmon|ARGS_GET_NAMES:persimmon",
            })
        );
        assert_eq!(first[1].logdata.as_deref(), Some(immediate));
        tx.process_request_body().expect("body process");
        let all = tx.messages();
        assert_eq!(all[1].logdata.as_deref(), Some(immediate));
        assert_eq!(
            all.last().and_then(|message| message.logdata.as_deref()),
            Some(later)
        );
    }
}

#[test]
fn positive_argument_name_pattern_count_tracks_selected_members() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &ARGS_GET:/^hamper_/ \"@eq 3\" \"id:220101,phase:1,pass,log,msg:'filtered-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}',setvar:TX.count=%{MATCHED_VAR}\"\n",
        "SecRule TX:count \"@streq 3\" \"id:220102,phase:1,pass,log,msg:'count-readback'\"\n",
        "SecRule &ARGS_GET:fruit \"@eq 1\" \"id:220103,phase:1,pass,log,msg:'literal-control'\"\n",
        "SecRule &ARGS_GET \"@eq 4\" \"id:220104,phase:1,pass,log,msg:'whole-control'\"\n",
    )).expect("count-pattern fixture loads");
    let args = [
        Argument {
            name: b"hamper_apple",
            value: b"pear",
        },
        Argument {
            name: b"hamper_apple",
            value: b"",
        },
        Argument {
            name: b"hamper_plum",
            value: b"apple",
        },
        Argument {
            name: b"fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    tx.process_request_headers().unwrap();
    let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
    assert_eq!(ids, [220101, 220102, 220103, 220104]);
    let count = tx.messages().iter().find(|m| m.rule_id == 220101).unwrap();
    assert_eq!(count.logdata.as_deref(), Some("3;ARGS_GET:regex(^hamper_)"));
}

#[test]
fn mixed_case_query_pattern_count_and_value_selection_preserve_source_names() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS_GET:/^crate_/ \"@eq 2\" \"id:220111,phase:1,pass,log,msg:'pattern-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}'\"\n",
            "SecRule ARGS_GET:/^crate_/ \"@streq pear\" \"id:220112,phase:1,pass,log,msg:'pattern-value',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}'\"\n",
        ))
        .expect("mixed-case query pattern rules load");
    let args = [
        Argument {
            name: b"Crate_64",
            value: b"pear",
        },
        Argument {
            name: b"noise",
            value: b"plum",
        },
        Argument {
            name: b"crate_65",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(
        messages
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [220111, 220112]
    );
    assert_eq!(
        messages[0].logdata.as_deref(),
        Some("2;ARGS_GET:regex(^crate_)")
    );
    assert_eq!(
        messages[1].logdata.as_deref(),
        Some("pear;ARGS_GET:crate_65")
    );
}

#[test]
fn get_name_pattern_count_and_values_follow_original_name_candidates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS_GET_NAMES:/^hamper$/ \"@eq 2\" \"id:220121,phase:1,pass,log,msg:'name-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}',setvar:TX.count=%{MATCHED_VAR}\"\n",
            "SecRule ARGS_GET_NAMES:/^hamper$/ \"@rx (?i)^hamper$\" \"id:220122,phase:1,pass,log,msg:'name-value',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}',setvar:TX.hits=+1,setvar:TX.name=%{MATCHED_VAR},setvar:TX.value=%{MATCHED_VAR}\"\n",
            "SecRule TX:count \"@streq 2\" \"id:220123,phase:1,pass,log,msg:'later-count'\"\n",
            "SecRule TX:name \"@streq hamper\" \"id:220124,phase:1,pass,log,msg:'later-name'\"\n",
            "SecRule TX:hits \"@eq 2\" \"id:220126,phase:1,pass,log,msg:'later-effects',logdata:'%{TX.hits};%{TX.name};%{TX.value}'\"\n",
            "SecRule &ARGS_GET_NAMES:/^(?-i)hamper$/ \"@eq 1\" \"id:220125,phase:1,pass,log,msg:'inline-reset'\"\n",
        ))
        .expect("ARGS_GET_NAMES pattern rules load");
    let args = [
        Argument {
            name: b"HaMpEr",
            value: b"pear",
        },
        Argument {
            name: b"hamper",
            value: b"plum",
        },
        Argument {
            name: b"other",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(
        messages
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [220121, 220122, 220123, 220124, 220126, 220125]
    );
    assert_eq!(
        messages[0].logdata.as_deref(),
        Some("2;ARGS_GET_NAMES:regex(^hamper$)")
    );
    assert_eq!(
        messages[1].logdata.as_deref(),
        Some("hamper;ARGS_GET_NAMES:hamper")
    );
    assert_eq!(messages[4].logdata.as_deref(), Some("2;hamper;hamper"));
}

#[test]
fn interleaved_repeated_pattern_name_retains_native_selected_candidate() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET_NAMES:/^m/ \"@rx (?i)^m\" \"id:236103,phase:1,pass,log,msg:'selected',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}',setvar:TX.hits=+1,setvar:TX.name=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:hits \"@eq 3\" \"id:236106,phase:1,pass,log,msg:'later',logdata:'%{TX.hits};%{TX.name}'\n",
    )).expect("selected-name rules load");
    let cases: [(&[Argument<'_>], &str); 6] = [
        (
            &[
                Argument {
                    name: b"melon",
                    value: b"GUAVA",
                },
                Argument {
                    name: b"mango",
                    value: b"PLUM",
                },
                Argument {
                    name: b"melon",
                    value: b"PEACH",
                },
            ],
            "mango",
        ),
        (
            &[
                Argument {
                    name: b"mango",
                    value: b"PEACH",
                },
                Argument {
                    name: b"melon",
                    value: b"PLUM",
                },
                Argument {
                    name: b"mango",
                    value: b"GUAVA",
                },
            ],
            "melon",
        ),
        (
            &[
                Argument {
                    name: b"MeLoN",
                    value: b"GUAVA",
                },
                Argument {
                    name: b"melon",
                    value: b"PLUM",
                },
                Argument {
                    name: b"MeLoN",
                    value: b"PEACH",
                },
            ],
            "MeLoN",
        ),
        (
            &[
                Argument {
                    name: b"mulberry",
                    value: b"PEACH",
                },
                Argument {
                    name: b"mandarin",
                    value: b"PLUM",
                },
                Argument {
                    name: b"mulberry",
                    value: b"GUAVA",
                },
            ],
            "mandarin",
        ),
        (
            &[
                Argument {
                    name: b"mandarin",
                    value: b"GUAVA",
                },
                Argument {
                    name: b"mulberry",
                    value: b"PLUM",
                },
                Argument {
                    name: b"mandarin",
                    value: b"PEACH",
                },
            ],
            "mulberry",
        ),
        (
            &[
                Argument {
                    name: b"melon",
                    value: b"GUAVA",
                },
                Argument {
                    name: b"melon",
                    value: b"PLUM",
                },
                Argument {
                    name: b"melon",
                    value: b"PEACH",
                },
            ],
            "melon",
        ),
    ];
    for (args, expected_name) in cases {
        let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(args), None));
        tx.process_request_headers().unwrap();
        let messages = tx.messages();
        assert_eq!(
            messages
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [236103, 236106]
        );
        assert_eq!(
            messages[0].logdata.as_deref(),
            Some(format!("{expected_name};ARGS_GET_NAMES:{expected_name}").as_str())
        );
        let retained_name = if expected_name == "MeLoN" {
            "MeLoN"
        } else {
            expected_name
        };
        assert_eq!(
            messages[1].logdata.as_deref(),
            Some(format!("3;ARGS_GET_NAMES:{retained_name}").as_str())
        );
    }
    for (args, expected_name) in [
        (
            [
                Argument {
                    name: b"MeLoN",
                    value: b"GUAVA",
                },
                Argument {
                    name: b"melon",
                    value: b"PLUM",
                },
                Argument {
                    name: b"MeLoN",
                    value: b"PEACH",
                },
                Argument {
                    name: b"melon",
                    value: b"KIWI",
                },
            ],
            "melon",
        ),
        (
            [
                Argument {
                    name: b"melon",
                    value: b"GUAVA",
                },
                Argument {
                    name: b"MeLoN",
                    value: b"PLUM",
                },
                Argument {
                    name: b"melon",
                    value: b"PEACH",
                },
                Argument {
                    name: b"MeLoN",
                    value: b"KIWI",
                },
            ],
            "MeLoN",
        ),
    ] {
        let mut tx =
            rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some(format!("{expected_name};ARGS_GET_NAMES:{expected_name}").as_str())
        );
        assert_eq!(tx.messages()[0].rule_id, 236103);
    }

    let no_hit = [Argument {
        name: b"basket",
        value: b"GUAVA",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&no_hit), None));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());

    let restricted_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS_GET_NAMES:/^m/ \"@rx (?i)^melon$\" \"id:236107,phase:1,pass,log,msg:'restricted',setvar:TX.hits=+1,setvar:TX.name=%{MATCHED_VAR_NAME}\"\n",
            "SecRule TX:hits \"@eq 2\" \"id:236108,phase:1,pass,log,msg:'restricted-later',logdata:'%{TX.hits};%{TX.name}'\n",
        ))
        .expect("restricted selector rules load");
    let args = [
        Argument {
            name: b"melon",
            value: b"GUAVA",
        },
        Argument {
            name: b"mango",
            value: b"PLUM",
        },
        Argument {
            name: b"melon",
            value: b"PEACH",
        },
    ];
    let mut tx =
        restricted_rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(
        messages
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [236107, 236108]
    );
    assert_eq!(
        messages[1].logdata.as_deref(),
        Some("2;ARGS_GET_NAMES:melon")
    );
}

const NAMED_EXCLUSION_RULES: &str =
    include_str!("../../../verification/gaps/evidence/T-1622-raw-count/rules.conf");
const NAMED_EXCLUSION_REQUESTS: &str =
    include_str!("../../../verification/gaps/evidence/T-1622-raw-count/requests.tsv");
const NAMED_EXCLUSION_SUMMARY: &str =
    include_str!("../../../verification/gaps/evidence/T-1622-raw-count/summary.tsv");

#[test]
fn named_argument_exclusions_count_raw_members_but_still_filter_values() {
    let rules = Engine.load(NAMED_EXCLUSION_RULES).unwrap();
    println!("RUST\tmodsec {}", env!("CARGO_PKG_VERSION"));
    println!("LOAD\t35");
    let count_ids = [1001, 1004, 1007, 1010, 1013, 1016, 1019, 1022, 1025];
    let summaries: std::collections::HashMap<_, _> = NAMED_EXCLUSION_SUMMARY
        .lines()
        .skip(1)
        .map(|line| {
            let mut fields = line.split('\t');
            (fields.next().unwrap(), fields.nth(3).unwrap())
        })
        .collect();
    for row in NAMED_EXCLUSION_REQUESTS.lines() {
        let (label, uri) = row.split_once('\t').unwrap();
        let (_, query) = uri.split_once('?').unwrap_or((uri, ""));
        let args: Vec<Argument<'_>> = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
                Argument {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                }
            })
            .collect();
        let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
        tx.process_request_headers().unwrap();
        println!("REQUEST\t{label}\t{uri}");
        println!("RETURNS\t1");
        for message in tx.messages() {
            println!(
                "MESSAGE\t{}\t{}\t{}",
                message.rule_id,
                message.message.as_deref().unwrap_or(""),
                message.logdata.as_deref().unwrap_or("")
            );
        }
        let observed: Vec<_> = count_ids
            .iter()
            .map(|id| {
                tx.messages()
                    .iter()
                    .find(|message| message.rule_id == *id)
                    .and_then(|message| message.logdata.as_deref())
                    .unwrap()
            })
            .collect();
        let expected = args.len().to_string();
        assert!(
            observed.iter().all(|value| *value == expected),
            "{label}: {observed:?}"
        );
        for id in [1002, 1005, 1008, 1011, 1014, 1017, 1020, 1023, 1026] {
            let message = tx
                .messages()
                .iter()
                .find(|message| message.rule_id == id)
                .unwrap();
            assert_eq!(
                message.logdata.as_deref(),
                Some(expected.as_str()),
                "{label}, rule {id}"
            );
        }
        for id in [1003, 1006, 1009, 1012, 1015, 1018, 1021, 1024, 1027] {
            let message = tx
                .messages()
                .iter()
                .find(|message| message.rule_id == id)
                .unwrap();
            assert_eq!(message.logdata.as_deref(), Some("1"), "{label}, rule {id}");
        }
        let expected_controls = summaries[label]
            .split(',')
            .filter(|control| !control.is_empty())
            .map(|control| {
                let (id, data) = control.split_once(':').unwrap();
                (id.parse::<u64>().unwrap(), data)
            })
            .collect::<Vec<_>>();
        let observed_controls = tx
            .messages()
            .iter()
            .filter(|message| (1101..=1202).contains(&message.rule_id))
            .filter_map(|message| {
                message
                    .logdata
                    .as_deref()
                    .map(|data| (message.rule_id, data))
            })
            .collect::<Vec<_>>();
        assert_eq!(observed_controls, expected_controls, "{label}");
    }
}

#[test]
fn named_argument_count_exclusions_reject_mixed_or_empty_targets() {
    for selector in [
        "&ARGS|REQUEST_HEADERS:X-Fruit",
        "&ARGS|!REQUEST_HEADERS:X-Fruit",
        "&ARGS|!ARGS:",
    ] {
        let error = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {selector} \"@eq 1\" \"id:99101,phase:1,pass,nolog\""
            ))
            .unwrap_err();
        assert_eq!(
            error.kind(),
            LoadErrorKind::Unsupported,
            "{selector}: {error}"
        );
    }
}

#[test]
fn scalar_request_counts_are_single_values_across_phases_and_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &REQUEST_METHOD \"@eq 1\" \"id:201001,phase:1,pass,log,msg:'method-one',logdata:'%{REQUEST_METHOD}'\"\n",
        "SecRule &REQUEST_URI \"@eq 1\" \"id:201003,phase:2,pass,log,msg:'uri-one',logdata:'%{REQUEST_URI}'\"\n",
        "SecRule &REQUEST_URI_RAW \"@eq 1\" \"id:201004,phase:2,pass,log,msg:'raw-uri-one',logdata:'%{REQUEST_URI_RAW}'\"\n",
        "SecRule &QUERY_STRING \"@eq 1\" \"id:201005,phase:2,pass,log,msg:'query-one',logdata:'%{QUERY_STRING}'\"\n",
        "SecRule &REQUEST_METHOD \"@eq 2\" \"id:201006,phase:1,pass,log,msg:'wrong-count'\"\n",
    )).unwrap();
    for (method, uri) in [
        ("HEAD", "/library?edition=4"),
        ("OPTIONS", "/library"),
        ("GET", "/library?"),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
        assert!(ids.contains(&201001), "{method} {uri}: {ids:?}");
        assert!(ids.contains(&201003), "{method} {uri}: {ids:?}");
        assert!(ids.contains(&201004), "{method} {uri}: {ids:?}");
        assert!(ids.contains(&201005), "{method} {uri}: {ids:?}");
        assert!(!ids.contains(&201006));
        assert_eq!(tx.messages()[0].message.as_deref(), Some("method-one"));
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(method));
    }
    for malformed in ["&REQUEST_METHOD:foo", "&QUERY_STRING.foo"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRule {malformed} \"@eq 1\" \"id:201007,phase:1,pass\"\n"
                ))
                .is_err()
        );
    }
}

fn run(rule: &str, request: Request<'_>) -> Outcome {
    Engine
        .load(&format!("SecRuleEngine On\n{rule}\n"))
        .unwrap()
        .transaction(request)
        .process_request_headers()
        .unwrap()
}

#[test]
fn ordinary_current_rule_metadata_counts_presence_not_value_length() {
    for (selector, metadata, expected) in [
        ("&RULE:msg", ",msg:'pear'", "1"),
        ("&RULE:msg", "", "0"),
        ("&RULE:rev", ",rev:'r1'", "1"),
        ("&RULE:rev", "", "0"),
        ("&RULE:severity", ",severity:2", "1"),
        ("&RULE:severity", "", "0"),
    ] {
        let rule = format!(
            "SecRule {selector} \"@eq {expected}\" \"id:88901,phase:1,pass,nolog{metadata},setvar:TX.seen=ok\"\nSecRule TX:seen \"@streq ok\" \"id:88902,phase:1,deny,status:451\""
        );
        assert!(
            matches!(
                run(&rule, Request::new("GET")),
                Outcome::Deny {
                    status: 451,
                    rule_id: 88902
                }
            ),
            "{selector} {metadata}"
        );
    }
}

#[test]
fn ordinary_current_rule_logdata_counts_presence_not_value_length() {
    for (data, expected, should_mark) in [
        (",logdata:'pear'", "1", true),
        (",logdata:'pear'", "0", false),
        ("", "0", true),
        ("", "1", false),
        (",logdata:'%{TX.fruit}'", "1", true),
        (",logdata:'%{TX.fruit}'", "0", false),
    ] {
        let rule = format!(
            "SecAction \"id:88910,phase:1,pass,nolog,setvar:TX.fruit=pear\"\nSecRule &RULE:logdata \"@eq {expected}\" \"id:88911,phase:1,pass,nolog{data},setvar:TX.seen=ok\"\nSecRule TX:seen \"@streq ok\" \"id:88912,phase:1,deny,status:451\""
        );
        let outcome = run(&rule, Request::new("GET"));
        if should_mark {
            assert_eq!(
                outcome,
                Outcome::Deny {
                    status: 451,
                    rule_id: 88912
                },
                "{data}, expected={expected}"
            );
        } else {
            assert_eq!(outcome, Outcome::Continue, "{data}, expected={expected}");
        }
    }
}

#[test]
fn whole_request_collection_count_is_numeric_and_preserves_multiplicity() {
    let args = [
        Argument {
            name: b"a",
            value: b"one",
        },
        Argument {
            name: b"a",
            value: b"two",
        },
    ];
    let headers = [
        Header {
            name: b"X",
            value: b"one",
        },
        Header {
            name: b"X",
            value: b"two",
        },
    ];
    let req = || {
        Request::new("GET")
            .with_arguments(&args)
            .with_headers(&headers)
    };
    assert_eq!(
        run(r#"SecRule &ARGS "@eq 2" "id:101,phase:1,deny""#, req()),
        Outcome::Deny {
            status: 403,
            rule_id: 101
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@eq 2" "id:102,phase:1,deny""#,
            req()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 102
        }
    );
    assert_eq!(
        run(
            r#"SecRule &ARGS "@eq 0" "id:103,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 103
        }
    );
    assert_eq!(
        run(
            r#"SecRule &ARGS "@eq 0" "id:106,phase:1,deny""#,
            Request::new("GET").with_arguments(&[])
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 106
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@eq 0" "id:104,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 104
        }
    );
    assert_eq!(
        run(r#"SecRule &ARGS "@streq 2" "id:105,phase:1,deny""#, req()),
        Outcome::Deny {
            status: 403,
            rule_id: 105
        }
    );
    assert_eq!(
        run(
            r#"SecRule &ARGS "@streq 1" "id:106,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Continue
    );
}

#[test]
fn keyed_collection_counts_preserve_duplicate_matches_and_empty_keys() {
    let headers = [
        Header {
            name: b"X-fruit",
            value: b"pear",
        },
        Header {
            name: b"x-FRUIT",
            value: b"plum",
        },
        Header {
            name: b"X-other",
            value: b"lime",
        },
        Header {
            name: b"X-empty",
            value: b"",
        },
    ];
    let request = || Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule &rEqUeSt_HeAdErS:x-Fruit "@eq 2" "id:107,phase:1,deny""#,
            request()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 107
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS:X-empty "@eq 1" "id:108,phase:1,deny""#,
            request()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 108
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS:X-missing "@eq 0" "id:109,phase:1,deny""#,
            request()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 109
        }
    );
}

#[test]
fn request_header_name_count_is_transformed_before_numeric_matching() {
    let fruits = [
        Header {
            name: b"X-Fruit-One",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit-Two",
            value: b"plum",
        },
    ];

    let evaluate = |rule: &str, request: Request<'_>| {
        Engine
            .load(&format!("SecRuleEngine On\n{rule}\n"))
            .unwrap()
            .transaction(request)
            .process_request_headers()
            .unwrap()
    };
    // The decimal count "2" becomes "1" after t:length, unlike raw @eq 2.
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 1" "id:110,phase:1,deny,status:451,t:length""#,
            Request::new("GET").with_headers(&fruits),
        ),
        Outcome::Deny {
            status: 451,
            rule_id: 110,
        }
    );
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 2" "id:111,phase:1,deny,status:452""#,
            Request::new("GET").with_headers(&fruits),
        ),
        Outcome::Deny {
            status: 452,
            rule_id: 111,
        }
    );
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 2" "id:112,phase:1,deny,status:453,t:length""#,
            Request::new("GET").with_headers(&fruits),
        ),
        Outcome::Continue
    );
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 1" "id:113,phase:1,deny,status:454,t:length""#,
            Request::new("GET"),
        ),
        Outcome::Deny {
            status: 454,
            rule_id: 113,
        }
    );
    // Ten names produce decimal count "10" (length 2); an empty request
    // produces "0" (length 1), making a leaked populated count observable.
    let ten_headers = [
        Header {
            name: b"X-0",
            value: b"a",
        },
        Header {
            name: b"X-1",
            value: b"a",
        },
        Header {
            name: b"X-2",
            value: b"a",
        },
        Header {
            name: b"X-3",
            value: b"a",
        },
        Header {
            name: b"X-4",
            value: b"a",
        },
        Header {
            name: b"X-5",
            value: b"a",
        },
        Header {
            name: b"X-6",
            value: b"a",
        },
        Header {
            name: b"X-7",
            value: b"a",
        },
        Header {
            name: b"X-8",
            value: b"a",
        },
        Header {
            name: b"X-9",
            value: b"a",
        },
    ];
    // Reuse one compiled ruleset across a populated then empty transaction.
    let isolation_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 2" "id:114,phase:1,deny,status:455,t:length""#,
            "\n",
        ))
        .unwrap();
    assert_eq!(
        isolation_rules
            .transaction(Request::new("GET").with_headers(&ten_headers))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 455,
            rule_id: 114
        }
    );
    assert_eq!(
        isolation_rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
}

#[test]
fn request_header_count_string_equality_uses_decimal_bytes_and_transformations() {
    let headers = [
        Header {
            name: b"X-fruit-one",
            value: b"pear",
        },
        Header {
            name: b"X-fruit-two",
            value: b"plum",
        },
    ];
    let request = || Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@streq 2" "id:115,phase:1,deny,status:461""#,
            request()
        ),
        Outcome::Deny {
            status: 461,
            rule_id: 115
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@streq 02" "id:116,phase:1,deny""#,
            request()
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@streq 1" "id:117,phase:1,deny,status:462,t:length""#,
            request()
        ),
        Outcome::Deny {
            status: 462,
            rule_id: 117
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@streq 2" "id:118,phase:1,deny,t:length""#,
            request()
        ),
        Outcome::Continue
    );

    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &REQUEST_HEADERS "@streq %{TX.expected}" "id:119,phase:1,deny,status:463""#,
            "\n",
        ))
        .unwrap();
    // Operand macro resolution follows normal operator evaluation; preceding rule
    // sets the count operand for a subsequent transaction evaluation.
    let mut tx = engine.transaction(request());
    tx.tx_set("expected", b"2").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 463,
            rule_id: 119
        }
    );
}

#[test]
fn anchored_response_name_counts_project_matching_occurrences_only() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0" "id:895001,phase:1,pass,log,msg:'regex',logdata:'%{MATCHED_VAR}',setvar:TX.regex=%{MATCHED_VAR}""#,
            "\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:X-Basket "@ge 0" "id:895002,phase:1,pass,log,msg:'literal',logdata:'%{MATCHED_VAR}',setvar:TX.literal=%{MATCHED_VAR}""#,
            "\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:/^x-basket$/ "@ge 0" "id:895003,phase:1,pass,log,msg:'case',logdata:'%{MATCHED_VAR}',setvar:TX.case=%{MATCHED_VAR}""#,
            "\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:/(?-i)^X-Basket$/ "@ge 0" "id:895005,phase:1,pass,log,msg:'sensitive',logdata:'%{MATCHED_VAR}'""#,
            "\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:/(?i)^X-Basket$/ "@ge 0" "id:895006,phase:1,pass,log,msg:'caseless',logdata:'%{MATCHED_VAR}'""#,
            "\n",
            r#"SecRule &RESPONSE_HEADERS "@ge 0" "id:895004,phase:1,pass,log,msg:'total',logdata:'%{MATCHED_VAR}'""#,
        ))
        .unwrap();
    for (
        headers,
        expected_regex,
        expected_literal,
        expected_case,
        expected_total,
        expected_sensitive,
        expected_caseless,
    ) in [
        (&[][..], "0", "0", "0", "0", "0", "0"),
        (
            &[Header {
                name: b"X-Basket",
                value: b"pear",
            }][..],
            "1",
            "1",
            "1",
            "1",
            "1",
            "1",
        ),
        (
            &[
                Header {
                    name: b"X-Basket",
                    value: b"pear",
                },
                Header {
                    name: b"X-Basket",
                    value: b"",
                },
            ][..],
            "2",
            "2",
            "2",
            "2",
            "2",
            "2",
        ),
        (
            &[Header {
                name: b"x-basket",
                value: b"plum",
            }][..],
            "1",
            "1",
            "1",
            "1",
            "0",
            "1",
        ),
        (
            &[Header {
                name: b"X-Basket-Extra",
                value: b"plum",
            }][..],
            "0",
            "0",
            "0",
            "1",
            "0",
            "0",
        ),
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_response_headers(headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let logdata = |id| {
            tx.messages()
                .iter()
                .find(|message| message.rule_id == id)
                .and_then(|message| message.logdata.as_deref())
        };
        assert_eq!(logdata(895001), Some(expected_regex));
        assert_eq!(logdata(895002), Some(expected_literal));
        assert_eq!(logdata(895003), Some(expected_case));
        assert_eq!(logdata(895005), Some(expected_sensitive));
        assert_eq!(logdata(895006), Some(expected_caseless));
        assert_eq!(logdata(895004), Some(expected_total));
        assert_eq!(tx.tx_get("regex").unwrap(), Some(expected_regex.as_bytes()));
        assert_eq!(
            tx.tx_get("literal").unwrap(),
            Some(expected_literal.as_bytes())
        );
    }

    let delayed_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0" "id:895010,phase:1,pass,log,msg:'early',logdata:'%{MATCHED_VAR}',setvar:TX.early=%{MATCHED_VAR}""#,
            "\n",
            r#"SecRule &RESPONSE_HEADERS_NAMES:/^X-Basket$/ "@ge 0" "id:895011,phase:2,pass,log,msg:'late',logdata:'%{MATCHED_VAR}',setvar:TX.late=%{MATCHED_VAR}""#,
        ))
        .unwrap();
    let mut delayed = delayed_rules.transaction(Request::new("GET"));
    delayed.process_request_headers().unwrap();
    assert_eq!(delayed.tx_get("early").unwrap(), Some(b"0".as_slice()));
    delayed
        .attach_response_headers(&[Header {
            name: b"X-Basket",
            value: b"pear",
        }])
        .unwrap();
    delayed.process_request_body().unwrap();
    delayed.process_response_headers().unwrap();
    assert_eq!(delayed.tx_get("late").unwrap(), Some(b"1".as_slice()));
    let fresh = delayed_rules.transaction(Request::new("GET"));
    assert_eq!(fresh.tx_get("early").unwrap(), None);
    assert_eq!(fresh.tx_get("late").unwrap(), None);
}

#[test]
fn tx_count_streq_transforms_decimal_count_and_preserves_other_behavior() {
    let engine = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecAction "id:1190,phase:1,pass,nolog,setvar:TX.fruit=apple,setvar:TX.color=green""#, "\n",
        r#"SecRule &TX:fruit "@streq 1" "id:120,phase:1,pass,t:length,setvar:TX.label=retained""#, "\n",
        r#"SecRule TX:label "@streq retained" "id:121,phase:1,deny,status:464""#, "\n",
    )).unwrap();
    let mut tx = engine.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 464,
            rule_id: 121
        }
    );

    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &TX:fruit "@streq %{TX.expected}" "id:122,phase:1,deny,status:465""#,
            "\n",
        ))
        .unwrap();
    let mut tx = engine.transaction(Request::new("GET"));
    tx.tx_set("fruit", b"apple").unwrap();
    tx.tx_set("color", b"green").unwrap();
    tx.tx_set("expected", b"1").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 465,
            rule_id: 122
        }
    );
    assert_eq!(
        run(
            r#"SecRule &TX:fruit "@eq 2" "id:123,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Continue,
    );
}

#[test]
fn tx_count_streq_distinguishes_absent_and_present_empty() {
    let absent = run(
        r#"SecRule &TX:fruit "@streq 0" "id:124,phase:1,deny""#,
        Request::new("GET"),
    );
    assert_eq!(
        absent,
        Outcome::Deny {
            status: 403,
            rule_id: 124
        }
    );

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &TX:fruit "@streq 1" "id:125,phase:1,deny""#,
            "\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("fruit", b"").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 125
        }
    );
}

#[test]
fn ordinary_string_operators_match_decimal_request_and_tx_counts() {
    let one = [Header {
        name: b"X-fruit",
        value: b"apple",
    }];
    let two = [
        Header {
            name: b"X-fruit",
            value: b"apple",
        },
        Header {
            name: b"X-other",
            value: b"pear",
        },
    ];
    for (rule, req, expected) in [
        (
            r#"SecRule &REQUEST_HEADERS "@contains 0" "id:130,phase:1,deny""#,
            Request::new("GET"),
            Outcome::Deny {
                status: 403,
                rule_id: 130,
            },
        ),
        (
            r#"SecRule &REQUEST_HEADERS:X-fruit "@beginsWith 1" "id:131,phase:1,deny""#,
            Request::new("GET").with_headers(&one),
            Outcome::Deny {
                status: 403,
                rule_id: 131,
            },
        ),
        (
            r#"SecRule &REQUEST_HEADERS "@endsWith 2" "id:132,phase:1,deny""#,
            Request::new("GET").with_headers(&two),
            Outcome::Deny {
                status: 403,
                rule_id: 132,
            },
        ),
        (
            r#"SecRule &REQUEST_HEADERS "@streq 02" "id:133,phase:1,deny""#,
            Request::new("GET").with_headers(&two),
            Outcome::Continue,
        ),
        (
            r#"SecRule &REQUEST_HEADERS "@contains 9" "id:134,phase:1,deny""#,
            Request::new("GET"),
            Outcome::Continue,
        ),
        (
            r#"SecRule &REQUEST_HEADERS:X-missing "@beginsWith 1" "id:135,phase:1,deny""#,
            Request::new("GET"),
            Outcome::Continue,
        ),
    ] {
        assert_eq!(run(rule, req), expected, "{rule}");
    }

    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &TX:fruit "@contains 1" "id:136,phase:1,deny,status:456""#,
            "\n",
        ))
        .unwrap();
    let mut tx = engine.transaction(Request::new("GET"));
    tx.tx_set("fruit", b"apple").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 456,
            rule_id: 136
        }
    );

    let engine = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &TX:missing "@endsWith 0" "id:137,phase:1,deny,status:457""#,
            "\n",
        ))
        .unwrap();
    assert_eq!(
        engine
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 457,
            rule_id: 137
        }
    );
}

#[test]
fn added_word_string_operators_run_on_both_decimal_count_kinds() {
    let headers = [
        Header {
            name: b"X-fruit",
            value: b"pear",
        },
        Header {
            name: b"X-other",
            value: b"plum",
        },
    ];
    let cases = [
        ("@containsWord 2", true),
        ("@containsWord 10", false),
        ("@strmatch 2", true),
        ("@strmatch 10", false),
        ("@within 0,1,2", true),
        ("@within 0,1,10", false),
    ];
    for (index, (operator, matches)) in cases.into_iter().enumerate() {
        let id = 150 + index as u32;
        let rule = format!(
            "SecRule &REQUEST_HEADERS \"{operator}\" \"id:{id},phase:1,pass,log,msg:'count-hit'\""
        );
        let rules = Engine.load(&format!("SecRuleEngine On\n{rule}\n")).unwrap();
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), usize::from(matches), "{operator}");
        if matches {
            assert_eq!(tx.messages()[0].message.as_deref(), Some("count-hit"));
        }
    }

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:160,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRule &TX:fruit \"@containsWord 1\" \"id:161,phase:1,pass,nolog,setvar:TX.hit=word\"\n",
        "SecRule &TX:fruit \"@strmatch 1\" \"id:162,phase:1,pass,nolog,setvar:TX.hit=substring\"\n",
        "SecRule &TX:fruit \"@within 1,2\" \"id:163,phase:1,deny,status:463\"\n",
        "SecRule TX:hit \"@streq substring\" \"id:164,phase:1,deny,status:464\"\n",
    )).unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 463,
            rule_id: 163
        }
    );
    let fresh_rules = Engine.load("SecRuleEngine On\nSecRule &TX:fruit \"@within 1,2\" \"id:166,phase:1,deny,status:463\"\n").unwrap();
    assert_eq!(
        fresh_rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );

    let error = Engine
        .load("SecRuleEngine On\nSecRule &TX:fruit \"@unknownString 1\" \"id:165,phase:1,pass\"\n")
        .unwrap_err();
    assert_eq!(error.kind(), LoadErrorKind::Unsupported);
}

#[test]
fn native_v3_count_string_matrix_matches_phase_one_rule_records() {
    let rules = Engine
        .load(include_str!("data/count-string/shared.conf"))
        .unwrap();
    let fixtures = include_str!("data/count-string/fixtures.tsv");
    let expected = include_str!("data/count-string/native-expected.tsv");
    let expected = expected
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (name, ids) = line.split_once('\t').unwrap();
            (
                name,
                ids.split(',')
                    .filter_map(|id| id.parse::<u64>().ok())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    for row in fixtures.lines().skip(1).filter(|line| !line.is_empty()) {
        let mut columns = row.split('\t');
        let name = columns.next().unwrap();
        let count = columns.next().unwrap().parse::<usize>().unwrap();
        let value = columns.next().unwrap();
        let set = columns.next().unwrap();
        let rhs = columns.next().unwrap();
        let expected_ids = &expected
            .iter()
            .find(|(expected_name, _)| *expected_name == name)
            .unwrap()
            .1;
        let mut owned = vec![(b"X-RHS".to_vec(), rhs.as_bytes().to_vec())];
        owned.extend((0..count).map(|_| (b"X-Fruit".to_vec(), value.as_bytes().to_vec())));
        if set != "-" {
            owned.push((b"X-Set".to_vec(), set.as_bytes().to_vec()));
        }
        let headers = owned
            .iter()
            .map(|(name, value)| Header { name, value })
            .collect::<Vec<_>>();
        let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{row}"
        );
        let ids = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>();
        assert_eq!(ids, *expected_ids, "native phase-1 message IDs for {row}");
    }
}

#[test]
fn decimal_count_string_operator_family_admission_and_hits() {
    let mut rules =
        String::from("SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess Off\n");
    let mut id = 230000;
    for (family, phase) in [
        ("ARGS", 1),
        ("ARGS_NAMES", 1),
        ("ARGS_GET", 1),
        ("ARGS_POST", 2),
        ("RESPONSE_HEADERS", 3),
        ("RESPONSE_HEADERS_NAMES", 3),
    ] {
        for operator in [
            "beginsWith",
            "endsWith",
            "containsWord",
            "strmatch",
            "within",
        ] {
            rules.push_str(&format!("SecRule &{family} \"@{operator} 1\" \"id:{id},phase:{phase},pass,log,msg:'fruit',logdata:'count'\"\n"));
            id += 1;
            rules.push_str(&format!("SecRule &{family} \"@{operator} 2\" \"id:{id},phase:{phase},pass,log,msg:'miss',logdata:'count'\"\n"));
            id += 1;
        }
    }
    let rules = Engine
        .load(&rules)
        .expect("measured count operators should compile");
    let headers = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let response = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=pear")
            .with_headers(&headers)
            .with_response_headers(&response),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let hits = tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>();
    assert_eq!(hits, (230000..230030).step_by(2).collect::<Vec<_>>());
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    let hits = tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>();
    assert_eq!(
        hits.len(),
        25,
        "phase 3 adds only its five positive response-label checks"
    );
    assert!(hits.iter().all(|id| id % 2 == 0));
}

#[test]
fn t1579_native_five_operator_physical_matrix_replays_on_rust() {
    let transactions =
        include_str!("../../../verification/gaps/evidence/t1579-native-five/transactions.tsv");
    let expected =
        include_str!("../../../verification/gaps/evidence/t1579-native-five/native-expected.tsv");
    let configs = [
        (
            "get",
            include_str!("../../../verification/gaps/evidence/t1579-native-five/args-get.conf"),
        ),
        (
            "post",
            include_str!("../../../verification/gaps/evidence/t1579-native-five/args-post.conf"),
        ),
        (
            "response",
            include_str!("../../../verification/gaps/evidence/t1579-native-five/response.conf"),
        ),
    ];
    let expected = expected
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut fields = line.split('\t');
            let mode = fields.next().unwrap();
            let case = fields.next().unwrap();
            let ids = fields
                .next()
                .unwrap()
                .split(',')
                .filter_map(|id| id.parse::<u64>().ok())
                .collect::<Vec<_>>();
            ((mode, case), ids)
        })
        .collect::<std::collections::HashMap<_, _>>();
    for (mode, config) in configs {
        let rules = Engine
            .load(config)
            .unwrap_or_else(|error| panic!("{mode} fixture load: {error}"));
        for row in transactions.lines().skip(1).filter(|line| !line.is_empty()) {
            let mut fields = row.split('\t');
            let case = fields.next().unwrap();
            let uri = fields.next().unwrap();
            let body = fields.next().unwrap();
            let response_fields = fields.next().unwrap();
            let request_headers = if mode == "post" {
                vec![Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }]
            } else {
                vec![]
            };
            let response_headers = if mode == "response" && !response_fields.is_empty() {
                response_fields
                    .split('&')
                    .map(|field| {
                        let (name, value) = field.split_once('=').unwrap();
                        Header {
                            name: name.as_bytes(),
                            value: value.as_bytes(),
                        }
                    })
                    .collect::<Vec<_>>()
            } else {
                vec![]
            };
            let mut request = Request::with_uri(
                if mode == "post" { b"POST" } else { b"GET" },
                if mode == "get" {
                    uri.as_bytes()
                } else {
                    b"/fruit"
                },
            )
            .with_headers(&request_headers)
            .with_response_headers(&response_headers);
            if mode == "post" {
                request = request.with_request_body(body.as_bytes());
            }
            let mut tx = rules.transaction(request);
            tx.process_request_headers().unwrap();
            if mode != "get" {
                tx.process_request_body().unwrap();
            }
            if mode == "response" {
                tx.process_response_headers().unwrap();
            }
            let ids = tx
                .messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>();
            assert_eq!(
                ids,
                expected[&(mode, case)],
                "native ordered matches: {mode}/{case}"
            );
            assert!(
                tx.messages()
                    .iter()
                    .all(|message| message.message.as_deref() == Some("pear")
                        && message.logdata.as_deref() == Some("plum")),
                "native marker/data: {mode}/{case}"
            );
        }
    }
}

#[test]
fn t1579_native_minimal_distinguishing_counts_and_decimal_text_replay() {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/evidence/t1579-native-five/minimal.conf"
        ))
        .unwrap();
    for (uri, expected) in [
        (b"/fruit".as_slice(), vec![]),
        (b"/fruit?fruit=apple", vec![(1590001, "1"), (1590002, "1"), (1590003, "1"), (1590004, "1"), (1590005, "1")]),
        (b"/fruit?fruit=apple&fruit=pear", vec![]),
        (b"/fruit?fruit=apple&fruit=apple&fruit=apple&fruit=apple&fruit=apple&fruit=apple&fruit=apple&fruit=apple&fruit=apple&fruit=apple", vec![(1590001, "10"), (1590003, "10"), (1590004, "10")]),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        tx.process_request_headers().unwrap();
        let actual = tx.messages().iter().map(|m| (m.rule_id, m.logdata.as_deref().unwrap_or_default().to_owned())).collect::<Vec<_>>();
        let expected = expected.into_iter().map(|(id, value)| (id, value.to_owned())).collect::<Vec<_>>();
        assert_eq!(actual, expected, "native minimal count input {uri:?}");
    }
}

#[test]
fn regex_matches_decimal_request_and_tx_counts_after_transformations() {
    let empty = Request::new("GET");
    for (rule, request, expected) in [
        (
            r#"SecRule &REQUEST_HEADERS "@rx ^0$" "id:140,phase:1,deny""#,
            empty,
            140,
        ),
        (
            r#"SecRule &REQUEST_HEADERS "@rx ^[0-9]$" "id:141,phase:1,deny""#,
            Request::new("GET").with_headers(&[Header {
                name: b"X",
                value: b"a",
            }]),
            141,
        ),
        (
            r#"SecRule &REQUEST_HEADERS "@rx ^2$" "id:142,phase:1,deny""#,
            Request::new("GET").with_headers(&[
                Header {
                    name: b"X",
                    value: b"a",
                },
                Header {
                    name: b"Y",
                    value: b"b",
                },
            ]),
            142,
        ),
    ] {
        assert!(matches!(run(rule, request), Outcome::Deny { rule_id, .. } if rule_id == expected));
    }
    let rules = Engine.load("SecRuleEngine On\nSecRule &TX:fruit \"@rx ^[0-9]$\" \"id:143,phase:1,pass,nolog,t:length,setvar:TX.hit=ok\"\nSecRule TX:hit \"@streq ok\" \"id:144,phase:1,deny,status:456\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("fruit", b"apple").unwrap();
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            rule_id: 144,
            status: 456
        }
    ));
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule &TX:fruit \"@rx [\" \"id:145,phase:1,pass\"\n")
            .is_err()
    );
}

#[test]
fn negated_count_regex_inverts_matches_once_for_request_and_tx_counts() {
    let request = Request::new("GET").with_headers(&[Header {
        name: b"X",
        value: b"apple",
    }]);
    for (selector, wanted, should_deny, id) in [
        ("&REQUEST_HEADERS", "^1$", false, 146),
        ("&REQUEST_HEADERS", "^2$", true, 147),
    ] {
        let rule = format!(
            "SecRuleEngine On\nSecRule {selector} \"!@rx {wanted}\" \"id:{id},phase:1,deny,status:458\"\n"
        );
        assert_eq!(
            matches!(run(&rule, request), Outcome::Deny { .. }),
            should_deny
        );
    }

    for (value, wanted, should_deny, id) in
        [("apple", "^1$", false, 148), ("apple", "^2$", true, 149)]
    {
        let engine = Engine.load(&format!(
            "SecRuleEngine On\nSecAction \"id:{},phase:1,pass,nolog,setvar:TX.fruit={value}\"\nSecRule &TX:fruit \"!@rx {wanted}\" \"id:{id},phase:1,deny,status:459\"\n",
            id + 10
        )).unwrap();
        assert_eq!(
            matches!(
                engine
                    .transaction(Request::new("GET"))
                    .process_request_headers()
                    .unwrap(),
                Outcome::Deny { .. }
            ),
            should_deny
        );
    }
}

#[test]
fn t1558_native_physical_configs_and_transactions_replay_on_rust() {
    const ROOT: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/evidence/t1558-native/"
    );
    let cases = include_str!("../../../verification/gaps/evidence/t1558-native/transactions.tsv");
    let expected =
        include_str!("../../../verification/gaps/evidence/t1558-native/native-expected.tsv");
    for config in ["args-get.conf", "args-post.conf", "response.conf"] {
        let source = std::fs::read_to_string(format!("{ROOT}{config}")).unwrap();
        let rules = Engine.load(&source).unwrap();
        let mode = match config {
            "args-get.conf" => "get",
            "args-post.conf" => "post",
            _ => "response",
        };
        for row in cases.lines().skip(1) {
            let fields = row.split('\t').collect::<Vec<_>>();
            assert_eq!(fields.len(), 4, "preserve empty TSV fields: {row:?}");
            let (case, uri, body, response) = (fields[0], fields[1], fields[2], fields[3]);
            let response_headers = response
                .split('&')
                .filter(|field| !field.is_empty())
                .map(|field| {
                    let (name, value) = field.split_once('=').unwrap_or((field, ""));
                    Header {
                        name: name.as_bytes(),
                        value: value.as_bytes(),
                    }
                })
                .collect::<Vec<_>>();
            let mut request = if mode == "post" {
                Request::with_uri(b"POST", b"/fruit").with_request_body(body.as_bytes())
            } else {
                Request::with_uri(b"GET", uri.as_bytes())
            };
            if mode == "post" {
                request = request.with_headers(&[Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }]);
            }
            if mode == "response" {
                request = request
                    .with_response_headers(&response_headers)
                    .with_response_status(200)
                    .with_response_protocol(b"HTTP/1.1");
            }
            let mut tx = rules.transaction(request);
            tx.process_request_headers().unwrap();
            tx.process_request_body().unwrap();
            if mode == "response" {
                tx.process_response_headers().unwrap();
            }
            let actual = tx
                .messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>();
            assert!(
                tx.messages().iter().all(|message| {
                    message.message.as_deref() == Some("pear")
                        && message.logdata.as_deref() == Some("plum")
                }),
                "pass/log readback {mode}/{case}"
            );
            let count_selector = b"ARGS".as_slice();
            let expected_count = match case {
                "single" | "empty-value" | "other-name" => 1,
                "repeat" => 2,
                "ten" => 10,
                _ => 0,
            };
            assert_eq!(
                tx.readback(count_selector)
                    .unwrap()
                    .map_or(0, |values| values.len()),
                expected_count,
                "collection readback {mode}/{case}"
            );
            if mode == "response" {
                let expected_headers = response_headers
                    .iter()
                    .map(|header| (header.name, header.value))
                    .collect::<Vec<_>>();
                let actual_headers = tx.readback(b"RESPONSE_HEADERS").unwrap().unwrap();
                let actual_names = tx.readback(b"RESPONSE_HEADERS_NAMES").unwrap().unwrap();
                assert_eq!(
                    actual_headers.len(),
                    expected_headers.len(),
                    "response count {case}"
                );
                assert_eq!(
                    actual_headers
                        .iter()
                        .map(|v| (v.key.unwrap(), v.bytes.as_ref()))
                        .collect::<Vec<_>>(),
                    expected_headers,
                    "response header values, names, order and duplicates {case}"
                );
                assert_eq!(
                    actual_names
                        .iter()
                        .map(|v| v.bytes.as_ref())
                        .collect::<Vec<_>>(),
                    expected_headers
                        .iter()
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>(),
                    "response header names, order and duplicates {case}"
                );
            }
            let key = format!("{mode}\t{case}\t");
            let expected_ids = expected
                .lines()
                .find(|line| line.starts_with(&key))
                .unwrap()
                .split('\t')
                .nth(2)
                .unwrap()
                .split(',')
                .filter_map(|id| id.parse::<u64>().ok())
                .collect::<Vec<_>>();
            assert_eq!(actual, expected_ids, "Rust replay {mode}/{case}");
        }
    }
}

#[test]
fn named_count_multimatch_logdata_retains_each_successful_round() {
    let source = r#"SecRuleEngine On
SecAction "id:889001,phase:1,pass,nolog,setvar:tx.guava=0"
SecRule &ARGS_GET:guava "@contains 3" "id:889002,phase:1,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:guava,logdata:%{tx.guava},setvar:tx.guava=+1"
SecAction "id:889003,phase:1,pass,nolog,setvar:tx.copy=%{tx.guava}"
SecRule TX:copy "@ge 0" "id:889004,phase:1,pass,log,msg:copy,logdata:%{tx.copy}""#;
    let rules = Engine.load(source).unwrap();
    // ARGS_GET is sourced from the query string; with_arguments populates the
    // aggregate ARGS collection, not the GET-specific collection.
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/basket?guava=green&guava=gold&guava=pink",
    ));
    tx.process_request_headers().unwrap();
    let data: Vec<_> = tx
        .messages()
        .iter()
        .filter(|m| m.rule_id == 889002)
        .map(|m| m.logdata.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(data, ["1", "2", "3"]);
}

#[test]
fn named_count_multimatch_retains_each_transformed_candidate() {
    let source = r#"SecRuleEngine On
SecRule &ARGS_GET:guava "@contains 3" "id:889011,phase:1,pass,log,multiMatch,t:hexEncode,t:hexEncode,msg:round,logdata:%{MATCHED_VAR},setvar:tx.round=+1"
SecAction "id:889012,phase:1,pass,nolog,setvar:tx.copy=%{tx.round}""#;
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?guava=green&guava=gold"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("tx.round").unwrap(), Some(&b"2"[..]));
    assert_eq!(tx.tx_get("tx.copy").unwrap(), Some(&b"2"[..]));
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|message| message.rule_id == 889011)
            .map(|message| message.logdata.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("32"), Some("3332")]
    );
}

#[test]
fn named_count_round_observations_cover_partial_miss_fresh_and_disabled_controls() {
    let source = |operator: &str, multimatch: &str| {
        format!(
            "SecRuleEngine On\nSecAction \"id:889020,phase:1,pass,nolog,setvar:tx.round=0\"\nSecRule &ARGS_GET:guava \"{operator}\" \"id:889021,phase:1,pass,log,{multimatch}t:none,t:hexEncode,t:hexEncode,msg:round,logdata:%{{tx.round}},setvar:tx.round=+1\"\nSecAction \"id:889022,phase:1,pass,nolog,setvar:tx.copy=%{{tx.round}}\""
        )
    };
    let request = || Request::with_uri(b"GET", b"/basket?guava=green&guava=gold");

    // Only the final transformed candidate contains "33"; its message sees
    // the one successful round, and the next rule reads the same TX state.
    let rules = Engine.load(&source("@contains 33", "multiMatch,")).unwrap();
    let mut partial = rules.transaction(request());
    partial.process_request_headers().unwrap();
    let partial_data = partial
        .messages()
        .iter()
        .filter(|message| message.rule_id == 889021)
        .map(|message| message.logdata.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(partial_data, [Some("1")]);
    assert_eq!(partial.tx_get("tx.copy").unwrap(), Some(&b"1"[..]));
    let mut fresh = rules.transaction(request());
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("tx.copy").unwrap(), Some(&b"1"[..]));
    assert_eq!(fresh.messages().len(), 1);

    // A true operator miss is not the same as an absent named key: it has no
    // rule message and leaves the initialized state unchanged.
    let miss_rules = Engine.load(&source("@streq 99", "multiMatch,")).unwrap();
    let mut miss = miss_rules.transaction(request());
    miss.process_request_headers().unwrap();
    assert!(
        miss.messages()
            .iter()
            .all(|message| message.rule_id != 889021)
    );
    assert_eq!(miss.tx_get("tx.copy").unwrap(), Some(&b"0"[..]));

    // Without multiMatch, only the final transformed count is compared and
    // the one successful rule effect is retained.
    let off_rules = Engine.load(&source("@streq 3332", "")).unwrap();
    let mut off = off_rules.transaction(request());
    off.process_request_headers().unwrap();
    assert_eq!(
        off.messages()
            .iter()
            .filter(|message| message.rule_id == 889021)
            .map(|message| message.logdata.as_deref())
            .collect::<Vec<_>>(),
        [Some("1")]
    );
    assert_eq!(off.tx_get("tx.copy").unwrap(), Some(&b"1"[..]));

    // Unchanged transformation rounds are deduplicated for effects. An
    // unrelated one-round count rule retains its ordinary single effect.
    let unchanged = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS_GET:guava \"@streq 2\" \"id:889031,phase:1,pass,log,multiMatch,t:lowercase,t:lowercase,msg:round,logdata:%{TX:round},setvar:tx.round=+1\"\n"
        ))
        .unwrap();
    let mut stable = unchanged.transaction(request());
    stable.process_request_headers().unwrap();
    assert_eq!(stable.tx_get("tx.round").unwrap(), Some(&b"1"[..]));
    assert_eq!(stable.messages().len(), 1);
    assert_eq!(stable.messages()[0].logdata.as_deref(), Some("1"));

    let ordinary = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS_GET:guava \"@streq 2\" \"id:889032,phase:1,pass,log,msg:round,logdata:%{MATCHED_VAR},setvar:tx.round=+1\"\n"
        ))
        .unwrap();
    let mut one_round = ordinary.transaction(request());
    one_round.process_request_headers().unwrap();
    assert_eq!(one_round.tx_get("tx.round").unwrap(), Some(&b"1"[..]));
    assert_eq!(one_round.messages()[0].logdata.as_deref(), Some("2"));
}

#[test]
fn named_post_count_round_messages_follow_phase_two_tx_state() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecAction \"id:889041,phase:1,pass,nolog,setvar:tx.round=0\"\n",
            "SecRule &ARGS_POST:guava \"@contains 2\" \"id:889042,phase:2,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:round,logdata:%{tx.round},setvar:tx.round=+1\"\n",
            "SecRule TX:round \"@ge 2\" \"id:889043,phase:2,pass,log,msg:copy,logdata:%{tx.round}\"\n"
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/basket")
            .with_headers(&headers)
            .with_request_body(b"guava=green&guava=gold"),
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("tx.round").unwrap(), Some(&b"0"[..]));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .filter(|message| message.rule_id == 889042)
            .map(|message| message.logdata.as_deref())
            .collect::<Vec<_>>(),
        [Some("1"), Some("2"), Some("3")]
    );
    assert_eq!(tx.messages().last().unwrap().logdata.as_deref(), Some("3"));
}

#[test]
fn request_protocol_count_is_a_single_scalar_across_phases_and_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule &REQUEST_PROTOCOL \"@eq 1\" \"id:204399,phase:1,pass,log,msg:'protocol-one',logdata:'%{MATCHED_VAR}',setvar:TX.protocol_count=%{MATCHED_VAR}\"\n",
        "SecRule &REQUEST_PROTOCOL \"@eq 0\" \"id:204398,phase:1,pass,log,msg:'protocol-zero'\"\n",
        "SecRule TX:protocol_count \"@streq 1\" \"id:204400,phase:2,pass,log,msg:'protocol-phase-two'\"\n",
        "SecRule &REQUEST_PROTOCOL \"@eq 2\" \"id:204403,phase:1,pass,log,msg:'protocol-wrong-count'\"\n",
        "SecRule &REQUEST_PROTOCOL \"@eq 1\" \"id:204401,phase:5,pass,log,msg:'protocol-phase-five'\"\n",
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(
            Request::with_uri(b"HEAD", b"/fruit/quince?label=yellow").with_protocol(b"1.0"),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            vec![204399]
        );
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("1"));
        assert_eq!(
            tx.readback(b"REQUEST_PROTOCOL").unwrap().unwrap()[0]
                .bytes
                .as_ref(),
            b"HTTP/1.0"
        );
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().last().unwrap().rule_id, 204400);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().last().unwrap().rule_id, 204401);
    }
    let mut absent = rules.transaction(Request::with_uri(b"HEAD", b"/fruit/quince?label=yellow"));
    assert_eq!(absent.readback(b"REQUEST_PROTOCOL").unwrap(), None);
    absent.process_request_headers().unwrap();
    assert_eq!(
        absent
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        vec![204398]
    );
    for malformed in ["&REQUEST_PROTOCOL:foo", "&REQUEST_PROTOCOL.foo"] {
        let invalid =
            format!("SecRuleEngine On\nSecRule {malformed} \"@eq 1\" \"id:204402,phase:1,pass\"\n");
        let error = Engine.load(&invalid).unwrap_err();
        assert!(
            error.to_string().contains("selector") || error.to_string().contains("count"),
            "expected selector-specific error for {malformed}, got: {error}"
        );
    }
}

#[path = "request_count/headers.rs"]
mod headers;

#[test]
fn combined_args_pattern_count_selects_matching_query_members() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS:/^fruit$/ \"@eq 2\" \"id:220131,phase:1,pass,log,msg:'combined-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}',setvar:TX.count=%{MATCHED_VAR}\"\n",
            "SecRule TX:count \"@streq 2\" \"id:220132,phase:1,pass,log,msg:'count-readback'\"\n",
        ))
        .expect("combined patterned count rules load");
    let args = [
        Argument {
            name: b"other",
            value: b"plum",
        },
        Argument {
            name: b"fruit",
            value: b"apple",
        },
        Argument {
            name: b"fruit",
            value: b"pear",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(
        messages
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [220131, 220132]
    );
    assert_eq!(
        messages[0].logdata.as_deref(),
        Some("2;ARGS:regex(^fruit$)")
    );

    for args in [
        &[][..],
        &[Argument {
            name: b"other",
            value: b"apple",
        }][..],
    ] {
        let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(args), None));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
    }
}

#[test]
fn combined_args_single_pattern_count_retains_public_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule &ARGS:/^fruit$/ \"@ge 0\" \"id:220133,phase:1,pass,log,msg:'single-combined-count',logdata:'%{MATCHED_VAR};%{MATCHED_VAR_NAME}',setvar:TX.count=%{MATCHED_VAR}\"\n",
            "SecRule TX:count \"@streq 1\" \"id:220134,phase:1,pass,log,msg:'single-count-readback'\"\n",
        ))
        .expect("single combined patterned count rules load");
    let args = [
        Argument {
            name: b"other",
            value: b"plum",
        },
        Argument {
            name: b"fruit",
            value: b"apple",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_argument_sources(Some(&args), None));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [220133, 220134]
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("1;ARGS:regex(^fruit$)")
    );
    assert_eq!(
        tx.readback(b"TX:count").unwrap().unwrap()[0].bytes.as_ref(),
        b"1"
    );
}

mod standalone_count_rounds {
    use super::*;

    #[test]
    fn original_public_rounds_reach_callbacks_retained_records_and_downstream() {
        use std::sync::{Arc, Mutex};
        #[derive(Debug)]
        struct Logs(Arc<Mutex<Vec<String>>>);
        impl modsec::Observer for Logs {
            fn on_phase(&self, _: modsec::PhaseEvent) {}
            fn on_message_with_metadata(
                &self,
                event: modsec::MessageObservation<'_>,
                _: modsec::MessageByteMetadata<'_>,
            ) {
                if event.message.rule_id == 885701 {
                    self.0
                        .lock()
                        .unwrap()
                        .push(event.message.logdata.clone().unwrap());
                }
            }
        }
        let logs = Arc::new(Mutex::new(Vec::new()));
        let rules = Engine
            .load(include_str!(
                "../../../verification/count-multimatch-rounds/original/multi.conf"
            ))
            .unwrap()
            .with_phase_observer(Logs(logs.clone()));
        for (uri, expected) in [
            (&b"/?mango=a"[..], vec!["1|1|1", "1|1|1"]),
            (&b"/?mango=a&mango=b"[..], vec!["2|2|2", "1|1|1"]),
        ] {
            logs.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
            tx.process_request_headers().unwrap();
            assert_eq!(*logs.lock().unwrap(), expected);
            assert_eq!(
                tx.messages()
                    .iter()
                    .filter(|m| m.rule_id == 885701)
                    .map(|m| m.logdata.as_deref().unwrap())
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(tx.tx_get("tx.snap").unwrap(), Some(&b"1"[..]));
            assert!(tx.messages().iter().any(|m| m.rule_id == 885702));
        }
    }

    #[test]
    fn regex_rounds_publish_captures_before_actions_and_records() {
        let rules = Engine
            .load(include_str!(
                "../../../verification/count-multimatch-rounds/inputs/reduced.conf"
            ))
            .unwrap();
        for (uri, values) in [
            (&b"/basket?mango=a&mango=b"[..], ["2", "32", "3332"]),
            (&b"/basket"[..], ["0", "30", "3330"]),
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
            tx.process_request_headers().unwrap();
            let expected: Vec<_> = values
                .iter()
                .enumerate()
                .map(|(i, value)| format!("{value}|{value}|{value}|{}", i + 1))
                .collect();
            let actual: Vec<_> = tx
                .messages()
                .iter()
                .filter(|m| m.rule_id == 286301)
                .map(|m| m.logdata.as_deref().unwrap())
                .collect();
            assert_eq!(actual, expected);
            assert_eq!(tx.tx_get("tx.count").unwrap(), Some(&b"3"[..]));
            assert_eq!(tx.tx_get("tx.1").unwrap(), Some(values[2].as_bytes()));
        }
    }

    #[test]
    fn pattern_identity_and_post_phase_two_keep_each_round() {
        let source =
            include_str!("../../../verification/count-multimatch-rounds/inputs/pattern.conf");
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?mango=a&mango=b"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| m.rule_id == 286301)
                .map(|m| m.logdata.as_deref().unwrap())
                .collect::<Vec<_>>(),
            [
                "ARGS_GET:regex(mango)|2|2|2|1",
                "ARGS_GET:regex(mango)|32|32|32|2",
                "ARGS_GET:regex(mango)|3332|3332|3332|3"
            ]
        );
        let rules = Engine
            .load(include_str!(
                "../../../verification/count-multimatch-rounds/inputs/post.conf"
            ))
            .unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/basket")
                .with_headers(&headers)
                .with_request_body(b"mango=a&mango=b"),
        );
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
        tx.process_request_body().unwrap();
        assert_eq!(tx.tx_get("tx.count").unwrap(), Some(&b"3"[..]));
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|m| m.rule_id == 286301)
                .map(|m| m.logdata.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["2|2|2|1", "32|32|32|2", "3332|3332|3332|3"]
        );
    }

    #[test]
    fn negation_numeric_noop_reset_partial_miss_and_disabled_controls() {
        let base =
            include_str!("../../../verification/count-multimatch-rounds/inputs/reduced.conf");
        for (operator, transforms, multimatch, expected) in [
            ("!@rx ^2$", "t:hexEncode,t:hexEncode", true, 2),
            ("@ge 0", "t:hexEncode,t:hexEncode", true, 3),
            (
                "@rx ([0-9]+)",
                "t:hexEncode,t:hexDecode,t:hexEncode",
                true,
                4,
            ),
            ("@rx ([0-9]+)", "t:lowercase,t:lowercase", true, 1),
            ("@rx ([0-9]+)", "t:hexEncode,t:none,t:hexEncode", true, 2),
            ("@rx ^(33[0-9]+)$", "t:hexEncode,t:hexEncode", true, 1),
            ("@rx ^z$", "t:hexEncode,t:hexEncode", true, 0),
            ("@rx ([0-9]+)", "t:hexEncode,t:hexEncode", false, 1),
        ] {
            let mut source = base
                .replace("@rx ([0-9]+)", operator)
                .replace("t:hexEncode,t:hexEncode", transforms);
            if !multimatch {
                source = source.replace("multiMatch,", "");
            }
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?mango=a&mango=b"));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages().iter().filter(|m| m.rule_id == 286301).count(),
                expected,
                "{operator}/{transforms}/{multimatch}"
            );
            assert_eq!(
                tx.tx_get("tx.count").unwrap(),
                Some(expected.to_string().as_bytes())
            );
        }
        assert!(Engine.load(&base.replace("@rx ([0-9]+)", "@rx (")).is_err());
    }
}
#[path = "request_count/target_updates.rs"]
mod target_updates;
#[path = "request_count/tx_capture.rs"]
mod tx_capture;

#[path = "request_count/tx_multimatch.rs"]
mod tx_multimatch;
