use modsec::{Engine, Header, Outcome, Request};

#[path = "phase1/remote_user.rs"]
mod remote_user;

#[path = "load_selector_compat.rs"]
mod load_selector_compat;

#[test]
fn section_2_1_get_post_get_ruleset_is_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n",
        ))
        .unwrap();

    let mut first = rules.transaction(Request::with_uri(b"GET", b"/example"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);

    let mut second = rules.transaction(Request::with_uri(b"POST", b"/example"));
    assert_eq!(
        second.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1001,
        }
    );

    let mut third = rules.transaction(Request::with_uri(b"GET", b"/example"));
    assert_eq!(third.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn official_setuid_fixture_user_collection_setvar_is_accepted() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:User-Agent \"^(.*)$\" \"id:'900018',phase:1,t:none,t:sha1,t:hexEncode,setuid:%{REQUEST_COOKIES:USER}%,nolog,pass\"\n",
        "SecRule REQUEST_HEADERS \".*\" \"id:'900021',phase:1,setvar:USER.score=+10\"\n",
        "SecRule REQUEST_HEADERS:User-Agent \"^(.*)$\" \"id:'900068',phase:1,t:none,t:sha1,t:hexEncode,setsid:%{REQUEST_COOKIES:PHPSESSID}2,nolog,pass\"\n",
        "SecRule REQUEST_HEADERS \".*\" \"id:'900022',phase:1,setvar:USER.score=+5\"\n",
    )).expect("official action-setuid.json#1 rules load");
    let headers = [
        Header {
            name: b"Host",
            value: b"localhost",
        },
        Header {
            name: b"User-Agent",
            value: b"My sweet little browser",
        },
        Header {
            name: b"Cookie",
            value: b"PHPSESSID=rAAAAAAA2t5uvjq435r4q7ib3vtdjq120",
        },
    ];
    let request = Request::with_uri(b"GET", b"/?key=value&key=other_value").with_headers(&headers);
    let mut transaction = rules.transaction(request);
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[path = "phase1/html_entity_tests.rs"]
mod html_entity_tests;
#[path = "collection_state/setrsc.rs"]
mod setrsc_tests;

#[test]
fn explicit_late_request_header_reentry_reuses_transaction_state() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:96431,phase:1,pass,log,msg:'fruit-pear',logdata:'count=%{TX.count}',tag:'fruit:pear',setvar:TX.count=+1\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq plum\" \"id:96432,phase:1,pass,log,msg:'fruit-plum',setvar:TX.plum=+1\"\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq loquat\" \"id:96435,phase:1,pass,log,msg:'fruit-loquat'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    tx.process_request_headers().unwrap(); // legacy API remains idempotent
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"1"[..]));
    tx.re_evaluate_request_headers_after_logging().unwrap();
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"2"[..]));
    tx.re_evaluate_request_headers_after_logging().unwrap();
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"3"[..]));
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [96431, 96431, 96431]
    );
    for (index, message) in tx.messages().iter().enumerate() {
        assert_eq!(message.message.as_deref(), Some("fruit-pear"));
        assert_eq!(
            message.logdata.as_deref(),
            Some(["count=1", "count=2", "count=3"][index])
        );
        assert_eq!(message.tags, ["fruit:pear"]);
    }

    let mut fresh = rules.transaction(Request::new("GET"));
    assert!(matches!(
        fresh.re_evaluate_request_headers_after_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    fresh.process_request_headers().unwrap();
    fresh.process_logging().unwrap();
    fresh.re_evaluate_request_headers_after_logging().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(fresh.tx_get("count").unwrap(), None);
}

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";

#[test]
fn standalone_skip_counts_later_phase_rules_and_zero_is_valid() {
    for (count, expected) in [("0", 2), ("1", 1), ("2", 0), ("9", 0)] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"phase:1,pass,skip:{count}\"\nSecAction \"phase:1,pass,log,msg:'fruit-apple',setvar:TX.fruit_apple=seen\"\nSecAction \"id:71002,phase:1,pass,log,msg:'fruit-pear',setvar:TX.fruit_pear=seen\"\n"
        );
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|e| panic!("{source}: {e}"));
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|m| m.message.as_deref())
                .collect::<Vec<_>>(),
            match expected {
                2 => vec!["fruit-apple", "fruit-pear"],
                1 => vec!["fruit-pear"],
                _ => vec![],
            },
            "skip:{count}"
        );
        assert_eq!(tx.tx_get("fruit_apple").unwrap().is_some(), expected == 2);
        assert_eq!(
            tx.tx_get("fruit_pear").unwrap().is_some(),
            expected == 2 || expected == 1
        );
    }

    // Explicit-ID standalone actions have the same count effect as ID-less ones.
    for (count, expected) in [
        ("0", vec!["fruit-apple", "fruit-pear"]),
        ("1", vec!["fruit-pear"]),
        ("2", vec![]),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:71004,phase:1,pass,skip:{count}\"\nSecMarker adjacent-one\nSecMarker adjacent-two\nSecAction \"phase:1,pass,log,msg:'fruit-apple',setvar:TX.fruit=apple\"\nSecAction \"phase:1,pass,log,msg:'fruit-pear',setvar:TX.fruit=pear\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|m| m.message.as_deref())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            tx.tx_get("fruit").unwrap().map(|v| v.to_vec()),
            expected
                .last()
                .map(|v| v.trim_start_matches("fruit-").as_bytes().to_vec())
        );
    }

    // Zero-count actions and TX state remain transaction-local.
    let rules = Engine.load("SecRuleEngine On\nSecAction \"phase:1,pass,skip:0\"\nSecAction \"phase:1,pass,setvar:TX.fruit=apple\"\n").unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"apple"[..]));
    }
}

#[test]
fn standalone_skip_accepts_idless_and_explicit_id_and_rejects_bad_counts() {
    for src in [
        "SecRuleEngine On\nSecAction \"phase:1,pass,skip:0\"\n",
        "SecRuleEngine On\nSecAction \"id:71003,phase:1,pass,skip:0\"\n",
    ] {
        assert!(Engine.load(src).is_ok(), "{src}");
    }
    for count in ["", "-1", "1.5", "abc", "18446744073709551616"] {
        let src = format!("SecRuleEngine On\nSecAction \"phase:1,pass,skip:{count}\"\n");
        assert!(Engine.load(&src).is_err(), "accepted skip:{count}");
    }
}

#[test]
fn standalone_skip_remaining_count_crosses_phase_boundary_and_is_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"phase:1,pass,skip:2\"\n",
            "SecAction \"phase:1,pass,log,msg:'fruit-apple'\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-pear',setvar:TX.fruit=pear\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-plum',setvar:TX.fruit=plum\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-kiwi',setvar:TX.fruit=kiwi\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 0);
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|m| m.message.as_deref())
                .collect::<Vec<_>>(),
            vec!["fruit-plum", "fruit-kiwi"]
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"kiwi"[..]));
    }
}

#[test]
fn standalone_skip_counts_rules_not_adjacent_labels_and_exhausts_at_phase_end() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:71010,phase:1,pass,skip:8\"\n",
            "SecMarker apple\n",
            "SecAction \"phase:1,pass,log,msg:'fruit-apple'\"\n",
            "SecMarker pear\n",
            "SecAction \"phase:1,pass,log,msg:'fruit-pear'\"\n",
            "SecMarker plum\n",
            "SecAction \"phase:1,pass,log,msg:'fruit-plum'\"\n",
            "SecMarker kiwi\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-apricot'\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-berry'\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-grape'\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-lime'\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-mango'\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-kiwi',setvar:TX.fruit=kiwi\"\n",
            "SecAction \"phase:2,pass,log,msg:'fruit-readback',setvar:TX.readback=%{TX.fruit}\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
        tx.process_request_body().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|m| m.message.as_deref())
                .collect::<Vec<_>>(),
            vec!["fruit-kiwi", "fruit-readback"]
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"kiwi"[..]));
        assert_eq!(tx.tx_get("readback").unwrap(), Some(&b"kiwi"[..]));
    }
}

#[test]
fn ordinary_statement_keywords_accept_ascii_case_variants() {
    for (keyword, body) in [
        (
            "sEcRuLe",
            "REQUEST_METHOD \"@streq GET\" \"id:70101,phase:1,deny,status:451\"",
        ),
        (
            "sEcAcTiOn",
            "\"id:70102,phase:1,pass,setvar:TX.fruit=apple\"",
        ),
        ("sEcMaRkEr", "fruit_label"),
        ("sEcDeFaUlTaCtIoN", "\"phase:1,pass\""),
    ] {
        let source = format!("SecRuleEngine On\n{keyword} {body}\n");
        assert!(Engine.load(&source).is_ok(), "{keyword}: {source}");
    }
    let rules = Engine
        .load("SecRuleEngine On\nsEcRuLe REQUEST_METHOD \"@streq GET\" \"id:70111,phase:1,deny,status:451\"\nsEcAcTiOn \"id:70112,phase:1,pass,setvar:TX.fruit=apple\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 70111,
        }
    );
}

#[test]
fn mixed_case_action_executes_assignment_and_literal_matching_stays_case_sensitive() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "sEcAcTiOn \"id:70121,phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "sEcRuLe TX:fruit \"@streq Apple\" \"id:70122,phase:1,deny,status:452\"\n",
            "sEcRuLe TX:fruit \"@streq apple\" \"id:70123,phase:1,deny,status:453\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 70123,
        }
    );
}

#[test]
fn mixed_case_default_action_and_marker_retain_ordinary_execution() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "sEcDeFaUlTaCtIoN \"phase:1,pass,log\"\n",
            "sEcMaRkEr fruit_marker\n",
            "sEcRuLe REQUEST_METHOD \"@streq GET\" \"id:70131,msg:'fruit label'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit label"));
}

#[test]
fn late_phase_default_nolog_retroactively_controls_secaction_without_changing_effects() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:973301,phase:1,pass,msg:'quince-early',setvar:TX.fruit=pear\"\n",
            "SecDefaultAction \"phase:1,pass,nolog\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:973302,phase:1,pass,log,msg:'quince-reader'\"\n",
            "SecAction \"id:973303,phase:1,pass,log,msg:'quince-explicit-log'\"\n",
            "SecAction \"id:973304,phase:1,pass,nolog,msg:'quince-explicit-nolog'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].rule_id, 973302);
    assert_eq!(messages[0].message.as_deref(), Some("quince-reader"));
    assert_eq!(messages[1].rule_id, 973303);
    assert_eq!(messages[1].message.as_deref(), Some("quince-explicit-log"));

    // The compiled ruleset is immutable; a fresh transaction independently
    // receives the same phase-local defaults and assignments.
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages().len(), 2);
}

#[test]
fn preserved_default_after_nolog_public_reduction_loads_and_runs_fresh_transactions() {
    let source = include_str!(
        "../../../verification/gaps/SECACTION-LABEL-READBACK-001/T1778/fixtures/default-after-nolog-p1-inherit.conf"
    );
    let rules = Engine.load(source).unwrap();
    for method in ["GET", "POST", "GET", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
    }
}

#[test]
fn late_phase_default_does_not_apply_to_other_phase_or_unrelated_phase_default() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:973311,phase:2,pass,msg:'quince-phase-two'\"\n",
            "SecAction \"id:973312,phase:1,pass,msg:'quince-phase-one'\"\n",
            "SecDefaultAction \"phase:1,pass,nolog\"\n",
            "SecDefaultAction \"phase:2,pass,log\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 973311);
}

#[test]
fn accepts_bare_streq_operand_and_retains_matching_effect_only() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD @streq POST \"id:71003,phase:1,pass,log,msg:'fruit label',logdata:'apple'\"\n")
        .unwrap();
    let mut matching = rules.transaction(Request::new("POST"));
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matching.messages().len(), 1);
    assert_eq!(
        matching.messages()[0].message.as_deref(),
        Some("fruit label")
    );
    assert_eq!(matching.messages()[0].logdata.as_deref(), Some("apple"));
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert!(fresh.messages().is_empty());
}

#[test]
fn rule_id_variable_is_current_rule_local_and_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:id \"@eq 1001\" \"id:1001,phase:1,pass\"\n",
            "SecRule RULE:id \"@eq 1002\" \"id:1002,phase:1,deny,status:451\"\n",
        ))
        .unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 1002
        }
    );
    let mut second = rules.transaction(Request::new("GET"));
    assert_eq!(
        second.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 1002
        }
    );
}

#[test]
fn engine_applies_transform_order_and_t_none_reset_per_rule_and_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq post\" \"id:20,phase:1,deny,t:urlDecode,t:lowercase\"\n",
        "SecRule REQUEST_METHOD \"@streq post\" \"id:21,phase:1,deny,t:lowercase,t:urlDecode\"\n",
    )).unwrap();
    let mut ordered = rules.transaction(Request::with_uri(b"%50OST", b"/same"));
    assert_eq!(
        ordered.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 20
        }
    );
    assert_eq!(ordered.request_uri(), b"/same");
    let reverse_rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq post\" \"id:21,phase:1,deny,t:lowercase,t:urlDecode\"\n",
    )).unwrap();
    let mut reversed = reverse_rules.transaction(Request::new("%50OST"));
    assert_eq!(
        reversed.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let reset = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:22,phase:1,deny,t:lowercase,t:none\"\n",
        ))
        .unwrap();
    let mut untouched = reset.transaction(Request::new("post"));
    assert_eq!(
        untouched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut matches_next_tx = reset.transaction(Request::new("POST"));
    assert_eq!(
        matches_next_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 22
        }
    );
}

#[test]
fn unimplemented_transformation_is_an_explicit_load_error() {
    let error = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:23,phase:1,deny,t:unknownTransform\"\n").unwrap_err();
    assert!(error.to_string().contains("unsupported transformation"));
}

#[test]
fn transformation_action_syntax_matches_v3_argument_boundaries() {
    // The public v3.0.17 RulesSet::load control accepts the canonical builtin,
    // but rejects empty/quoted arguments, whitespace after the separator,
    // quoting the label, and an extra trailing parameter.
    let valid = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:81001,phase:1,pass,t:lowercase\"\n")
        .unwrap();
    let mut tx = valid.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    for (id, action) in [
        (81002, "t:lowercase:"),
        (81003, "t:lowercase:\"x\""),
        (81004, "t: lowercase"),
        (81005, "t:\"lowercase\""),
        (81006, "t:lowercase,extra"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,{action}\"\n"
        );
        assert!(
            Engine.load(&source).is_err(),
            "unexpected acceptance: {action}"
        );
    }
}

#[test]
fn builtin_transform_spellings_and_reset_are_ascii_case_insensitive() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq pear\" \"id:24,phase:1,deny,T:LOWERCASE,t:TRIM\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new(" PEAR "));
    assert!(matches!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny { .. }
    ));

    let reset = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PEAR\" \"id:25,phase:1,deny,t:lowercase,T:NONE\"\n",
        ))
        .unwrap();
    let mut reset_hit = reset.transaction(Request::new("PEAR"));
    assert!(matches!(
        reset_hit.process_request_headers().unwrap(),
        Outcome::Deny { .. }
    ));
    let mut reset_miss = reset.transaction(Request::new("pear"));
    assert_eq!(
        reset_miss.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let miss = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq apple\" \"id:26,phase:1,deny,t:LoWeRcAsE\"\n")
        .unwrap();
    let mut no_match = miss.transaction(Request::new("pear"));
    assert_eq!(
        no_match.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let invalid = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq pear\" \"id:27,phase:1,deny,t:lowercaseExtra\"\n");
    assert!(
        invalid
            .unwrap_err()
            .to_string()
            .contains("unsupported transformation")
    );
}

#[test]
fn official_transformation_spellings_are_exact_and_byte_preserving() {
    // Each spelling is exercised through the public loader and a real
    // transaction; values are inert fruit labels, not command/path payloads.
    for (n, spelling) in [
        "normalisePath",
        "normalizePath",
        "normalisePathWin",
        "normalizePathWin",
    ]
    .into_iter()
    .enumerate()
    {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq pear\" \"id:{},phase:1,deny,t:{spelling}\"\n",
            260 + n
        );
        let set = Engine.load(&source).unwrap();
        let mut tx = set.transaction(Request::new("pear"));
        assert!(matches!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny { .. }
        ));
    }
    for spelling in ["cmdLine", "CmdLine", "CMDLINE", "cmdline"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq green-apple! red\" \"id:270,phase:1,deny,t:{spelling}\"\n"
        );
        let result = Engine.load(&source);
        let set = result.unwrap_or_else(|error| panic!("{spelling}: {error}"));
        let mut tx = set.transaction(Request::new("Green-apple!  red"));
        assert!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { .. }),
            "builtin spelling did not dispatch: {spelling}"
        );
    }
    let invalid = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq green-apple! red\" \"id:271,phase:1,deny,t:cmd_line\"\n");
    assert!(
        invalid.is_err(),
        "underscore spelling is not a built-in alias"
    );
}

#[test]
fn css_decode_is_available_through_public_rule_pipeline() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI_RAW \"@streq /fruit/pear\" \"id:253,phase:1,deny,t:cssDecode\"\n",
            "SecRule REQUEST_URI_RAW \"@streq /color/red\" \"id:254,phase:1,deny,t:cssDecode\"\n",
        ))
        .unwrap();
    let mut fruit = rules.transaction(Request::with_uri(b"GET", br"/fruit/pe\61 r"));
    assert_eq!(
        fruit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 253
        }
    );
    let mut color = rules.transaction(Request::with_uri(b"GET", br"/color/\72 ed"));
    assert_eq!(
        color.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 254
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_URI \"@streq /\" \"id:255,phase:1,pass,t:cssDecod\"\n").is_err());
}

#[test]
fn html_entity_decode_is_available_for_ordinary_fruit_uri_labels() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pear&apple\" \"id:98210,phase:1,deny,t:htmlEntityDecode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pear.apple\" \"id:98211,phase:1,deny,t:htmlEntityDecode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pear\" \"id:98212,phase:1,deny,t:htmlEntityDecode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pe&ar\" \"id:98213,phase:1,deny,t:htmlEntityDecode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pe&unknown;ar\" \"id:98214,phase:1,deny,t:htmlEntityDecode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pe&ampar\" \"id:98215,phase:1,deny,t:htmlEntityDecode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/pear&applex\" \"id:98216,phase:1,deny,t:htmlEntityDecode\"\n",
    )).unwrap();
    for (input, id) in [
        ("/fruit/pear&amp;apple", 98210),
        ("/fruit/pear&period;apple", 98211),
        ("/fruit/pe&#97;r", 98212),
        ("/fruit/pe&AMP;ar", 98213),
        ("/fruit/pe&unknown;ar", 98214),
        ("/fruit/pe&ampar", 98215),
        ("/fruit/pear&#38applex", 98216),
        ("/fruit/pear&#38apple", 98210),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", input.as_bytes()));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
}

#[test]
fn html_entity_decode_fruit_header_control_separates_uri_setup() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq /fruit/pear&applex\" \"id:98217,phase:1,deny,t:htmlEntityDecode\"\n",
    )).unwrap();
    let headers = [modsec::Header {
        name: b"X-Fruit",
        value: b"/fruit/pear&#38applex",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 98217,
        }
    );
}

#[test]
fn escape_seq_decode_runs_through_public_rules_and_rejects_unknown_spelling() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:256,phase:1,deny,t:escapeSeqDecode\"\n",
        ))
        .unwrap();
    let mut decoded = rules.transaction(Request::new(r"\120OST"));
    assert_eq!(
        decoded.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 256
        }
    );

    let reset = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:257,phase:1,deny,t:escapeSeqDecode,t:none\"\n",
        ))
        .unwrap();
    let mut untransformed = reset.transaction(Request::new(r"\120OST"));
    assert_eq!(
        untransformed.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:258,phase:1,pass,t:escapeSeqDecod\"\n")
        .is_err());
}

#[test]
fn utf8_to_unicode_runs_through_public_rule_pipeline() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/%u00e9%u1f350\" \"id:250,phase:1,deny,t:utf8toUnicode\"\n",
        "SecRule REQUEST_URI_RAW \"@streq /plain/pear\" \"id:251,phase:1,deny,t:utf8toUnicode\"\n",
    )).unwrap();
    let mut unicode = rules.transaction(Request::with_uri(b"GET", "/fruit/é🍐".as_bytes()));
    assert_eq!(
        unicode.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 250
        }
    );
    let mut ascii = rules.transaction(Request::with_uri(b"GET", b"/plain/pear"));
    assert_eq!(
        ascii.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 251
        }
    );
    let reset = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI_RAW \"@streq /fruit/é🍐\" \"id:252,phase:1,deny,t:utf8toUnicode,t:none\"\n",
    )).unwrap();
    let mut reset = reset.transaction(Request::with_uri(b"GET", "/fruit/é🍐".as_bytes()));
    assert_eq!(
        reset.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 252
        }
    );
}

#[test]
fn base64_decode_is_loaded_and_evaluated_by_public_engine_api() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq TestCase\" \"id:24,phase:1,deny,t:base64Decode\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("VGVzdENhc2U="));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 24
        }
    );
}

#[test]
fn base64_decode_ext_runs_through_public_rule_pipeline() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq TESTCASE\" \"id:25,phase:1,deny,t:base64DecodeExt,t:uppercase\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("VGVzdENhc2U="));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 25
        }
    );
}

#[test]
fn byte_encoding_transformations_compile_and_run_in_ordinary_rules() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq a+b\" \"id:2401,phase:1,deny,t:urlEncode\"\n",
            "SecRule REQUEST_METHOD \"@streq Hi\" \"id:2402,phase:1,deny,t:hexDecode\"\n",
            "SecRule REQUEST_METHOD \"@streq Zg==\" \"id:2403,phase:1,deny,t:base64Encode\"\n",
        ))
        .unwrap();
    for (method, rule_id) in [("a b", 2401), ("4869", 2402), ("f", 2403)] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id
            }
        );
    }
}

#[test]
fn sql_hex_decode_runs_through_public_rule_pipeline_for_plain_label_bytes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:2404,phase:1,deny,t:sqlHexDecode\"\n",
            "SecRule REQUEST_METHOD \"@streq pears\" \"id:2405,phase:1,deny,t:sqlHexDecode\"\n",
        ))
        .unwrap();
    let mut plain = rules.transaction(Request::new("apple"));
    assert_eq!(
        plain.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2404
        }
    );
    let mut ordinary_control = rules.transaction(Request::new("pears"));
    assert_eq!(
        ordinary_control.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2405
        }
    );
}

#[test]
fn path_transforms_are_exercised_through_public_rules() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit/pear/\" \"id:240,phase:1,deny,t:normalizePath\"\n",
        "SecRule REQUEST_URI \"@streq C:/fruit/pear/\" \"id:241,phase:1,deny,t:normalizePathWin\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit//apple/../pear/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 240
        }
    );
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"C:\\fruit\\apple\\..\\pear\\"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 241
        }
    );

    let reset = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /fruit//apple/../pear/\" \"id:242,phase:1,deny,t:normalizePath,t:none\"\n",
    )).unwrap();
    let mut tx = reset.transaction(Request::with_uri(b"GET", b"/fruit//apple/../pear/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 242
        }
    );

    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_URI \"@streq /\" \"id:243,phase:1,pass,t:normalizePathTypo\"\n").is_err());
}

#[test]
fn compress_whitespace_loads_and_matches_benign_label_text_through_public_api() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq post user\" \"id:242,phase:1,deny,t:compressWhitespace,t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST  \tUSER"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 242
        }
    );

    let reset_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST  USER\" \"id:243,phase:1,deny,t:compressWhitespace,t:none\"\n",
        ))
        .unwrap();
    let mut reset = reset_rules.transaction(Request::new("POST  USER"));
    assert_eq!(
        reset.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 243
        }
    );
    let case_variant = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST USER\" \"id:244,phase:1,deny,t:compressWhiteSpace\"\n").unwrap();
    let mut variant = case_variant.transaction(Request::new("POST  USER"));
    assert!(matches!(
        variant.process_request_headers().unwrap(),
        Outcome::Deny { .. }
    ));
}

#[test]
fn cmd_line_transform_is_available_through_public_engine_for_labels() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq green-apple! red\" \"id:245,phase:1,deny,t:cmdLine\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("Green-apple!  red"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 245
        }
    );

    let reset = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq Green-apple!  red\" \"id:246,phase:1,deny,t:cmdLine,t:none\"\n",
    )).unwrap();
    let mut tx = reset.transaction(Request::new("Green-apple!  red"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 246
        }
    );

    // The built-in dispatch is case-insensitive, but does not treat an
    // underscore as an alternate spelling.
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq Green\" \"id:247,phase:1,pass,t:cmdline\"\n").is_ok());
}

#[test]
fn base64_decode_preserves_unpadded_input_and_decodes_padded_input() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq apple\" \"id:9201,phase:1,deny,status:403,t:base64Decode\"\n",
    )).unwrap();
    let mut unpadded = rules.transaction(Request::new("YXBwbGU"));
    assert_eq!(
        unpadded.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut padded = rules.transaction(Request::new("YXBwbGU="));
    assert_eq!(
        padded.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9201
        }
    );
}

#[test]
fn path_transform_public_rule_normal_edge_and_error_cases() {
    // Known answers below are also checked against unmodified ModSecurity 3.0.17;
    // normalisation preserves relative-vs-absolute form and only Win folds '\\'.
    let cases: &[(&[u8], &str, &[u8], bool)] = &[
        (
            b"/fruit//apple/../pear/",
            "normalizePath",
            b"/fruit/pear/",
            true,
        ),
        (
            b"apple/../banana/../../pear",
            "normalizePath",
            b"../pear",
            true,
        ),
        (b"", "normalizePath", b"", true),
        (b"/fruit/pear", "normalizePath", b"/fruit/pear", true),
        (b"fruit/pear", "normalizePath", b"fruit/pear", true),
        (
            b"C:\\fruit\\apple\\..\\pear\\",
            "normalizePathWin",
            b"C:/fruit/pear/",
            true,
        ),
        (b"C:/fruit/pear", "normalizePathWin", b"C:/fruit/pear", true),
        (b"/fruit\\pear", "normalizePath", b"/fruit\\pear", true),
    ];
    for (index, (input, transform, expected, should_match)) in cases.iter().enumerate() {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule REQUEST_URI \"{} {}\" \"id:{},phase:1,deny,t:{}\"\n",
                if expected.is_empty() { "@rx" } else { "@streq" },
                if expected.is_empty() {
                    "^$".to_owned()
                } else {
                    String::from_utf8_lossy(expected).into_owned()
                },
                250 + index,
                transform
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", input));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            if *should_match {
                Outcome::Deny {
                    status: 403,
                    rule_id: (250 + index) as u64,
                }
            } else {
                Outcome::Continue
            }
        );
    }
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_URI \"@streq /\" \"id:270,phase:1,pass,t:normalizePathTypo\"\n").is_err());
}

#[test]
fn negated_regex_matches_each_repeated_request_header_candidate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Probe \"!@rx hit\" \"id:8104,phase:1,pass,setvar:TX.expected=1\"\n",
        ))
        .unwrap();
    let headers = [
        Header {
            name: b"X-Probe",
            value: b"hit",
        },
        Header {
            name: b"X-Probe",
            value: b"miss",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("expected").unwrap(), Some(b"1".as_slice()));

    let all_positive = [
        Header {
            name: b"X-Probe",
            value: b"hit",
        },
        Header {
            name: b"X-Probe",
            value: b"hit again",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&all_positive));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("expected").unwrap(), None);

    let no_positive = [
        Header {
            name: b"X-Probe",
            value: b"miss",
        },
        Header {
            name: b"X-Probe",
            value: b"still-miss",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&no_positive));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("expected").unwrap(), Some(b"1".as_slice()));
}
#[test]
fn three_independent_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let get = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get.as_bytes(), b"/example"));
    assert_eq!(tx.request_uri(), b"/example");
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let post = String::from("POST");
    let mut tx = rules.transaction(Request::with_uri(post.as_bytes(), b"/example"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1001
        }
    );
    let get_again = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get_again.as_bytes(), b"/example"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn matched_method_macros_are_available_to_ordered_setvar_actions_only_on_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7701,phase:1,pass,setvar:TX.method=%{MATCHED_VAR},setvar:TX.name=%{MATCHED_VAR_NAME}\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7702,phase:1,pass,setvar:TX.prior=%{TX.method}\"\n",
    )).unwrap();
    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(post.tx_get("method").unwrap(), Some(b"POST".as_slice()));
    assert_eq!(
        post.tx_get("name").unwrap(),
        Some(b"REQUEST_METHOD".as_slice())
    );
    assert_eq!(post.tx_get("prior").unwrap(), Some(b"POST".as_slice()));

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(get.tx_get("method").unwrap(), None);
    assert_eq!(get.tx_get("name").unwrap(), None);
    assert_eq!(get.tx_get("prior").unwrap(), None);
}

#[test]
fn request_method_macro_expands_in_setvar_and_dynamic_rhs_for_both_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq PUT\" \"id:56001,phase:1,pass,setvar:TX.probe=%{REQUEST_METHOD}\"\n",
        "SecRule TX:probe \"@streq %{REQUEST_METHOD}\" \"id:56002,phase:1,deny,status:418,msg:'dynamic RHS matched'\"\n",
    )).unwrap();

    let mut put = rules.transaction(Request::new("PUT"));
    assert_eq!(
        put.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 56002
        }
    );
    assert_eq!(put.tx_get("probe").unwrap(), Some(b"PUT".as_slice()));

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(get.tx_get("probe").unwrap(), None);
}

#[test]
fn tx_count_match_macros_bind_count_and_tx_name_for_absent_and_preset_keys() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7710,phase:1,pass,setvar:TX.probe=1\"\n",
        "SecRule &TX:probe \"@eq 0\" \"id:7711,phase:1,pass,setvar:TX.absent=%{MATCHED_VAR}|%{MATCHED_VAR_NAME}\"\n",
        "SecRule &TX:probe \"@eq 1\" \"id:7712,phase:1,pass,setvar:TX.preset=%{MATCHED_VAR}|%{MATCHED_VAR_NAME}\"\n",
    )).unwrap();

    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        absent.tx_get("absent").unwrap(),
        Some(b"0|TX:probe".as_slice())
    );
    assert_eq!(absent.tx_get("preset").unwrap(), None);

    let mut preset = rules.transaction(Request::new("POST"));
    assert_eq!(preset.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(preset.tx_get("absent").unwrap(), None);
    assert_eq!(
        preset.tx_get("preset").unwrap(),
        Some(b"1|TX:probe".as_slice())
    );
}

#[test]
fn implicit_regex_operator_supports_match_negation_and_invalid_pattern() {
    // This is the raw SecLang spelling used by recommended configurations:
    // absent an explicit @operator prefix, the quoted operand is a regex.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "^P[OA]ST$" "id:8101,phase:1,deny,status:403""#,
            "\n",
            r#"SecRule REQUEST_METHOD "!^GET$" "id:8102,phase:1,deny,status:404""#,
            "\n",
        ))
        .unwrap();
    for (method, expected) in [
        (
            b"POST".as_slice(),
            Outcome::Deny {
                status: 403,
                rule_id: 8101,
            },
        ),
        (
            b"PAST".as_slice(),
            Outcome::Deny {
                status: 403,
                rule_id: 8101,
            },
        ),
        (b"GET".as_slice(), Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
    let mut tx = rules.transaction(Request::with_uri(b"PUT", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 404,
            rule_id: 8102
        }
    );

    let invalid = Engine.load(concat!(
        "SecRuleEngine On\n",
        r#"SecRule REQUEST_METHOD "(" "id:8103,phase:1,pass""#,
        "\n"
    ));
    assert!(invalid.is_err());
}

#[test]
fn implicit_regex_preserves_whitespace_and_matches_tx_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8110,phase:1,pass,setvar:TX.method=GET POST\"\n",
            r#"SecRule TX:method "^GET POST$" "id:8111,phase:1,deny,status:405""#,
            "\n",
            r#"SecRule TX:method "!^GET POST$" "id:8112,phase:1,deny,status:406""#,
            "\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 8111
        }
    );
    // Test the negated whitespace-bearing pattern independently so the
    // preceding positive rule cannot deny before the negated rule is reached.
    let negated = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8113,phase:1,pass,setvar:TX.method=GET\"\n",
            r#"SecRule TX:method "!^GET POST$" "id:8114,phase:1,deny,status:406""#,
            "\n",
        ))
        .unwrap();
    let mut tx = negated.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 406,
            rule_id: 8114
        }
    );
}

#[test]
fn multiple_rules_decline_then_match_in_source_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:10,phase:1,deny,status:401\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:11,phase:1,deny,status:402\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:12,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 11
        }
    );
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 10
        }
    );
}
#[test]
fn unsupported_syntax_is_an_error() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:1\"\n")
            .is_ok()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"phase:1\"\n")
            .is_ok()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule UNKNOWN_SELECTOR \"@streq /\" \"id:1,phase:1,deny\"\n")
            .is_err()
    );
    assert!(Engine.load("SecRuleEngine Invalid\n").is_err());
}

#[test]
fn engine_modes_control_disruptive_actions_and_repeated_mode_uses_last_value() {
    let rule = "SecRule REQUEST_METHOD \"@streq POST\" \"id:8,phase:1,deny,status:418\"\n";
    for (mode, expected) in [
        (
            "On",
            Outcome::Deny {
                status: 418,
                rule_id: 8,
            },
        ),
        ("Off", Outcome::Continue),
        ("DetectionOnly", Outcome::Continue),
    ] {
        let source = format!("SecRuleEngine {mode}\n{rule}");
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            expected,
            "mode {mode}"
        );
    }

    let rules = Engine
        .load(&format!("SecRuleEngine Off\nSecRuleEngine On\n{rule}"))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 8
        }
    );
}

#[test]
fn omitted_engine_mode_defaults_to_detection_only_and_keeps_effects_scoped() {
    let source = concat!(
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:81,phase:1,pass,setvar:tx.fruit=pear,msg:'fruit matched'\"\n",
        "SecRule TX:fruit \"@streq pear\" \"id:82,phase:1,deny,status:421,msg:'fruit read back'\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut hit = rules.transaction(Request::new("GET"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.tx_get("fruit").unwrap(), Some(&b"pear"[..]));
    assert_eq!(
        hit.messages()
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        [Some("fruit matched"), Some("fruit read back")]
    );

    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("fruit").unwrap(), None);
    assert!(miss.messages().is_empty());

    let on_rules = Engine.load(&format!("SecRuleEngine On\n{source}")).unwrap();
    let mut explicit_on = on_rules.transaction(Request::new("GET"));
    assert_eq!(
        explicit_on.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 82
        }
    );

    for (mode, expected, message_count) in [
        ("Off", Outcome::Continue, 0),
        ("DetectionOnly", Outcome::Continue, 2),
    ] {
        let source = format!("SecRuleEngine {mode}\n{source}");
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), expected, "{mode}");
        assert_eq!(tx.messages().len(), message_count, "{mode}");
        assert_eq!(
            tx.tx_get("fruit").unwrap(),
            (message_count == 2).then_some(&b"pear"[..]),
            "{mode}"
        );
    }

    // The last setting in one combined stream takes effect; absent settings
    // do not erase an earlier explicit mode.
    for (prefix, denied) in [
        ("SecRuleEngine On\nSecRuleEngine Off\n", false),
        ("SecRuleEngine Off\nSecRuleEngine On\n", true),
        ("SecRuleEngine Off\n", false),
        ("SecRuleEngine On\n", true),
        ("SecRuleEngine DetectionOnly\n", false),
    ] {
        let rules = Engine.load(&format!("{prefix}{source}")).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            matches!(tx.process_request_headers().unwrap(), Outcome::Deny { .. }),
            denied,
            "{prefix}"
        );
    }
}

#[test]
fn host_readback_reports_transaction_owned_startup_mode_across_phases() {
    use modsec::{RuleEngineMode, RuleEngineModeSetting};

    let source = "SecRule REQUEST_HEADERS:X-Fruit \"@streq kumquat\" \"id:6711,phase:1,pass,log,msg:'fruit kumquat',logdata:'sample-kumquat'\"\n";
    let explicit = Engine
        .load(&format!("SecRuleEngine DetectionOnly\n{source}"))
        .unwrap();
    let omitted = Engine.load(source).unwrap();
    let matched_headers = [Header {
        name: b"X-Fruit",
        value: b"kumquat",
    }];
    let control_headers = [Header {
        name: b"X-Fruit",
        value: b"kumquat",
    }];
    let mut matched = explicit.transaction(Request::new("GET").with_headers(&matched_headers));
    let mut control = omitted.transaction(Request::new("GET").with_headers(&control_headers));
    assert_eq!(matched.rule_engine_mode(), RuleEngineMode::DetectionOnly);
    assert_eq!(
        matched.rule_engine_mode_setting(),
        RuleEngineModeSetting::Explicit(RuleEngineMode::DetectionOnly)
    );
    assert_eq!(control.rule_engine_mode(), RuleEngineMode::DetectionOnly);
    assert_eq!(
        control.rule_engine_mode_setting(),
        RuleEngineModeSetting::PropertyNotSet
    );

    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matched.messages().len(), 1);
    assert_eq!(
        control.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(control.messages().len(), 1);
    assert_eq!(
        matched.rule_engine_mode_setting(),
        RuleEngineModeSetting::Explicit(RuleEngineMode::DetectionOnly)
    );
    assert_eq!(
        control.rule_engine_mode_setting(),
        RuleEngineModeSetting::PropertyNotSet
    );
    assert_eq!(matched.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(matched.messages().len(), 1);
    assert_eq!(
        matched.rule_engine_mode_setting(),
        RuleEngineModeSetting::Explicit(RuleEngineMode::DetectionOnly)
    );
    assert_eq!(control.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(control.messages().len(), 1);
    assert_eq!(
        control.rule_engine_mode_setting(),
        RuleEngineModeSetting::PropertyNotSet
    );
    assert_ne!(matched.messages().as_ptr(), control.messages().as_ptr());

    let nonmatching_headers = [Header {
        name: b"X-Fruit",
        value: b"peach",
    }];
    let mut nonmatching =
        omitted.transaction(Request::new("GET").with_headers(&nonmatching_headers));
    assert_eq!(
        nonmatching.rule_engine_mode_setting(),
        RuleEngineModeSetting::PropertyNotSet
    );
    assert_eq!(
        nonmatching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(nonmatching.messages().is_empty());
    let fresh = explicit.transaction(Request::new("GET").with_headers(&nonmatching_headers));
    assert_eq!(
        fresh.rule_engine_mode_setting(),
        RuleEngineModeSetting::Explicit(RuleEngineMode::DetectionOnly)
    );
    assert!(fresh.messages().is_empty());
    assert_eq!(
        fresh.rule_engine_mode_setting(),
        RuleEngineModeSetting::Explicit(RuleEngineMode::DetectionOnly)
    );
    assert_eq!(matched.messages().len(), 1);
}

#[test]
fn engine_mode_case_and_duplicate_directives_match_effective_behavior() {
    let rule = "SecRule REQUEST_METHOD \"@streq POST\" \"id:18,phase:1,deny,status:419\"\n";
    for (source, expected, label) in [
        (
            format!("secruleengine OFF\n{rule}"),
            Outcome::Continue,
            "lowercase directive and uppercase OFF",
        ),
        (
            format!("SecRuleEngine detectiononly\n{rule}"),
            Outcome::Continue,
            "lowercase detectiononly",
        ),
        (
            format!("SecRuleEngine On\nSecRuleEngine Off\n{rule}"),
            Outcome::Continue,
            "On followed by Off",
        ),
        (
            format!("SecRuleEngine Off\nSecRuleEngine On\n{rule}"),
            Outcome::Deny {
                status: 419,
                rule_id: 18,
            },
            "Off followed by On",
        ),
    ] {
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(tx.process_request_headers().unwrap(), expected, "{label}");
    }
    assert!(Engine.load("SecRuleEngine bogus\n").is_err());
}

#[test]
fn secaction_executes_setvar_in_phase_one_and_exposes_tx() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:900990,phase:1,pass,nolog,setvar:tx.crs_setup_version=4310\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("crs_setup_version").unwrap(),
        Some(b"4310".as_slice())
    );
}

#[test]
fn action_compiler_uses_generated_quoted_action_grammar_and_rejects_unknown_transforms() {
    assert!(
        Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:901010,phase:1,t:none,pass,nolog,setvar:'tx.note=one,two'\"\n",
            ))
            .is_err()
    );
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:901012,phase:1,t:none,pass,nolog,setvar:'tx.note=one'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("note").unwrap(), Some(b"one".as_slice()));

    let uni_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq A\" \"id:901011,phase:1,deny,t:urlDecodeUni\"\n",
        ))
        .unwrap();
    let mut transformed = uni_rules.transaction(Request::new("%uff21"));
    assert_eq!(
        transformed.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 901011
        }
    );
    let unknown = Engine.load(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:901012,phase:1,t:unknownTransform,pass\"\n",
    );
    assert!(unknown.is_err(), "unsupported transformation was accepted");
}

#[test]
fn request_method_uses_compiled_string_and_numeric_operators_with_negation() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@contains PO\" \"id:2001,phase:1,deny,status:401\"\n",
            "SecRule REQUEST_METHOD \"!@streq GET\" \"id:2002,phase:1,deny,status:402\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 2001
        }
    );
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 2002
        }
    );

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@gt 4\" \"id:2003,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("5"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2003
        }
    );
}

#[test]
fn unsupported_method_operator_is_rejected_during_loading() {
    use modsec::Engine;
    let error = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@unimplemented POST\" \"id:2004,phase:1,deny\"\n")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn phase_one_skip_counts_following_rules_only_after_a_match() {
    let skipped = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:31,phase:1,pass,skip:1\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:32,phase:1,deny,status:402\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:33,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = skipped.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 33
        }
    );

    let unskipped = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:41,phase:1,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:42,phase:1,deny,status:402\"\n",
        ))
        .unwrap();
    let mut tx = unskipped.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 42
        }
    );

    let skip_last = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:51,phase:1,pass,skip:3\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:52,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = skip_last.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let mut tx = skipped.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn malformed_skip_argument_is_rejected_during_loading() {
    let missing =
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:61,phase:1,pass,skip\"\n";
    assert!(
        Engine.load(missing).is_err(),
        "accepted skip without a count"
    );
    for argument in ["", "nope", "-1", "'1'"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:61,phase:1,pass,skip:{argument}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted skip:{argument}");
    }
}

#[test]
fn conditional_zero_skip_is_a_noop_and_positive_skip_still_skips() {
    let zero_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:96401,phase:1,pass,nolog,skip:0\"\n",
            "SecAction \"id:96402,phase:1,pass,log,msg:'fruit-longan',setvar:TX.fruit=longan\"\n",
        ))
        .unwrap();

    for method in ["POST", "GET", "POST"] {
        let mut tx = zero_rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .filter_map(|message| message.message.as_deref())
                .collect::<Vec<_>>(),
            ["fruit-longan"]
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"longan"[..]));
    }

    let one_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:96401,phase:1,pass,nolog,skip:1\"\n",
            "SecAction \"id:96402,phase:1,pass,log,msg:'fruit-longan',setvar:TX.fruit=longan\"\n",
        ))
        .unwrap();
    let mut post = one_rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert!(post.messages().is_empty());
    assert_eq!(post.tx_get("fruit").unwrap(), None);

    let mut get = one_rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert_eq!(get.messages().len(), 1);
    assert_eq!(get.tx_get("fruit").unwrap(), Some(&b"longan"[..]));
}

#[test]
fn skip_after_marker_resumes_after_marker_and_only_after_a_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:71,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:72,phase:1,deny,status:402\"\n",
            "SecMarker END\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:73,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 73
        }
    );
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn skip_after_bypasses_tx_assignment_then_resumes_ordered_updates_per_transaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:74,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:75,phase:1,pass,setvar:TX.path=before\"\n",
            "SecMarker END\n",
            "SecAction \"id:76,phase:1,pass,setvar:TX.resumed=after\"\n",
        ))
        .unwrap();

    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(post.tx_get("path").unwrap(), None);
    assert_eq!(post.tx_get("resumed").unwrap(), Some(b"after".as_slice()));

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(get.tx_get("path").unwrap(), Some(b"before".as_slice()));
    assert_eq!(get.tx_get("resumed").unwrap(), Some(b"after".as_slice()));

    // A fresh transaction must not inherit either transaction's TX value.
    let mut fresh_post = rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh_post.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(fresh_post.tx_get("path").unwrap(), None);
    assert_eq!(
        fresh_post.tx_get("resumed").unwrap(),
        Some(b"after".as_slice())
    );
}

#[test]
fn skip_after_repeated_matches_and_missing_marker() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:81,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:82,phase:1,pass,skipAfter:END\"\n",
            "SecMarker END\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 83
        }
    );
    let missing = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:84,phase:1,pass,skipAfter:ABSENT\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:85,phase:1,deny,status:405\"\n",
        ))
        .unwrap();
    let mut tx = missing.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut tx = missing.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 85
        }
    );
}
#[test]
fn skip_after_state_is_phase_local_across_public_transaction_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8601,phase:1,pass,setvar:TX.early=seen\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8602,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8603,phase:1,deny,status:460\"\n",
            "SecMarker END\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:8604,phase:3,deny,status:461\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_response_status(201));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("early").unwrap(), Some(b"seen".as_slice()));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 8604
        }
    );
}

#[test]
fn response_status_is_staged_until_response_headers_but_remains_observable() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:8701,phase:1,deny,status:470\"\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:8702,phase:3,deny,status:471\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_status(201));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.response_status(), Some(201));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 471,
            rule_id: 8702
        }
    );

    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        missing.process_response_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn malformed_rule_reports_line() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule broken\n")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn parser_handles_comments_blank_lines_and_missing_final_newline() {
    let _rules = Engine
        .load("# supported comment\n\nSecRuleEngine On # comment\n")
        .unwrap();

    let rules = Engine
        .load("# heading\n\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:7,phase:1,deny\"")
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7
        }
    );
}

#[test]
fn malformed_lexical_input_is_reported_at_its_line() {
    let error = Engine.load("SecRuleEngine On\nSecRule §\n").unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn public_transaction_tx_state_is_byte_preserving_and_isolated() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let bytes = [0, 0xff, b'x'];
    let mut first = rules.transaction(Request::new("GET"));
    let second = rules.transaction(Request::new("GET"));
    first.tx_set("TX.sample", &bytes).unwrap();
    assert_eq!(first.tx_get("sample").unwrap(), Some(bytes.as_slice()));
    assert_eq!(second.tx_get("TX.sample").unwrap(), None);
}

#[test]
fn executes_original_crs_setup_and_paranoia_defaults_with_absent_and_presupplied_tx() {
    // Unmodified excerpts from pinned CRS 4.31.0, including complete statement
    // boundaries (setup lines 947-955; initialization lines 116-134).
    const CRS: &str = "/opt/owasp-crs-4.31.0";
    fn physical_lines(path: &str, first: usize, last: usize) -> String {
        let content = std::fs::read_to_string(format!("{CRS}/{path}")).unwrap();
        let lines: Vec<_> = content.lines().collect();
        lines[first - 1..last].join("\n") + "\n"
    }
    let setup = physical_lines("crs-setup.conf.example", 947, 955);
    let initialization = physical_lines("rules/REQUEST-901-INITIALIZATION.conf", 116, 134);
    let source = format!("SecRuleEngine On\n{setup}{initialization}");
    let rules = Engine.load(&source).unwrap();
    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        missing.tx_get("crs_setup_version").unwrap(),
        Some(b"4310".as_slice())
    );
    assert_eq!(
        missing.tx_get("blocking_paranoia_level").unwrap(),
        Some(b"1".as_slice())
    );
    assert_eq!(
        missing.tx_get("detection_paranoia_level").unwrap(),
        Some(b"1".as_slice())
    );

    let mut existing = rules.transaction(Request::new("GET"));
    existing.tx_set("blocking_paranoia_level", b"3").unwrap();
    existing.tx_set("detection_paranoia_level", b"4").unwrap();
    assert_eq!(
        existing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        existing.tx_get("blocking_paranoia_level").unwrap(),
        Some(b"3".as_slice())
    );
    assert_eq!(
        existing.tx_get("detection_paranoia_level").unwrap(),
        Some(b"4".as_slice())
    );
}

#[test]
fn phase_one_compares_tx_values_in_order_with_string_numeric_and_dynamic_rhs() {
    use modsec::{Engine, Outcome, Request};
    let engine = Engine;
    let source = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:71,phase:1,pass,setvar:TX.name=ready"
SecRule TX:name "@streq ready" "id:72,phase:1,pass,setvar:TX.number=12"
SecRule TX:number "@eq 12" "id:73,phase:1,pass,setvar:TX.expected=12"
SecRule TX:number "@ge %{TX.expected}" "id:74,phase:1,deny,status:409"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 74
        }
    );

    let source = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:81,phase:1,pass,setvar:TX.empty="
SecRule TX:empty "@rx ^$" "id:82,phase:1,deny,status:410"
"#;
    // Native v3.0.17 rejects this exact SecLang assignment during loading;
    // present-empty values remain available via the public transaction API.
    assert!(engine.load(source).is_err());

    // SecAction uses the same assignment grammar and must reject the same
    // empty RHS rather than creating a present-empty TX variable.
    assert!(
        engine
            .load("SecRuleEngine On\nSecAction \"id:83,phase:1,pass,setvar:TX.empty=\"\n")
            .is_err()
    );

    let source = r#"SecRuleEngine On
SecRule TX:missing "@rx ^$" "id:90,phase:1,deny,status:411"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let source = r#"SecRuleEngine On
SecRule TX:missing "!@streq x" "id:91,phase:1,deny,status:411"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn tx_regex_negation_preserves_present_values_and_does_not_match_absence() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:missing \"!@rx x\" \"id:3010,phase:1,deny,status:425\"\n",
            "SecRule TX:present \"!@rx x\" \"id:3011,phase:1,deny,status:426\"\n",
        ))
        .unwrap();

    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);

    let mut present = rules.transaction(Request::new("GET"));
    present.tx_set("present", b"y").unwrap();
    assert_eq!(
        present.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 426,
            rule_id: 3011,
        }
    );
}

#[test]
fn public_engine_compares_tx_values_with_dynamic_rhs_and_negation() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:mode \"@streq %{TX.expected}\" \"id:3001,phase:1,deny,status:401\"\n",
            "SecRule TX:score \"@ge %{TX.threshold}\" \"id:3002,phase:1,deny,status:402\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("TX.mode", b"block").unwrap();
    tx.tx_set("TX.expected", b"block").unwrap();
    tx.tx_set("TX.score", b"7tail").unwrap();
    tx.tx_set("TX.threshold", b"7").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 3001
        }
    );
}

#[test]
fn public_engine_applies_operator_negation_to_tx_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:mode \"!@streq other\" \"id:3003,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("mode", b"block").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 3003
        }
    );
}

#[test]
fn public_engine_does_not_negate_a_missing_tx_target() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:missing \"!@streq x\" \"id:3005,phase:1,deny,status:423\"\n",
            "SecRule TX:present \"!@streq x\" \"id:3006,phase:1,deny,status:424\"\n",
        ))
        .unwrap();
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);

    let mut present = rules.transaction(Request::new("GET"));
    present.tx_set("present", b"y").unwrap();
    assert_eq!(
        present.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 424,
            rule_id: 3006
        }
    );
}

#[test]
fn public_engine_preserves_empty_and_missing_tx_distinction_for_lookup() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("TX.empty", b"").unwrap();
    assert_eq!(tx.tx_get("empty").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("missing").unwrap(), None);
}

#[test]
fn public_engine_numeric_operator_accepts_leading_vertical_tab() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@gt 1" "id:3004,phase:1,deny""#,
            "\n"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"\x0b2", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 3004
        }
    );
}

#[test]
fn public_engine_executes_original_crs_901_default_score_and_threshold_group() {
    // These are the original REQUEST-901-INITIALIZATION.conf rules (including
    // their action RHSs), without rewriting the SecLang inputs.
    let rules = Engine.load(r#"SecRuleEngine On
SecRule &TX:inbound_anomaly_score_threshold "@eq 0" "id:901100,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.inbound_anomaly_score_threshold=5'"
SecRule &TX:outbound_anomaly_score_threshold "@eq 0" "id:901110,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.outbound_anomaly_score_threshold=4'"
SecRule &TX:reporting_level "@eq 0" "id:901111,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.reporting_level=4'"
SecRule &TX:early_blocking "@eq 0" "id:901115,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.early_blocking=0'"
SecRule &TX:sampling_percentage "@eq 0" "id:901130,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.sampling_percentage=100'"
SecRule &TX:critical_anomaly_score "@eq 0" "id:901140,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.critical_anomaly_score=5'"
SecRule &TX:error_anomaly_score "@eq 0" "id:901141,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.error_anomaly_score=4'"
SecRule &TX:warning_anomaly_score "@eq 0" "id:901142,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.warning_anomaly_score=3'"
SecRule &TX:notice_anomaly_score "@eq 0" "id:901143,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.notice_anomaly_score=2'"
"#).unwrap();

    let names = [
        ("inbound_anomaly_score_threshold", b"5".as_slice()),
        ("outbound_anomaly_score_threshold", b"4".as_slice()),
        ("reporting_level", b"4".as_slice()),
        ("early_blocking", b"0".as_slice()),
        ("sampling_percentage", b"100".as_slice()),
        ("critical_anomaly_score", b"5".as_slice()),
        ("error_anomaly_score", b"4".as_slice()),
        ("warning_anomaly_score", b"3".as_slice()),
        ("notice_anomaly_score", b"2".as_slice()),
    ];
    let mut defaults = rules.transaction(Request::new("GET"));
    assert_eq!(
        defaults.process_request_headers().unwrap(),
        Outcome::Continue
    );
    for (name, value) in names {
        assert_eq!(defaults.tx_get(name).unwrap(), Some(value), "{name}");
    }

    let mut configured = rules.transaction(Request::new("GET"));
    for (name, _) in names {
        configured.tx_set(name, b"77").unwrap();
    }
    assert_eq!(
        configured.process_request_headers().unwrap(),
        Outcome::Continue
    );
    for (name, _) in names {
        assert_eq!(
            configured.tx_get(name).unwrap(),
            Some(b"77".as_slice()),
            "{name}"
        );
    }
}

#[test]
fn missing_tx_macro_assignment_rhs_continues_without_sticky_failure() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:990001,phase:1,pass,nolog,setvar:tx.before=done\"\n",
            "SecAction \"id:990002,phase:1,pass,nolog,setvar:tx.after=%{TX.missing}\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("before").unwrap(), Some(b"done".as_slice()));
    assert_eq!(tx.tx_get("after").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn validation_operators_execute_and_preserve_typed_parameter_errors() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateByteRange 65-90\" \"id:998,phase:1,deny,status:406\"\n").unwrap();
    assert_eq!(
        rules
            .transaction(Request::new("POST"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        rules
            .transaction(Request::new("PoST"))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 406,
            rule_id: 998
        }
    );
    let err = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateByteRange 256\" \"id:999,phase:1,deny\"\n").unwrap_err();
    assert!(
        std::error::Error::source(&err)
            .unwrap()
            .downcast_ref::<modsec::validation::ByteRangeError>()
            .is_some()
    );
    let url = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateUrlEncoding\" \"id:1000,phase:1,deny\"\n").unwrap();
    assert_eq!(
        url.transaction(Request::new("%2f"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        url.transaction(Request::new("%G0"))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1000
        }
    );
}

#[test]
fn validate_byte_range_harness_projection_does_not_override_load_rejection() {
    // The v3.0.17 unit fixture's ordinal 3 expects a false operator verdict
    // for NUL with the malformed parameter `xxx`. Its unit harness ignores
    // operator initialization failure and projects a zero-initialized table;
    // public ruleset loading correctly rejects the same malformed parameter.
    let error = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateByteRange xxx\" \"id:998003,phase:1,pass\"\n")
        .unwrap_err();
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<modsec::validation::ByteRangeError>()
            .is_some()
    );
}

#[test]
fn validate_byte_range_accepts_fixture_ordinal_seven_under_public_load() {
    // Keep the original fixture text (U+00D0 followed by U+0090) and its
    // 0-255 parameter. Both UTF-8 bytes of each scalar are in range.
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@validateByteRange 0-255\" \"id:998004,phase:1,deny,status:406\"\n")
        .unwrap();
    assert_eq!(
        rules
            .transaction(Request::new("Ð\u{90}"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
}

#[test]
fn static_regex_positive_negative_and_invalid() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@rx ^P[OA]ST$\" \"id:20,phase:1,deny\"\n",
            "SecRule REQUEST_METHOD \"!@rx ^GET$\" \"id:21,phase:1,deny,status:401\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 20
        }
    );
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 21
        }
    );
    let error = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx (\" \"id:1,phase:1,deny\"\n")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn regex_operand_expands_transaction_tx_value_without_changing_literals() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:35,phase:1,pass,nolog,setvar:TX.label=%{REQUEST_HEADERS:X-Label}\"\n",
        "SecRule REQUEST_HEADERS:X-Input \"@rx %{TX.label}\" \"id:36,phase:1,deny,status:436\"\n",
        "SecRule REQUEST_HEADERS:X-Input \"@rx apple\" \"id:37,phase:1,deny,status:437\"\n",
        "SecRule REQUEST_HEADERS:X-Input \"@rx pear\" \"id:38,phase:1,deny,status:438\"\n",
    )).unwrap();
    let apple_headers = [
        Header {
            name: b"X-Label",
            value: b"apple",
        },
        Header {
            name: b"X-Input",
            value: b"apple",
        },
    ];
    let mut apple = rules.transaction(Request::new("GET").with_headers(&apple_headers));
    assert_eq!(
        apple.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 436,
            rule_id: 36
        }
    );

    let pear_headers = [
        Header {
            name: b"X-Label",
            value: b"pear",
        },
        Header {
            name: b"X-Input",
            value: b"apple",
        },
    ];
    let mut pear = rules.transaction(Request::new("GET").with_headers(&pear_headers));
    // Dynamic pear does not match apple; the following literal control does.
    assert_eq!(
        pear.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 437,
            rule_id: 37
        }
    );
}

#[test]
fn regex_operand_with_absent_tx_macro_is_empty_at_runtime() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx %{TX.absent}\" \"id:39,phase:1,deny,status:439\"\n")
        .unwrap();
    // Empty TX expansion compiles as the empty regex, which matches GET.
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 439,
            rule_id: 39
        }
    );
    assert_eq!(tx.tx_get("absent").unwrap(), None);
}

#[test]
fn regex_selected_tx_macro_expands_operator_operand_in_public_api() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:22960,phase:1,pass,nolog,setvar:TX.restricted_headers=/name1/\"\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"id:22961,phase:1,deny,status:437,capture,setvar:TX.header_name_%{TX.0}=/%{TX.0}/,chain\"\n",
        "SecRule TX:/^HEADER_NAME_/ \"@within %{TX:/esTrictEd_headers/}\" \"setvar:TX.matched=1\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"name1",
        value: b"value1",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 437,
            rule_id: 22961
        }
    );

    // Official issue-2296 record #7 pairs an uppercase selector with the
    // ordinary case-insensitive member spelling; both paths must retain the
    // same TX candidate and deny status.
    let record_seven = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:22964,phase:1,pass,nolog,setvar:TX.restricted_headers=/name1/\"\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"id:22965,phase:1,deny,status:437,capture,setvar:TX.header_name_%{TX.0}=/%{TX.0}/,chain\"\n",
        "SecRule TX:/^HEADER_NAME_/ \"@within %{tx.restricted_headers}\" \"setvar:TX.matched=1,log\"\n",
    )).unwrap();
    let mut tx = record_seven.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 437,
            rule_id: 22965
        }
    );

    // Ordinary exact TX interpolation remains a benign nonmatching control.
    let control = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:22962,phase:1,pass,nolog,setvar:TX.restricted_headers=/other/\"\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"id:22963,phase:1,deny,status:438,capture,setvar:TX.header_name_%{TX.0}=/%{TX.0}/,chain\"\n",
        "SecRule TX:/^HEADER_NAME_/ \"@within %{tx.restricted_headers}\" \"setvar:TX.matched=1\"\n",
    )).unwrap();
    let mut tx = control.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn tx_regex_positive_negative_and_missing_values() {
    let positive = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:30,phase:1,pass,nolog,setvar:TX.x=hit\"\n",
            "SecRule TX:x \"@rx ^hit$\" \"id:31,phase:1,deny,status:431\"\n",
        ))
        .unwrap();
    let mut tx = positive.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 31
        }
    );

    let negative = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:32,phase:1,pass,nolog,setvar:TX.x=miss\"\n",
            "SecRule TX:x \"!@rx ^hit$\" \"id:33,phase:1,deny,status:432\"\n",
        ))
        .unwrap();
    let mut tx = negative.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 432,
            rule_id: 33
        }
    );

    let missing = Engine
        .load("SecRuleEngine On\nSecRule TX:missing \"!@rx ^hit$\" \"id:34,phase:1,deny,status:433\"\n")
        .unwrap();
    let mut tx = missing.transaction(Request::new("GET"));
    // A missing target cannot match even when its operator is negated. This
    // agrees with the local unmodified v3.0.17 probe recorded in TX-001.
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn malformed_expanded_regex_does_not_abort_phase_execution() {
    // Upstream treats a dynamically expanded invalid pattern as a rule
    // non-match and continues processing later rules in the phase.
    for operator in ["@rx", "@rxGlobal"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\n\
                 SecAction \"id:21,phase:1,pass,nolog,setvar:TX.pattern=[\"\n\
                 SecRule REQUEST_METHOD \"{operator} %{{TX.pattern}}\" \"id:22,phase:1,deny,nolog\"\n\
                 SecAction \"id:23,phase:1,pass,nolog,setvar:TX.after=yes\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("after").unwrap(), Some(&b"yes"[..]));
        let mut next = rules.transaction(Request::new("POST"));
        assert_eq!(next.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(next.tx_get("after").unwrap(), Some(&b"yes"[..]));
    }
}

#[test]
fn ordinary_regex_matches_and_captures_are_transaction_local() {
    for operator in ["@rx", "@rxGlobal"] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\n\
                 SecRule REQUEST_METHOD \"{operator} ^(pear|plum)$\" \"id:24,phase:1,deny,status:409,nolog,capture\"\n"
            ))
            .unwrap();
        for method in ["pear", "fig", "", "plum", "pear"] {
            let mut tx = rules.transaction(Request::new(method));
            let expected = if matches!(method, "pear" | "plum") {
                Outcome::Deny {
                    status: 409,
                    rule_id: 24,
                }
            } else {
                Outcome::Continue
            };
            assert_eq!(tx.process_request_headers().unwrap(), expected);
            let capture = matches!(method, "pear" | "plum").then_some(method.as_bytes());
            assert_eq!(tx.tx_get("0").unwrap(), capture);
            assert_eq!(tx.tx_get("1").unwrap(), capture);
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        }
    }
}

#[test]
fn included_rule_resolves_phrase_file_from_declaring_child_file() {
    use std::{fs, time::SystemTime};

    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("modsec-phrase-origin-{nonce}"));
    let child_dir = root.join("child");
    fs::create_dir_all(&child_dir).unwrap();
    fs::write(
        root.join("main.conf"),
        "SecRuleEngine On\nInclude child/rules.conf\n",
    )
    .unwrap();
    fs::write(root.join("phrases.txt"), "POST\n").unwrap();
    fs::write(child_dir.join("phrases.txt"), "GET\n").unwrap();
    fs::write(
        child_dir.join("rules.conf"),
        "SecRule REQUEST_METHOD \"@pmFromFile phrases.txt\" \"id:17701,phase:1,deny,status:403\"\n",
    )
    .unwrap();

    {
        let rules = Engine.load_file(root.join("main.conf")).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 17701,
            }
        );
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tx_regex_selects_keys_then_matches_their_byte_values() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9901,phase:1,pass,nolog,setvar:TX.plugin_allowed_methods_1=POST\"\n",
        "SecAction \"id:9902,phase:1,pass,nolog,setvar:TX.other=NOPE\"\n",
        "SecRule TX:/^plugin_allowed_methods_[0-9]+$/ \"@rx ^POST$\" \"id:9903,phase:1,deny,status:418\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9903
        }
    );
}

#[test]
fn tx_regex_negative_and_absent_values_are_distinct_and_invalid_selector_is_retained() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule TX:/^plugin_allowed_methods_[0-9]+$/ \"!@rx \\S\" \"id:9912,phase:1,deny,status:419\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("TX.plugin_allowed_methods_1", b"").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 9912
        }
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule TX:/[/ \"@rx x\" \"id:9920,phase:1,deny\"\n")
            .is_ok()
    );
}

#[test]
fn negated_pattern_selected_tx_regex_does_not_match_an_empty_selection() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9921,phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule TX:/^vegetable_[0-9]+$/ \"!@rx .\" \"id:9922,phase:1,deny,status:420\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn ctl_rule_remove_by_tag_is_ordered_transaction_local_and_preserves_ruleset() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule TX:control "@streq remove" "id:7001,phase:1,pass,ctl:ruleRemoveByTag=OWASP_CRS/CRS"
SecRule REQUEST_METHOD "@streq POST" "id:7002,phase:1,deny,status:403,tag:OWASP_CRS/CRS"
"#,
        )
        .unwrap();

    let mut controlled = rules.transaction(Request::new("POST"));
    controlled.tx_set("control", b"remove").unwrap();
    assert_eq!(
        controlled.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        controlled
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [7001]
    );

    // The control's TX condition is independent of the tagged rule's method
    // condition: a fresh POST would match rule 7002 absent the exclusion.
    let mut fresh = rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7002
        }
    );
    assert_eq!(fresh.messages()[0].rule_id, 7002);

    let mut nonmatching = rules.transaction(Request::new("POST"));
    nonmatching.tx_set("control", b"keep").unwrap();
    assert_eq!(
        nonmatching.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7002
        }
    );
}

#[test]
fn ctl_rule_remove_by_tag_rejects_malformed_and_unimplemented_controls() {
    for action in [
        "ctl",
        "ctl:ruleRemoveByTag",
        "ctl:ruleRemoveByTag=",
        "ctl:ruleRemoveByTag=bad?tag",
    ] {
        let source = format!("SecRuleEngine On\nSecAction \"id:7001,phase:1,pass,{action}\"\n");
        assert!(Engine.load(&source).is_err(), "accepted {action}");
    }
}

#[test]
fn ctl_rule_remove_by_id_is_ordered_and_transaction_local() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule TX:control \"@streq remove\" \"id:7000,phase:1,pass,ctl:ruleRemoveById=7001\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7001,phase:1,deny,status:403,msg:removed\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7002,phase:1,deny,status:404,msg:kept\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7004,phase:1,deny,status:405\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.tx_set("control", b"remove").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 404,
            rule_id: 7002
        }
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7000, 7002]
    );
    let mut fresh = rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7001
        }
    );
}

#[test]
fn secaction_ctl_rule_remove_by_id_runs_at_runtime() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:7010,phase:1,pass,nolog,ctl:ruleRemoveById=7011\"\n",
        "SecAction \"id:7015,phase:1,pass,nolog,ctl:ruleRemoveById=7013-7014\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7011,phase:1,deny,status:403,msg:removed\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7012,phase:1,deny,status:404,msg:kept\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7013,phase:1,deny,status:405,msg:range-start\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7014,phase:1,deny,status:406,msg:range-end\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 404,
            rule_id: 7012
        }
    );
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [7012]
    );
    let mut fresh = rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 404,
            rule_id: 7012
        }
    );
    assert_eq!(
        fresh
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [7012]
    );
}

#[test]
fn ctl_rule_remove_by_id_rejects_bad_ids() {
    for value in [
        "",
        "nope",
        "2-1",
        "-1",
        "1-",
        "1-2-3",
        "999999999999999999999",
        "8101 8103-8104",
        "8101 nope",
        "'8101 8103-8104'",
        "\"8101 8103-8104\"",
    ] {
        let source =
            format!("SecRuleEngine On\nSecAction \"id:7000,phase:1,ctl:ruleRemoveById={value}\"\n");
        assert!(Engine.load(&source).is_err(), "accepted {value:?}");
    }
}
#[test]
fn malformed_tx_regex_selector_is_accepted_but_not_silently_ignored() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule TX:/[/ \"@streq wanted\" \"id:9930,phase:1,deny,status:420\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut empty = rules.transaction(Request::new("GET"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);

    let with_candidate = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9931,phase:1,pass,nolog,setvar:TX.gate=wanted\"\n",
            "SecRule TX:/[/ \"@streq wanted\" \"id:9932,phase:1,deny,status:420\"\n",
        ))
        .unwrap();
    let mut tx = with_candidate.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::InvalidTxSelector(_))
    ));
}

#[test]
fn ip_match_from_file_is_loaded_relative_to_rule_source_and_snapshotted() {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "modsec-ip-list-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(dir.join("nested")).unwrap();
    fs::write(
        dir.join("nested/allow.txt"),
        "# docs range\n192.0.2.0/24\n\n",
    )
    .unwrap();
    fs::write(dir.join("nested/rules.conf"), concat!(
        "SecRuleEngine On\n",
        "SecRule REMOTE_ADDR \"@ipMatchFromFile allow.txt\" \"id:9901,phase:1,deny,status:403\"\n"
    )).unwrap();
    let rules = Engine.load_file(dir.join("nested/rules.conf")).unwrap();
    fs::remove_file(dir.join("nested/allow.txt")).unwrap();
    let mut hit = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.8"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9901
        }
    );
    let mut miss = rules.transaction(Request::new("GET").with_remote_addr(b"198.51.100.2"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    let missing = Engine.load_file(dir.join("nested/rules.conf"));
    assert!(missing.is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ip_match_file_official_alias_and_builtin_case_variants_dispatch() {
    use std::{
        fs,
        sync::atomic::{AtomicUsize, Ordering},
    };
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "modsec-ip-alias-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("labels.txt"), "192.0.2.7\n").unwrap();
    fs::write(
        dir.join("rules.conf"),
        concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@StReQ GET\" \"id:9911,phase:1,pass,nolog\"\n",
            "SecRule REMOTE_ADDR \"@iPmAtChF labels.txt\" \"id:9912,phase:1,deny,status:403\"\n"
        ),
    )
    .unwrap();
    let rules = Engine.load_file(dir.join("rules.conf")).unwrap();
    let mut hit = rules.transaction(Request::new("GET").with_remote_addr(b"192.0.2.7"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9912
        }
    );
    let mut miss = rules.transaction(Request::new("GET").with_remote_addr(b"198.51.100.8"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    fs::remove_file(dir.join("labels.txt")).unwrap();
    assert!(Engine.load_file(dir.join("rules.conf")).is_err());
    fs::write(dir.join("neighbor.conf"), "SecRuleEngine On\nSecRule REMOTE_ADDR \"@ipMatchFExtra labels.txt\" \"id:9913,phase:1,pass\"\n").unwrap();
    assert!(Engine.load_file(dir.join("neighbor.conf")).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tx_regex_ip_setvar_uses_shared_ip_collection_and_match_context() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9954,phase:1,initcol:ip=192.0.2.55,pass,nolog,setvar:TX.color_a=red,setvar:TX.color_b=red,setvar:TX.color_c=blue\"\n",
        "SecRule TX:/^color_/ \"@rx ^red$\" \"id:9955,phase:1,pass,nolog,setvar:IP.last=%{MATCHED_VAR_NAME}\"\n",
        "SecRule IP:last \"@streq TX:color_b\" \"id:9956,phase:1,deny,status:419\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 9956
        }
    );
    assert_eq!(
        rules
            .collections()
            .get(modsec::collections::Collection::Ip, "192.0.2.55:last")
            .unwrap(),
        Some(b"TX:color_b".to_vec())
    );
}

#[test]
fn tx_regex_setvar_runs_for_each_operator_matching_candidate_in_order() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9951,phase:1,pass,nolog,setvar:TX.color_a=red,setvar:TX.color_b=red,setvar:TX.color_c=blue,setvar:TX.fruit=pear\"\n",
        "SecRule TX:/^color_/ \"@rx ^red$\" \"id:9952,phase:1,pass,nolog,setvar:TX.last=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:last \"@streq TX:color_b\" \"id:9953,phase:1,deny,status:418\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9953
        }
    );
}
#[test]
fn length_transform_matches_decimal_byte_length_through_engine() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq 8\" \"id:240,phase:1,deny,t:length\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("TestCase"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 240
        }
    );
    let bad = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq x\" \"id:241,phase:1,deny,t:length,t:nope\"\n");
    assert!(bad.is_err());
}

#[test]
fn ctl_rule_remove_target_by_tag_excludes_scalar_only_in_transaction() {
    let rules = Engine.load(r#"SecRuleEngine On
SecRule TX:control "@streq remove" "id:7020,phase:1,pass,ctl:ruleRemoveTargetByTag=fruit-label;REQUEST_FILENAME"
SecRule REQUEST_FILENAME "@streq apple" "id:7021,phase:1,pass,log,msg:'targeted',tag:fruit-label"
SecRule REQUEST_METHOD "@streq POST" "id:7022,phase:1,pass,log,msg:'sibling'"
"#).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"POST", b"apple"));
    tx.tx_set("control", b"remove").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7020, 7022]
    );
    let mut fresh = rules.transaction(Request::with_uri(b"POST", b"apple"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert!(fresh.messages().iter().any(|m| m.rule_id == 7021));
}

#[test]
fn native_target_removal_rules_accept_quoted_apostrophe_targets() {
    let by_id = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_FILENAME "@unconditionalMatch" "id:9002100,phase:1,pass,ctl:ruleRemoveTargetById=1;ARGS:foo'bar"
SecRule ARGS "@contains attack" "id:1,phase:1,status:403,block,deny"
"#);
    assert!(by_id.is_ok(), "by-ID target selector rejected: {by_id:?}");
    let rules = by_id.unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/index.html?foo'bar=attack"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let by_tag = Engine.load(r#"SecRuleEngine On
SecRule REQUEST_FILENAME "@unconditionalMatch" "id:9002100,phase:1,pass,ctl:ruleRemoveTargetByTag=CRS;ARGS:foo'bar"
SecRule ARGS "@contains attack" "id:1,phase:1,status:403,block,deny,tag:'CRS'"
"#);
    assert!(
        by_tag.is_ok(),
        "by-tag target selector rejected: {by_tag:?}"
    );
    let rules = by_tag.unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/index.html?foo'bar=attack"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn ctl_remove_target_by_tag_miss_ordering_and_invalid_syntax() {
    // A non-matching control rule must not install a control. When two matching
    // controls target the same later rule, retaining the exclusion is idempotent.
    let missed = Engine.load(r#"SecRuleEngine On
SecRule TX:control "@streq remove" "id:7030,phase:1,pass,ctl:ruleRemoveTargetByTag=fruit-label;REQUEST_FILENAME"
SecRule REQUEST_FILENAME "@streq apple" "id:7031,phase:1,pass,log,msg:'targeted',tag:fruit-label"
"#).unwrap();
    let mut tx = missed.transaction(Request::with_uri(b"GET", b"apple"));
    tx.tx_set("control", b"keep").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().iter().any(|m| m.rule_id == 7031));

    let ordered = Engine.load(r#"SecRuleEngine On
SecRule TX:control "@streq remove" "id:7040,phase:1,pass,ctl:ruleRemoveTargetByTag=fruit-label;REQUEST_FILENAME"
SecRule TX:control "@streq remove" "id:7041,phase:1,pass,ctl:ruleRemoveTargetByTag=fruit-label;REQUEST_FILENAME"
SecRule REQUEST_FILENAME "@streq apple" "id:7042,phase:1,pass,log,msg:'targeted',tag:fruit-label"
"#).unwrap();
    let mut tx = ordered.transaction(Request::with_uri(b"GET", b"apple"));
    tx.tx_set("control", b"remove").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(!tx.messages().iter().any(|m| m.rule_id == 7042));

    for ctl in [
        "ruleRemoveTargetByTag=;",
        "ruleRemoveTargetByTag=fruit-label;",
        "ruleRemoveTargetByTag=fruit-label",
        "ruleRemoveTargetByTag=fruit-label|other;REQUEST_FILENAME",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule TX:control \"@streq x\" \"id:7050,phase:1,pass,ctl:{ctl}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted invalid ctl: {ctl}");
    }
}

#[test]
fn global_init_set_and_read_is_shared_across_transactions() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9960,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:9962,phase:1,pass,nolog,setvar:GLOBAL.color=red\"\n",
        "SecRule GLOBAL.color \"@streq red\" \"id:9961,phase:1,deny,status:418\"\n",
    )).unwrap();
    let mut first = rules.transaction(Request::new("POST"));
    assert_eq!(
        first.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9961
        }
    );
    let mut second = rules.transaction(Request::new("GET"));
    assert_eq!(
        second.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9961
        }
    );
}

#[derive(Debug, Clone)]
struct RuleEvents(std::sync::Arc<std::sync::Mutex<Vec<modsec::RuleEvent>>>);
impl modsec::Observer for RuleEvents {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_rule(&self, event: modsec::RuleEvent) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn observer_reports_actual_rule_miss_hit_and_deny_in_order() {
    let events = RuleEvents(Default::default());
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq pear\" \"id:8801,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:8802,phase:1,deny,status:419\"\n"
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("apple"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 8802
        }
    );
    assert_eq!(
        *events.0.lock().unwrap(),
        vec![
            modsec::RuleEvent {
                rule_id: 8801,
                matched: false,
                intervention: None
            },
            modsec::RuleEvent {
                rule_id: 8802,
                matched: true,
                intervention: Some(419)
            },
        ]
    );
}

#[derive(Debug, Clone, Default)]
struct RedirectEvents(std::sync::Arc<std::sync::Mutex<Vec<RedirectEventRecord>>>);
type RedirectEventRecord = (u64, u8, u64, u16, String);
impl modsec::Observer for RedirectEvents {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_redirect(&self, event: modsec::RedirectObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.status,
            event.path.to_owned(),
        ));
    }
}

#[test]
fn redirect_observation_identifies_source_rule_and_path() {
    let events = RedirectEvents(Default::default());
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:8803,phase:1,redirect:/fruit/pear,status:307\"\n").unwrap().with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers().unwrap(),
        Outcome::Redirect {
            status: 307,
            rule_id: 8803,
            ..
        }
    ));
    let events = events.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        (events[0].1, events[0].2, events[0].3, events[0].4.as_str()),
        (1, 8803, 307, "/fruit/pear")
    );
}

#[test]
fn observer_does_not_report_rule_whose_evaluation_errors() {
    let events = RuleEvents(Default::default());
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:9931,phase:1,pass,nolog\"\n",
            "SecAction \"id:9932,phase:1,pass,nolog,setvar:TX.gate=wanted\"\n",
            "SecRule TX:/[/ \"@streq wanted\" \"id:9933,phase:1,deny,status:420\"\n",
        ))
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::InvalidTxSelector(_))
    ));
    assert_eq!(
        *events.0.lock().unwrap(),
        vec![
            modsec::RuleEvent {
                rule_id: 9931,
                matched: true,
                intervention: None,
            },
            modsec::RuleEvent {
                rule_id: 9932,
                matched: true,
                intervention: None,
            },
        ]
    );
}
#[test]
fn rule_ids_above_u32_are_preserved_across_compile_and_observation() {
    let large = 7_730_636_769_u64;
    let rules = modsec::Engine
        .load(&format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{large},phase:1,deny,status:418,msg:'large'\"\n"
        ))
        .unwrap();
    let mut tx = rules.transaction(modsec::Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 418,
            rule_id: large
        }
    );
    assert_eq!(tx.messages()[0].rule_id, large);

    let distinct = modsec::Engine.load(&format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{large},phase:1,pass\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:52004,phase:1,pass\"\n"
    ));
    assert!(distinct.is_ok());
    let duplicate = modsec::Engine.load(&format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{large},phase:1,pass\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{large},phase:1,pass\"\n"
    ));
    assert!(duplicate.is_err());

    // Native removal selectors have a narrower projection than rule identity.
    let static_selector =
        modsec::Engine.load(&format!("SecRuleEngine On\nSecRuleRemoveById {large}\n"));
    assert!(static_selector.is_err());
    let runtime = modsec::Engine.load(&format!(
        "SecRuleEngine On\nSecAction \"id:10,phase:1,pass,ctl:ruleRemoveById={large}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{large},phase:1,deny,status:418\"\n"
    ));
    assert!(runtime.is_err());
}

#[test]
fn rule_id_width_boundaries_keep_full_identity_and_reject_overflow() {
    for id in [
        1_u64,
        52_004,
        i32::MAX as u64,
        i32::MAX as u64 + 1,
        u32::MAX as u64,
        u32::MAX as u64 + 1,
        7_730_636_769,
        u64::MAX,
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,deny,status:419\"\nSecRuleUpdateActionById {id} \"msg:'updated'\"\n"
        );
        let rules = modsec::Engine
            .load(&source)
            .unwrap_or_else(|error| panic!("{id}: {error}"));
        let mut tx = rules.transaction(modsec::Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Deny {
                status: 419,
                rule_id: id
            }
        );
        assert_eq!(tx.messages()[0].rule_id, id);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("updated"));
    }
    for invalid in ["0", "18446744073709551616", "-1", "abc", ""] {
        let rule = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{invalid},phase:1,pass\"\n"
        );
        assert!(
            modsec::Engine.load(&rule).is_err(),
            "accepted malformed id {invalid:?}"
        );
    }
    let static_max = modsec::Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleRemoveById 2147483647\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:2147483647,phase:1,deny,status:419\"\n",
        ))
        .unwrap();
    assert_eq!(
        static_max
            .transaction(modsec::Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        modsec::Outcome::Continue
    );
    assert!(
        modsec::Engine
            .load("SecRuleEngine On\nSecRuleRemoveById 2147483648\n")
            .is_err()
    );
}

#[path = "grouped_sources/form_composition_trial.rs"]
mod form_composition_trial;

#[path = "phase1/verify_cc.rs"]
mod verify_cc;

#[path = "phase1/base64_nul.rs"]
mod base64_nul;

mod ctl_token_admission {
    use super::*;

    fn source(control: &str, action: bool) -> String {
        let controller = if action {
            format!("SecAction \"id:701,phase:1,pass,nolog,ctl:{control}\"")
        } else {
            format!(
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:701,phase:1,pass,nolog,ctl:{control}\""
            )
        };
        format!(
            r#"SecRuleEngine On
{controller}
SecRule REQUEST_METHOD "@streq POST" "id:702,phase:1,pass,log,msg:fruit,tag:fruit,setvar:TX.seen=1"
SecRule TX:seen "@streq 1" "id:703,phase:1,pass,log,msg:effect"
SecRule REQUEST_METHOD "@streq POST" "id:704,phase:1,pass,log,msg:sibling"
"#
        )
    }

    #[test]
    fn tag_fields_and_spelling_have_ordinary_effects() {
        for action in [false, true] {
            for (control, removed) in [
                ("ruleRemoveTargetByTag=fruit;REQUEST_METHOD", true),
                ("RuLeReMoVeTaRgEtByTaG=fruit;REQUEST_METHOD", true),
                ("ruleRemoveTargetByTag=fruit;REQUEST_METHOD;unused", true),
                ("ruleRemoveTargetByTag=fruit;REQUEST_METHOD;", true),
                ("ruleRemoveTargetByTag=;REQUEST_METHOD", false),
                ("ruleRemoveTargetByTag=fruit;;unused", false),
                ("ruleRemoveTargetByTag=fruit;;", false),
            ] {
                let rules = Engine.load(&source(control, action)).unwrap();
                for method in ["GET", "POST", "GET"] {
                    let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/fruit"));
                    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                    let ids = tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>();
                    let expected: &[u64] = if method != "POST" {
                        &[]
                    } else if removed {
                        &[704]
                    } else {
                        &[702, 703, 704]
                    };
                    assert_eq!(ids, expected, "{control}, action={action}, method={method}");
                }
            }
        }
    }

    #[test]
    fn missing_tag_fields_and_invalid_alphabet_are_load_errors() {
        for action in [false, true] {
            for control in [
                "ruleRemoveTargetByTag=fruit;",
                "ruleRemoveTargetByTag=fruit",
                "ruleRemoveTargetByTag=;",
                "ruleRemoveTargetByTag=",
                "ruleRemoveTargetByTag=fruit;REQUEST_METHOD;unused|other",
            ] {
                assert!(Engine.load(&source(control, action)).is_err(), "{control}");
            }
        }
    }
}
#[path = "phase1/ctl_targets.rs"]
mod ctl_targets;
#[path = "phase1/env_native_callers.rs"]
mod env_native_callers;

#[test]
fn explicit_environment_values_are_used_without_process_environment() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:302702,phase:1,pass,nolog,setvar:TX.copy=%{ENV.SAFE_SYNTHETIC}\"\n",
            "SecRule TX:copy \"@streq orchard\" \"id:302703,phase:1,pass,nolog\"\n",
            "SecRule ENV:SAFE_SYNTHETIC \"@streq orchard\" \"id:302701,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let environment = [(b"SAFE_SYNTHETIC".as_slice(), b"orchard".as_slice())];
    let request = Request::with_uri(b"GET", b"/").with_environment(&environment);
    let mut named = rules.transaction(request);
    assert_eq!(
        named.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 302701
        }
    );

    let mut absent = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    let other = [(b"SAFE_SYNTHETIC".as_slice(), b"different".as_slice())];
    let mut isolated = rules.transaction(Request::with_uri(b"GET", b"/").with_environment(&other));
    assert_eq!(
        isolated.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let case_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule ENV:safe_synthetic \"@streq orchard\" \"id:302704,phase:1,deny,status:412\"\n",
        ))
        .unwrap();
    let mut case_probe =
        case_rules.transaction(Request::with_uri(b"GET", b"/").with_environment(&environment));
    #[cfg(windows)]
    assert_eq!(
        case_probe.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 412,
            rule_id: 302704
        }
    );
    #[cfg(not(windows))]
    assert_eq!(
        case_probe.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[path = "phase1/setenv_prototype.rs"]
mod setenv_prototype;

#[test]
fn issue_2296_case_10_excludes_matching_tx_key_from_union() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"phase:1,setvar:'tx.a=10'\"\n",
            "SecRule TX|!TX:/a/ \"10\" \"id:229610,deny,status:500\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}
