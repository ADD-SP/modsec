use modsec::{Engine, Header, Request};

#[test]
fn updated_tx_assignment_runs_after_original_and_is_visible_later_only_on_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:99970,phase:1,pass,log,msg:'value=%{TX.fruit}',setvar:TX.fruit=pear\"\n",
        "SecRuleUpdateActionById 99970 \"setvar:TX.fruit=apple\"\n",
        "SecRule TX.fruit \"@streq apple\" \"id:99971,phase:1,pass,log,msg:'later=%{TX.fruit}'\"\n",
    )).unwrap();
    for (method, expected_messages, expected_value) in [
        (
            "POST",
            vec![(99970, "value=apple"), (99971, "later=apple")],
            Some(&b"apple"[..]),
        ),
        ("GET", vec![], None),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref().unwrap_or("")))
                .collect::<Vec<_>>(),
            expected_messages
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), expected_value);
    }
    let fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.tx_get("fruit").unwrap(), None);
}

#[test]
fn repeated_tx_action_updates_are_ordered_and_invalid_operands_rejected() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99972,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRuleUpdateActionById 99972 \"setvar:TX.fruit=apple\"\n",
        "SecRuleUpdateActionById 99972 \"setvar:TX.fruit=plum\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
    for update in [
        "setvar:TX.fruit=",
        "setvar:TX.fruit=apple=pear",
        "setvar:ARGS.x=pear",
    ] {
        let source = format!("SecRuleEngine On\nSecRuleUpdateActionById 99972 \"{update}\"\n");
        assert!(Engine.load(&source).is_err(), "accepted {update}");
    }
    let absent = Engine
        .load("SecRuleEngine On\nSecRuleUpdateActionById 99973 \"setvar:TX.fruit=apple\"\n")
        .unwrap();
    let mut tx = absent.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), None);
}

#[test]
fn empty_tx_assignment_continues_without_creating_a_member() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99900,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecAction \"id:99901,phase:1,pass,log,msg:'before'\"\n",
            "SecAction \"id:99902,phase:1,pass,log,msg:'empty',setvar:TX.=apple\"\n",
            "SecAction \"id:99903,phase:1,pass,log,msg:'after'\"\n",
            "SecRule &TX:fruit \"@eq 1\" \"id:99904,phase:1,pass,log,msg:'no-member'\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:99905,phase:1,pass,log,msg:'not-stored'\"\n",
        ))
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [99901, 99902, 99903, 99904, 99905]
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
        assert!(matches!(
            tx.tx_get(""),
            Err(modsec::state::StateError::InvalidName(_))
        ));
        assert!(matches!(
            tx.tx_get("TX."),
            Err(modsec::state::StateError::InvalidName(_))
        ));
    }
}

#[test]
fn conditional_empty_tx_assignment_miss_hit_and_nonempty_control() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99910,phase:1,pass,nolog,setvar:TX.seed=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:99911,phase:1,pass,log,msg:'conditional-empty',setvar:TX.=apple\"\n",
            "SecAction \"id:99912,phase:1,pass,log,msg:'following'\"\n",
            "SecRule &TX:seed \"@eq 1\" \"id:99913,phase:1,pass,log,msg:'count-one'\"\n",
            "SecRule TX:seed \"@streq pear\" \"id:99914,phase:1,pass,log,msg:'seed-readback'\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:99915,phase:1,pass,log,msg:'fruit-readback'\"\n",
        ))
        .unwrap();

    for (method, expected) in [
        ("GET", [99912, 99913, 99914].as_slice()),
        ("POST", [99911, 99912, 99913, 99914].as_slice()),
    ] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(tx.tx_get("seed").unwrap(), Some(b"pear".as_slice()));
        assert_eq!(tx.tx_get("fruit").unwrap(), None);
    }

    let nonempty = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:99920,phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule &TX:fruit \"@eq 1\" \"id:99921,phase:1,pass,log,msg:'count-one'\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:99922,phase:1,pass,log,msg:'fruit-readback'\"\n",
        ))
        .unwrap();
    let mut tx = nonempty.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [99921, 99922]
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"apple".as_slice()));
}

#[test]
fn matching_collection_rule_empty_tx_assignment_is_a_noop() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:Fruit \"@streq pear\" \"id:99930,phase:1,pass,log,msg:'header-match',setvar:TX.=apple\"\n",
            "SecAction \"id:99931,phase:1,pass,log,msg:'following'\"\n",
            "SecRule &TX:fruit \"@eq 0\" \"id:99932,phase:1,pass,log,msg:'fruit-count-zero'\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:99933,phase:1,pass,log,msg:'unexpected-fruit'\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [99930, 99931, 99932]
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), None);
}

#[test]
fn chained_member_empty_tx_assignment_is_a_noop() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:99940,phase:1,pass,log,msg:'chain-start',chain\"\n",
            "SecRule REQUEST_URI \"@streq /fruit\" \"setvar:TX.=apple\"\n",
            "SecAction \"id:99941,phase:1,pass,log,msg:'following'\"\n",
            "SecRule &TX:fruit \"@eq 0\" \"id:99942,phase:1,pass,log,msg:'fruit-count-zero'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [99940, 99941, 99942]
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), None);
}

#[test]
fn log_controls_on_action_updates_do_not_change_secaction_event_retention() {
    for (id, declared_action, update_action, has_event) in [
        (42390, "log", "nolog", true),
        (42391, "log", "log", true),
        (42392, "nolog", "log", false),
        (42393, "nolog", "nolog", false),
    ] {
        for directive_first in [true, false] {
            let update = format!(
                "SecRuleUpdateActionById {id} \"msg:'fruit-event',logdata:'pear-data',{update_action}\"\n"
            );
            let action = format!(
                "SecAction \"id:{id},phase:1,pass,{declared_action},logdata:'declared-data'\"\n"
            );
            let source = if directive_first {
                format!("SecRuleEngine On\n{update}{action}")
            } else {
                format!("SecRuleEngine On\n{action}{update}")
            };
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            tx.process_request_headers().unwrap();
            let event = tx.messages().iter().find(|message| message.rule_id == id);
            assert_eq!(
                event.is_some(),
                has_event,
                "rule {id}, first={directive_first}"
            );
            if let Some(event) = event {
                assert_eq!(event.message.as_deref(), Some("fruit-event"));
                assert_eq!(event.logdata.as_deref(), Some("declared-data"));
            }
        }
    }
}

#[test]
fn log_controls_with_arguments_are_rejected_as_typed_load_errors() {
    for action in ["log:fruit", "nolog:fruit"] {
        let source = format!(
            "SecRuleUpdateActionById 42394 \"{action}\"\nSecAction \"id:42394,phase:1,pass,log\"\n"
        );
        assert!(matches!(
            Engine.load(&source),
            Err(modsec::LoadError { .. })
        ));
    }
}

#[test]
fn log_controls_still_apply_to_sec_rule_targets_in_either_order() {
    for (id, declared, updated, retained) in [
        (42395, "log", "nolog", true),
        (42396, "nolog", "log", false),
    ] {
        for directive_first in [true, false] {
            let update = format!("SecRuleUpdateActionById {id} \"{updated}\"\n");
            let rule = format!(
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,{declared},msg:'sec-rule'\"\n"
            );
            let source = if directive_first {
                format!("SecRuleEngine On\n{update}{rule}")
            } else {
                format!("SecRuleEngine On\n{rule}{update}")
            };
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages().iter().any(|message| message.rule_id == id),
                retained,
                "rule {id}, first={directive_first}"
            );
        }
    }
}

#[test]
fn log_and_logdata_updates_apply_when_the_target_uses_defaults() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42399 \"msg:'fruit-event',logdata:'pear-data',log\"\n",
            "SecAction \"id:42399,phase:1,pass\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let event = tx
        .messages()
        .iter()
        .find(|message| message.rule_id == 42399);
    assert_eq!(
        event.and_then(|message| message.message.as_deref()),
        Some("fruit-event")
    );
    assert_eq!(
        event.and_then(|message| message.logdata.as_deref()),
        Some("pear-data")
    );

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42402 \"logdata:'pear-update',nolog\"\n",
            "SecAction \"id:42402,phase:1,pass,log,msg:'fruit-rule'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let event = tx
        .messages()
        .iter()
        .find(|message| message.rule_id == 42402);
    assert_eq!(
        event.and_then(|message| message.message.as_deref()),
        Some("fruit-rule")
    );
    assert_eq!(
        event.and_then(|message| message.logdata.as_deref()),
        Some("pear-update")
    );

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42400 \"msg:'fruit-event',nolog\"\n",
            "SecAction \"id:42400,phase:1,pass\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().all(|message| message.rule_id != 42400));

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42401 \"nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42401,phase:1,pass,msg:'fruit-rule'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().iter().all(|message| message.rule_id != 42401));
}

#[test]
fn secaction_log_updates_override_inherited_phase_default_in_update_order() {
    for (id, updates, expected) in [
        (42410, ["log", "nolog"], false),
        (42411, ["nolog", "log"], true),
    ] {
        for update_first in [true, false] {
            let update_text = updates
                .iter()
                .map(|action| format!("SecRuleUpdateActionById {id} \"{action}\"\n"))
                .collect::<String>();
            let declaration = format!("SecAction \"id:{id},phase:1,pass,msg:'fruit'\"\n");
            let source = if update_first {
                format!(
                    "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,nolog\"\n{update_text}{declaration}"
                )
            } else {
                format!(
                    "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,nolog\"\n{declaration}{update_text}"
                )
            };
            let rules = Engine.load(&source).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages().iter().any(|message| message.rule_id == id),
                expected,
                "rule {id}, update_first={update_first}"
            );
        }
    }
}

#[test]
fn repeated_action_update_directives_preserve_sec_rule_declared_logging() {
    for (id, declared_log, update_action, retained) in [
        (42397, "log", "nolog", true),
        (42398, "nolog", "log", false),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,{declared_log}\"\nSecRuleUpdateActionById {id} \"msg:'fruit-first',{update_action}\"\nSecRuleUpdateActionById {id} \"msg:'fruit-last',{update_action}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let event = tx.messages().iter().find(|message| message.rule_id == id);
        assert_eq!(event.is_some(), retained);
        if let Some(event) = event {
            assert_eq!(event.message.as_deref(), Some("fruit-last"));
        }
    }
}

#[test]
fn message_update_applies_in_declaration_order_and_only_when_original_is_absent() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42301,phase:1,pass\"\n",
            "SecRuleUpdateActionById 42301 \"msg:'cherry'\"\n",
            "SecRuleUpdateActionById 42301 \"msg:'date'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42302,phase:1,pass,msg:'banana'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| (m.rule_id, m.message.as_deref()))
            .collect::<Vec<_>>(),
        [(42301, Some("date")), (42302, Some("banana"))]
    );
}

#[test]
fn declared_message_takes_precedence_over_updated_message_on_combined_head() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:42300,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42301,phase:1,pass,log,msg:'declared-%{TX.fruit}'\"\n",
            "SecRuleUpdateActionById 42301 \"msg:'updated-%{TX.fruit}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 42301);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("declared-pear"));
}

#[test]

fn secaction_message_update_creates_logged_event_without_changing_rule_readback() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42430 \"msg:'fruit-%{REQUEST_METHOD}'\"\n",
            "SecAction \"id:42430,phase:1,pass,log,setvar:TX.copy=%{RULE:msg}\"\n",
            "SecRule &TX:copy \"@eq 1\" \"id:42431,phase:1,pass,log,msg:'copy-present',logdata:'[%{TX.copy}]'\"\n",
            "SecRule TX:copy \"@rx ^$\" \"id:42432,phase:1,pass,log,msg:'copy-empty'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("HEAD"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("copy").unwrap(), Some(b"".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| (
                message.rule_id,
                message.message.as_deref(),
                message.logdata.as_deref()
            ))
            .collect::<Vec<_>>(),
        [
            (42430, Some("fruit-HEAD"), None),
            (42431, Some("copy-present"), Some("[]")),
            (42432, Some("copy-empty"), None),
        ]
    );
}

#[test]
fn explicit_message_wins_and_unmatched_update_is_ineffective() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42301 \"msg:'cherry'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42301,phase:1,pass,msg:'apple'\"\n",
            "SecRuleUpdateActionById 42399 \"msg:'date'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("apple"));
}

#[test]
fn malformed_or_unsupported_update_is_rejected() {
    for input in [
        "SecRuleUpdateActionById nope \"msg:'x'\"",
        "SecRuleUpdateActionById 42301 \"unknown:'x'\"",
        "SecRuleUpdateActionById 42301 \"\"",
        "SecRuleUpdateActionById 42301 \"severity:purple\"",
    ] {
        assert!(Engine.load(input).is_err(), "accepted {input}");
    }
}

#[test]
fn bare_message_and_tag_updates_are_admitted_and_observable() {
    // Native v3.0.17 consumes a terminal physical record ending as part of
    // the unquoted action value; the byte must not be silently trimmed.
    for (update, ending, expected_msg, expected_tags) in [
        ("msg:fruit-message", "\n", Some("fruit-message\n"), vec![]),
        ("tag:fruit-tag", "\r\n", None, vec!["fruit-tag\r\n"]),
        ("msg:fruit-message", "", Some("fruit-message"), vec![]),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:42380,phase:1,pass,log\"\nSecRuleUpdateActionById 42380 {update}{ending}"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages()[0].message.as_deref(), expected_msg);
        assert_eq!(tx.messages()[0].tags, expected_tags);
    }
}

#[test]
fn bare_metadata_update_followed_by_declaration_is_rejected() {
    for ending in ["\n", "\r\n"] {
        let source = format!(
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42381,phase:1,pass,log\"{ending}SecRuleUpdateActionById 42381 msg:fruit{ending}SecRule REQUEST_METHOD \"@streq GET\" \"id:42382,phase:1,pass,log,msg:'quoted-control'\"{ending}"
        );
        assert!(Engine.load(&source).is_err(), "accepted {source:?}");
    }
}

#[test]
fn repeated_bare_metadata_updates_preserve_native_single_operand_bytes() {
    for (source, ending, kind) in [
        (
            include_str!("../../../../verification/t1533/fixtures/bare-repeated-msg-lf.conf"),
            "\n",
            "msg",
        ),
        (
            include_str!("../../../../verification/t1533/fixtures/bare-repeated-msg-crlf.conf"),
            "\r\n",
            "msg",
        ),
        (
            include_str!("../../../../verification/t1533/fixtures/bare-repeated-msg-noeol.conf"),
            "",
            "msg",
        ),
        (
            include_str!("../../../../verification/t1533/fixtures/bare-repeated-tag-lf.conf"),
            "\n",
            "tag",
        ),
        (
            include_str!("../../../../verification/t1533/fixtures/bare-repeated-tag-crlf.conf"),
            "\r\n",
            "tag",
        ),
        (
            include_str!("../../../../verification/t1533/fixtures/bare-repeated-tag-noeol.conf"),
            "",
            "tag",
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        let literal = format!("SecRuleUpdateActionById 42380 {kind}:cherry{ending}");
        let separator = if ending == "\r\n" { "\r\n" } else { "\n" };
        if kind == "msg" {
            assert_eq!(
                tx.messages()[0].message.as_deref(),
                Some(format!("apple{separator}{literal}").as_str())
            );
        } else {
            assert_eq!(
                tx.messages()[0].tags,
                [format!("apple{separator}{literal}")]
            );
        }
    }
}

#[test]
fn continued_bare_update_uses_the_terminal_physical_record_boundary() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:42383,phase:1,pass,log\"\n",
        "SecRuleUpdateActionById 42383 \\\n",
        "  msg:fruit\r\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit\r\n"));
}

#[test]
fn quoted_controls_keep_physical_statement_boundaries() {
    for ending in ["\n", "\r\n"] {
        let source = format!(
            "SecRuleEngine On{ending}SecRule REQUEST_METHOD \"@streq GET\" \"id:42384,phase:1,pass,log\"{ending}SecRuleUpdateActionById 42384 \"msg:'fruit-message'\"{ending}SecRuleUpdateActionById 42384 \"tag:'fruit-tag'\"{ending}SecRule REQUEST_METHOD \"@streq GET\" \"id:42385,phase:1,pass,log,msg:'control'\"{ending}"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit-message"));
        assert_eq!(tx.messages()[0].tags, ["fruit-tag"]);
        assert_eq!(tx.messages()[1].message.as_deref(), Some("control"));
    }
}

#[test]
fn bare_metadata_update_line_endings_missing_and_unmatched_targets() {
    for (ending, final_newline) in [("\n", true), ("\r\n", true), ("\n", false)] {
        let mut source = [
            "SecRuleEngine On",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42382,phase:1,pass,log\"",
            "SecRuleUpdateActionById 42382 msg:fruit",
        ]
        .join(ending);
        if final_newline {
            source.push_str(ending);
        }
        let rules = Engine.load(&source).unwrap();
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::new("GET"));
            tx.process_request_headers().unwrap();
            assert_eq!(
                tx.messages()[0].message.as_deref(),
                Some(if final_newline {
                    if ending == "\r\n" {
                        "fruit\r\n"
                    } else {
                        "fruit\n"
                    }
                } else {
                    "fruit"
                })
            );
        }
    }
    for ending in ["\n", "\r\n"] {
        let source = format!("SecRuleUpdateActionById 99999 tag:absent{ending}");
        assert!(Engine.load(&source).is_ok());
    }
    for missing in [
        "SecRuleUpdateActionById 42382",
        "SecRuleUpdateActionById 42382 ",
    ] {
        assert!(Engine.load(missing).is_err(), "accepted {missing:?}");
    }
}

#[test]
fn tag_updates_append_after_declared_and_inherited_tags_and_expand_per_event() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,tag:'inherited-%{REQUEST_METHOD}'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:42370,phase:1,pass,msg:'event',tag:'declared',tag:'dup'\"\n",
        "SecRuleUpdateActionById 42370 \"tag:'added-%{REQUEST_METHOD}',tag:'dup'\"\n",
        "SecRuleUpdateActionById 42370 \"tag:'last'\"\n",
    )).unwrap();
    for method in ["GET", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()[0].tags,
            [
                format!("inherited-{method}"),
                "declared".into(),
                "dup".into(),
                format!("added-{method}"),
                "dup".into(),
                "last".into(),
            ]
        );
    }
}

#[test]
fn tag_update_is_a_noop_for_missing_id_and_rejects_empty_or_missing_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42371,phase:1,pass,msg:'event'\"\n",
            "SecRuleUpdateActionById 99999 \"tag:'unused'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages()[0].tags.is_empty());

    for update in ["tag:''", "tag"] {
        let source = format!(
            "SecRuleEngine On\nSecRuleUpdateActionById 42371 \"{update}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:42371,phase:1,pass\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {update}");
    }
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateActionById 99998 \"tag:''\"\n")
            .is_err()
    );
}

#[test]
fn updated_tags_expand_after_rule_actions_and_nolog_hides_the_record() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:42372,phase:1,pass,log,msg:'event',setvar:tx.label=pear,tag:'declared-%{TX.label}'\"\n",
        "SecRuleUpdateActionById 42372 \"tag:'updated-%{TX.label}'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:42373,phase:1,pass,nolog,tag:'hidden'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].tags, ["declared-pear", "updated-pear"]);

    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert!(tx.messages().is_empty());
}

#[test]
fn explicit_severity_wins_updates_while_message_and_other_metadata_are_preserved() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42310,phase:1,pass,msg:'apple',tag:'orchard',severity:4\"\n",
            "SecRuleUpdateActionById 42310 \"severity:WARNING\"\n",
            "SecRuleUpdateActionById 42310 \"severity:4\"\n",
            "SecRuleUpdateActionById 42310 \"severity:CRITICAL\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42313,phase:1,pass,msg:'pear',severity:4\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 2);
    let message = &tx.messages()[0];
    assert_eq!(message.rule_id, 42310);
    assert_eq!(message.message.as_deref(), Some("apple"));
    // Native v3.0.17 keeps explicitly declared severity authoritative for
    // updates placed either before or after the rule.
    assert_eq!(message.severity, Some(modsec::Severity::Numeric(4)));
    assert_eq!(message.tags, ["orchard"]);
    assert_eq!(tx.messages()[1].message.as_deref(), Some("pear"));
    assert_eq!(
        tx.messages()[1].severity,
        Some(modsec::Severity::Numeric(4))
    );
}

#[test]
fn updates_still_apply_when_the_rule_omits_severity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42312,phase:1,pass,msg:'apple',tag:'orchard'\"\n",
            "SecRuleUpdateActionById 42312 \"severity:WARNING\"\n",
            "SecRuleUpdateActionById 42312 \"severity:CRITICAL\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    let message = &tx.messages()[0];
    assert_eq!(message.message.as_deref(), Some("apple"));
    assert_eq!(message.severity, Some(modsec::Severity::Critical));
    assert_eq!(message.tags, ["orchard"]);
}

#[test]
fn severity_update_without_message_preserves_original_message_and_missing_id_is_noop() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42311 \"severity:4\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42311,phase:1,pass,msg:'apple',tag:'fruit'\"\n",
            "SecRuleUpdateActionById 42399 \"severity:CRITICAL\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    let message = &tx.messages()[0];
    assert_eq!(message.rule_id, 42311);
    assert_eq!(message.message.as_deref(), Some("apple"));
    assert_eq!(message.severity, Some(modsec::Severity::Numeric(4)));
    assert_eq!(message.tags, ["fruit"]);
}

#[test]
fn transformation_updates_change_operator_input_and_compose_in_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:42320,phase:1,pass,t:lowercase\"\n",
            "SecRuleUpdateActionById 42320 \"t:uppercase\"\n",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:42321,phase:1,pass\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [42320, 42321]
    );
}

#[test]
fn transformation_update_none_resets_only_prior_update_transformations() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:42322,phase:1,pass,t:uppercase\"\n",
            "SecRuleUpdateActionById 42322 \"t:lowercase\"\n",
            "SecRuleUpdateActionById 42322 \"t:none\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [42322]
    );
}

#[test]
fn transformation_update_before_rule_is_applied() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42324 \"t:uppercase\"\n",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:42324,phase:1,pass\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [42324]
    );
}

#[test]
fn unknown_transformation_update_is_rejected() {
    let error = Engine
        .load("SecRuleUpdateActionById 42323 \"t:unregistered_fruit\"\n")
        .unwrap_err();
    assert!(error.to_string().contains("unsupported transformation"));
}

#[test]
fn transformations_compose_default_then_original_then_repeated_updates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,t:uppercase\"\n",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:42325,phase:1,pass,t:lowercase,msg:'fruit'\"\n",
            "SecRuleUpdateActionById 42325 \"t:uppercase\"\n",
            "SecRuleUpdateActionById 42325 \"t:lowercase,t:uppercase\"\n",
            "SecRule REQUEST_METHOD \"@streq aPpLe\" \"id:42326,phase:1,pass,t:none,msg:'original label'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("aPpLe"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()
            .iter()
            .map(|m| (m.rule_id, m.message.as_deref()))
            .collect::<Vec<_>>(),
        [(42325, Some("fruit")), (42326, Some("original label"))]
    );
}

#[test]
fn transformation_update_none_resets_update_layer_and_keeps_rule_transform() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,t:uppercase\"\n",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:42327,phase:1,pass,t:lowercase\"\n",
            "SecRuleUpdateActionById 42327 \"t:none\"\n",
            "SecRule REQUEST_METHOD \"@streq aPpLe\" \"id:42328,phase:1,pass,t:none\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("aPpLe"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [42327, 42328]
    );
    assert_eq!(tx.messages()[0].message.as_deref(), None);
}

#[test]
fn missing_id_transformation_update_is_a_noop() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42399 \"t:uppercase\"\n",
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:42329,phase:1,pass,msg:'apple'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("apple"));
}

#[test]
fn transformed_match_is_retained_and_its_label_is_consumable_downstream() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:42330,phase:1,pass,t:lowercase,msg:'matched %{MATCHED_VAR}',setvar:TX.fruit=%{MATCHED_VAR}\"\n",
            "SecRuleUpdateActionById 42330 \"t:uppercase\"\n",
            "SecRule TX:fruit \"@streq APPLE\" \"id:42331,phase:1,pass,msg:'downstream fruit'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 42330);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("matched APPLE"));
    assert_eq!(tx.messages()[1].rule_id, 42331);
    assert_eq!(
        tx.messages()[1].message.as_deref(),
        Some("downstream fruit")
    );
}

#[test]
fn measured_omitted_update_has_event_data_but_rule_logdata_readback_is_present_empty() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-split-first-last.conf"
        ))
        .unwrap();

    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages()[0].rule_id, 42400);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some(format!("last={method}").as_str())
        );
        assert_eq!(tx.tx_get("captured").unwrap(), Some(b"".as_slice()));
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [42400, 42402, 42403, 42407, 42408]
        );
        assert_eq!(
            tx.tx_get("adjacent").unwrap(),
            Some(format!("adjacent={method}").as_bytes())
        );
        assert_eq!(
            tx.messages()[4].logdata.as_deref(),
            Some(format!("read=adjacent={method}").as_str())
        );
    }

    let mut unmatched = rules.transaction(Request::new("PUT"));
    unmatched.process_request_headers().unwrap();
    assert_eq!(
        unmatched
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [42401, 42407, 42408]
    );
    assert_eq!(unmatched.tx_get("captured").unwrap(), None);

    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("captured").unwrap(), Some(b"".as_slice()));
}

#[test]
fn measured_logdata_update_order_and_target_controls_match_native_fixtures() {
    let fixtures = [
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-pre-first-last.conf"
            ),
            Some("last=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-pre-last-first.conf"
            ),
            Some("first=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-post-first-last.conf"
            ),
            Some("last=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-post-last-first.conf"
            ),
            Some("first=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-split-last-first.conf"
            ),
            Some("first=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/declared-pre-first-last.conf"
            ),
            Some("declared=GET"),
            Some(b"declared=GET".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/declared-split-last-first.conf"
            ),
            Some("declared=GET"),
            Some(b"declared=GET".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/missing-update-target.conf"
            ),
            None,
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/absent-target.conf"
            ),
            None,
            None,
        ),
        (
            include_str!(
                "../../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/unmatched-target.conf"
            ),
            None,
            None,
        ),
    ];

    for (source, expected_event, expected_capture) in fixtures {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()
                .iter()
                .find(|message| message.rule_id == 42400)
                .and_then(|message| message.logdata.as_deref()),
            expected_event
        );
        assert_eq!(tx.tx_get("captured").unwrap(), expected_capture);
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|message| matches!(message.rule_id, 42401..=42406))
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            match (expected_event, expected_capture) {
                (None, None) => vec![42401],
                (Some("declared=GET"), _) => vec![42402, 42406],
                (Some(""), _) => vec![42402, 42403],
                (Some(_), _) | (None, Some(_)) => vec![42402, 42403],
            }
        );
        assert_eq!(
            tx.messages()
                .iter()
                .filter(|message| matches!(message.rule_id, 42407..=42408))
                .map(|message| message.rule_id)
                .collect::<Vec<_>>(),
            [42407, 42408]
        );
    }
}

#[test]
fn updated_runtime_message_does_not_become_rule_msg_metadata() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/UPDATE-MSG-001.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("HEAD"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("note").unwrap(), Some(b"".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| (
                message.rule_id,
                message.message.as_deref(),
                message.logdata.as_deref()
            ))
            .collect::<Vec<_>>(),
        [
            (86700, Some("guava-message=HEAD"), None),
            (86701, Some("note-present"), Some("note=[]")),
            (86702, Some("note-empty"), None),
        ]
    );
}

#[test]
fn nolog_updated_message_is_not_an_event_but_rule_readback_is_still_empty() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/UPDATE-MSG-001-nolog.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("HEAD"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("note").unwrap(), Some(b"".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| (message.rule_id, message.message.as_deref()))
            .collect::<Vec<_>>(),
        [(86701, Some("note-present")), (86702, Some("note-empty"))]
    );
}

#[test]
fn omitted_log_uses_default_logging_and_default_nolog_suppresses_update_event() {
    for (source, expected) in [
        (
            include_str!("../../../../verification/gaps/UPDATE-MSG-001-default.conf"),
            vec![
                (86700, Some("guava-message=HEAD")),
                (86701, Some("note-present")),
                (86702, Some("note-empty")),
            ],
        ),
        (
            include_str!("../../../../verification/gaps/UPDATE-MSG-001-default-nolog.conf"),
            vec![(86701, Some("note-present")), (86702, Some("note-empty"))],
        ),
    ] {
        let rules = Engine.load(source).unwrap();
        let mut tx = rules.transaction(Request::new("HEAD"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("note").unwrap(), Some(b"".as_slice()));
        assert_eq!(
            tx.messages()
                .iter()
                .map(|message| (message.rule_id, message.message.as_deref()))
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn repeated_split_message_updates_are_last_write_wins_but_rule_msg_stays_declared() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/UPDATE-MSG-001-repeat-split.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("HEAD"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("note").unwrap(), Some(b"".as_slice()));
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| (
                message.rule_id,
                message.message.as_deref(),
                message.logdata.as_deref()
            ))
            .collect::<Vec<_>>(),
        [
            (86710, Some("post-last=HEAD"), None),
            (86711, Some("present"), Some("note=[]")),
            (86712, Some("empty"), None),
        ]
    );
}

#[test]
fn message_update_macro_and_split_order_are_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 86710 \"msg:'early=%{REQUEST_METHOD}'\"\n",
            "SecRule REQUEST_METHOD \"@rx ^(GET|POST)$\" \"id:86710,phase:1,pass,log,setvar:tx.note=%{RULE:msg}\"\n",
            "SecRuleUpdateActionById 86710 \"msg:'late=%{REQUEST_METHOD}'\"\n",
        ))
        .unwrap();
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(format!("late={method}").as_str())
        );
        assert_eq!(tx.tx_get("note").unwrap(), Some(b"".as_slice()));
    }
    let mut miss = rules.transaction(Request::new("PATCH"));
    miss.process_request_headers().unwrap();
    assert!(miss.messages().is_empty());
    assert_eq!(miss.tx_get("note").unwrap(), None);
}

#[test]
fn secaction_declared_message_precedes_runtime_updates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 86720 \"msg:'before'\"\n",
            "SecAction \"id:86720,phase:1,pass,log,msg:'declared-%{REQUEST_METHOD}'\"\n",
            "SecRuleUpdateActionById 86720 \"msg:'after'\"\n",
        ))
        .unwrap();
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].rule_id, 86720);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(format!("declared-{method}").as_str())
        );
    }
}

#[test]
fn secaction_present_empty_declared_template_omits_event_even_after_updates() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:86730,phase:1,pass,nolog,setvar:tx.empty=%{RULE:msg}\"\n",
            "SecRuleUpdateActionById 86731 \"msg:'before'\"\n",
            "SecAction \"id:86731,phase:1,pass,log,msg:'%{TX:empty}'\"\n",
            "SecRuleUpdateActionById 86731 \"msg:'after'\"\n",
            "SecRuleUpdateActionById 86736 \"msg:'before'\"\n",
            "SecAction \"id:86736,phase:1,pass,log,msg:'%{tx:empty}'\"\n",
            "SecRuleUpdateActionById 86736 \"msg:'after'\"\n",
            "SecRuleUpdateActionById 86732 \"msg:'updated'\"\n",
            "SecAction \"id:86732,phase:1,pass,log\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:86733,phase:1,pass,log,msg:'%{TX:empty}'\"\n",
            "SecAction \"id:86734,phase:1,pass,nolog,msg:'hidden-%{REQUEST_METHOD}',setvar:tx.hidden=present\"\n",
            "SecRule TX:hidden \"@streq present\" \"id:86735,phase:1,pass,log,msg:'later-witness'\"\n",
        ))
        .unwrap();

    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        // The declared template expands through a present-empty TX value and
        // suppresses only its own SecAction event. Its ordinary setvar effect
        // remains visible, including to rules later in this same phase.
        assert_eq!(tx.tx_get("empty").unwrap(), Some(b"".as_slice()));
        assert!(!tx.messages().iter().any(|message| message.rule_id == 86731));
        assert!(!tx.messages().iter().any(|message| message.rule_id == 86736));
        assert!(!tx.messages().iter().any(|message| message.rule_id == 86734));
        assert!(tx.messages().iter().any(|message| {
            message.rule_id == 86735 && message.message.as_deref() == Some("later-witness")
        }));
        assert!(tx.messages().iter().any(|message| {
            message.rule_id == 86732 && message.message.as_deref() == Some("updated")
        }));
        assert_eq!(
            tx.messages().iter().any(|message| message.rule_id == 86733),
            method == "POST"
        );
        if method == "POST" {
            assert_eq!(
                tx.messages()
                    .iter()
                    .find(|message| message.rule_id == 86733)
                    .and_then(|message| message.message.as_deref()),
                Some("")
            );
        }
        let ids = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>();
        let expected = if method == "POST" {
            vec![86732, 86733, 86735]
        } else {
            vec![86732, 86735]
        };
        assert_eq!(ids, expected, "retained event order for {method}");
    }

    // A fresh transaction starts without the previous request's TX value;
    // the empty-event omission must not leak transaction-local state.
    let mut fresh = rules.transaction(Request::new("PATCH"));
    assert_eq!(fresh.tx_get("empty").unwrap(), None);
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("empty").unwrap(), Some(b"".as_slice()));
    assert_eq!(
        fresh
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [86732, 86735]
    );
}

#[test]
fn empty_expanded_secaction_omits_only_its_event_and_keeps_label_readbacks() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            // Empty source value; the action's own declared template expands
            // to empty, but its normal TX write must still run.
            "SecAction \"id:86800,phase:1,pass,nolog,setvar:TX.seed=%{TX.missing}\"\n",
            "SecAction \"id:86801,phase:1,pass,log,msg:'%{TX.seed}',setvar:TX.from_empty=written\"\n",
            "SecRule TX:from_empty \"@streq written\" \"id:86802,phase:1,pass,log,msg:'empty-action-effect'\"\n",
            // An absent label also expands to empty, but is not present-empty.
            "SecAction \"id:86803,phase:1,pass,log,msg:'%{TX.absent}'\"\n",
            "SecRuleUpdateActionById 86803 \"msg:'%{TX.absent}'\"\n",
            // Prefix and suffix make a nonempty message despite an empty macro.
            "SecAction \"id:86804,phase:1,pass,log,msg:'left%{TX.seed}right'\"\n",
            "SecAction \"id:86805,phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecAction \"id:86806,phase:1,pass,log,msg:'%{TX.fruit}'\"\n",
            // SecRule's matching event with an empty label is retained.
            "SecRule TX:seed \"@rx ^$\" \"id:86807,phase:1,pass,log,msg:'%{TX.seed}'\"\n",
            // The omission is based on an empty expanded SecAction event,
            // not specific to TX macro spelling; ordinary action effects run.
            "SecAction \"id:86810,phase:1,pass,log,msg:'%{ARGS:missing}',setvar:TX.from_missing=written\"\n",
            "SecRule TX:from_missing \"@streq written\" \"id:86811,phase:1,pass,log,msg:'missing-args-effect'\"\n",
        ))
        .unwrap();

    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("seed").unwrap(), Some(b"".as_slice()));
        assert_eq!(
            tx.tx_get("from_empty").unwrap(),
            Some(b"written".as_slice())
        );
        assert_eq!(
            tx.tx_get("from_missing").unwrap(),
            Some(b"written".as_slice())
        );
        assert_eq!(
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.as_deref()))
                .collect::<Vec<_>>(),
            [
                (86802, Some("empty-action-effect")),
                (86804, Some("leftright")),
                (86806, Some("apple")),
                (86807, Some("")),
                (86811, Some("missing-args-effect")),
            ]
        );
    }

    let mut fresh = rules.transaction(Request::new("PATCH"));
    assert_eq!(fresh.tx_get("seed").unwrap(), None);
    fresh.process_request_headers().unwrap();
    assert_eq!(
        fresh.tx_get("from_empty").unwrap(),
        Some(b"written".as_slice())
    );
    assert_eq!(
        fresh.tx_get("from_missing").unwrap(),
        Some(b"written".as_slice())
    );
    assert_eq!(
        fresh
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [86802, 86804, 86806, 86807, 86811]
    );

    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:86808,phase:99,pass,log,msg:'ordinary'\"\n")
            .is_err()
    );
}

#[test]
fn bare_metadata_update_composes_with_unquoted_setvar_apostrophes() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:42440,phase:1,pass,nolog,setvar:TX.fruit=pear's\"\n",
            "SecRule TX.fruit \"@streq pear's\" \"id:42441,phase:1,pass,log,msg:'fruit-%{TX.fruit}'\"\n",
            "SecRuleUpdateActionById 42441 tag:fruit-update\n",
        ))
        .expect("apostrophe setvar and bare tag update compose");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear's".as_slice()));
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit-pear's"));
    assert_eq!(tx.messages()[0].tags, ["fruit-update\n"]);
}

#[test]
fn disruptive_updates_replace_declared_deny_and_block_before_or_after_declaration() {
    for phase in [1, 3] {
        for declared in ["deny", "block"] {
            for update_first in [false, true] {
                for update in ["allow", "allow:request", "allow:phase", "pass"] {
                    let declaration = format!(
                        "SecDefaultAction \"phase:{phase},deny,log\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:283901,phase:{phase},{declared},setvar:TX.fruit=pear\"\n"
                    );
                    let update_line = format!("SecRuleUpdateActionById 283901 \"{update}\"\n");
                    let source = format!(
                        "SecRuleEngine On\n{}{}SecAction \"id:283902,phase:{phase},pass,setvar:TX.after=apple\"\n",
                        if update_first {
                            &update_line
                        } else {
                            &declaration
                        },
                        if update_first {
                            &declaration
                        } else {
                            &update_line
                        }
                    );
                    let rules = Engine.load(&source).unwrap();
                    for method in ["GET", "POST", "GET"] {
                        let mut tx = rules.transaction(Request::new(method));
                        assert_eq!(
                            tx.process_request_headers().unwrap(),
                            modsec::Outcome::Continue
                        );
                        tx.process_request_body().unwrap();
                        assert_eq!(
                            tx.process_response_headers().unwrap(),
                            modsec::Outcome::Continue
                        );
                        assert_eq!(
                            tx.tx_get("fruit").unwrap(),
                            (method == "GET").then_some(b"pear".as_slice())
                        );
                        // Every allow scope skips the remainder of its current phase,
                        // including request scope first encountered in phase 3.
                        let skips_after = method == "GET" && update != "pass";
                        assert_eq!(
                            tx.tx_get("after").unwrap(),
                            (!skips_after).then_some(b"apple".as_slice()),
                            "{source} {method}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn update_redirect_is_inert_host_metadata_with_request_macro_expansion() {
    for declared in [
        "deny",
        "block,deny",
        "pass",
        "drop",
        "redirect:https://example.invalid/fruit",
        "redirect:https://example.invalid/%{TX.fruit}",
    ] {
        for status in [None, Some(301), Some(419)] {
            let status_action = status.map(|s| format!(",status:{s}")).unwrap_or_default();
            let source = format!(
                "SecRuleEngine On\nSecRuleUpdateActionById 283903 \"redirect:'https://%{{request_headers.host}}/%{{REQUEST_METHOD}}'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:283903,phase:1,{declared}{status_action},setvar:TX.fruit=pear\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            let headers = [Header {
                name: b"Host",
                value: b"fruit.invalid",
            }];
            let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                modsec::Outcome::Redirect {
                    status: status.unwrap_or(302),
                    rule_id: 283903,
                    path: "https://fruit.invalid/GET".to_owned(),
                }
            );
            assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
        }
    }
}

#[test]
fn repeated_flow_updates_preserve_allow_and_pass_clears_pending_redirect() {
    for (updates, redirected, skipped) in [
        (vec!["redirect:'/pear'", "pass"], false, false),
        (vec!["pass", "redirect:'/pear'"], true, false),
        (vec!["allow:phase", "pass"], false, true),
        (vec!["redirect:'/apple'", "redirect:'/pear'"], true, false),
    ] {
        let updates = updates
            .into_iter()
            .map(|a| format!("SecRuleUpdateActionById 283904 \"{a}\"\n"))
            .collect::<String>();
        let source = format!(
            "SecRuleEngine On\n{updates}SecRule REQUEST_METHOD \"@streq GET\" \"id:283904,phase:1,deny\"\nSecAction \"id:283905,phase:1,pass,setvar:TX.after=pear\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let outcome = tx.process_request_headers().unwrap();
        if redirected {
            assert_eq!(
                outcome,
                modsec::Outcome::Redirect {
                    status: 302,
                    rule_id: 283904,
                    path: "/pear".to_owned()
                }
            );
        } else {
            assert_eq!(outcome, modsec::Outcome::Continue);
            assert_eq!(
                tx.tx_get("after").unwrap(),
                (!skipped).then_some(b"pear".as_slice())
            );
        }
    }
}

#[test]
fn flow_updates_are_ignored_in_detection_only_and_invalid_forms_remain_typed_errors() {
    for update in ["allow", "pass", "redirect:'https://fruit.invalid/'"] {
        let source = format!(
            "SecRuleEngine DetectionOnly\nSecRuleUpdateActionById 283906 \"{update}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:283906,phase:1,deny\"\nSecAction \"id:283907,phase:1,pass,setvar:TX.after=pear\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(tx.tx_get("after").unwrap(), Some(b"pear".as_slice()));
    }
    for action in [
        "allow:fruit",
        "pass:fruit",
        "redirect",
        "redirect:''",
        "redirect:'%{TX.fruit}'",
        "redirect:'%{REQUEST_METHOD'",
        "drop",
        "deny",
        "status:418",
    ] {
        let error = Engine
            .load(&format!("SecRuleUpdateActionById 283908 \"{action}\"\n"))
            .unwrap_err();
        assert_eq!(
            error.kind(),
            modsec::LoadErrorKind::Syntax,
            "{action}: {error}"
        );
    }
    // A syntactically valid update of an absent ID has no runtime effect.
    let rules = Engine.load("SecRuleEngine On\nSecRuleUpdateActionById 283909 \"redirect:'https://fruit.invalid/'\"\n").unwrap();
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn original_action_update_rules_keep_their_load_and_phase_three_host_contract() {
    // Rule texts from immutable v3.0.17 config-update-action-by-id.json #1..#6.
    let originals = [
        concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 200004 \"allow\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200004,deny\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200005,log\"\n"
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200004,deny\"\n"
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 200004 \"pass\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200004,deny\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200005,log\"\n"
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 200004 \"pass\"\n",
            "SecDefaultAction \"phase:3,deny\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200004,block\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200005,log\"\n"
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 200004 \"allow\"\n",
            "SecDefaultAction \"phase:3,deny\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200004,block\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200005,log\"\n"
        ),
        concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 200004 \"redirect:'https://%{request_headers.host}/'\"\n",
            "SecRule ARGS \"@contains value1\" \"phase:3,id:200004,block,deny\"\n"
        ),
    ];
    for (index, source) in originals.iter().enumerate() {
        let rules = Engine.load(source).unwrap();
        let headers = [Header {
            name: b"Host",
            value: b"localhost",
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/a=urlencoded?param1=value1").with_headers(&headers),
        );
        assert_eq!(
            tx.process_request_headers().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            modsec::Outcome::Continue
        );
        assert_eq!(
            tx.process_response_headers().unwrap(),
            match index {
                1 => modsec::Outcome::Deny {
                    status: 403,
                    rule_id: 200004
                },
                5 => modsec::Outcome::Redirect {
                    status: 302,
                    rule_id: 200004,
                    path: "https://localhost/".to_owned()
                },
                _ => modsec::Outcome::Continue,
            }
        );
    }
}

#[test]
fn flow_updates_reject_mode_changing_rules_instead_of_reordering_effects() {
    let error = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:283910,phase:1,deny,ctl:ruleEngine=DetectionOnly\"\n",
        "SecRuleUpdateActionById 283910 \"allow\"\n",
    )).unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Unsupported);
}

#[test]
fn canceled_redirect_retains_disruptive_message_without_intervention_or_callback() {
    use modsec::{LogDeliveryObservation, Observer, Outcome, PhaseEvent, RuleMessageDecision};
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Debug, Default)]
    struct Deliveries(Arc<Mutex<Vec<u64>>>);
    impl Observer for Deliveries {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
            self.0.lock().unwrap().push(event.rule_id);
        }
    }
    for (mode, method, updates, canceled) in [
        (
            "On",
            "GET",
            "redirect:'/fruit/pear'\"\nSecRuleUpdateActionById 286601 \"pass",
            true,
        ),
        ("On", "GET", "pass", false),
        (
            "DetectionOnly",
            "GET",
            "redirect:'/fruit/pear'\"\nSecRuleUpdateActionById 286601 \"pass",
            false,
        ),
        (
            "On",
            "POST",
            "redirect:'/fruit/pear'\"\nSecRuleUpdateActionById 286601 \"pass",
            false,
        ),
        (
            "On",
            "GET",
            "redirect:'/fruit/apple',redirect:'/fruit/pear',pass,pass",
            true,
        ),
    ] {
        let capture = Deliveries::default();
        let source = format!(
            concat!(
                "SecRuleEngine {}\nSecRuleUpdateActionById 286601 \"{}\"\n",
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:286601,phase:1,deny,status:418,log,msg:'fruit-%{{TX.fruit}}',logdata:'value=%{{TX.fruit}}',setvar:TX.fruit=pear\"\n",
                "SecAction \"id:286602,phase:1,pass,log,msg:'after-%{{TX.fruit}}'\"\n",
            ),
            mode, updates
        );
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(capture.clone());
        for _ in 0..2 {
            capture.0.lock().unwrap().clear();
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let messages = tx.retained_messages();
            if method == "GET" {
                assert_eq!(messages.len(), 2);
                assert_eq!(messages[0].message.as_deref(), Some("fruit-pear"));
                assert_eq!(messages[0].logdata.as_deref(), Some("value=pear"));
                assert_eq!(messages[1].message.as_deref(), Some("after-pear"));
                assert_eq!(
                    tx.message_contexts()[0].decision,
                    if canceled {
                        RuleMessageDecision::CanceledRedirect
                    } else {
                        RuleMessageDecision::Ordinary
                    }
                );
                assert_eq!(tx.message_contexts()[0].status, None);
                assert_eq!(
                    tx.message_visibility().next().unwrap().1.server_log,
                    !canceled
                );
                assert_eq!(
                    *capture.0.lock().unwrap(),
                    if canceled {
                        vec![286602]
                    } else {
                        vec![286601, 286602]
                    }
                );
            } else {
                assert_eq!(messages.len(), 1);
                assert_eq!(messages[0].message.as_deref(), Some("after-"));
                assert_eq!(*capture.0.lock().unwrap(), vec![286602]);
            }
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        }
    }
}

#[test]
fn canceled_redirect_audit_only_marker_uses_retained_occurrence_index() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRuleUpdateActionById 286611 \"redirect:'/fruit/pear',pass\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:286611,phase:1,deny,nolog,auditlog,msg:'pear'\"\n",
        "SecAction \"id:286612,phase:1,pass,log,msg:'pear'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.retained_message_is_disruptive(0), None);
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.retained_messages().len(), 2);
    assert_eq!(tx.retained_message_is_disruptive(0), Some(true));
    assert_eq!(tx.retained_message_is_disruptive(1), Some(false));
    assert_eq!(tx.retained_message_is_disruptive(2), None);
    assert_eq!(tx.retained_message_is_disruptive(usize::MAX), None);
    let visibility: Vec<_> = tx.message_visibility().map(|(_, v)| v.server_log).collect();
    assert_eq!(visibility, [false, true]);
}

#[test]
fn active_redirect_retains_expanded_message_before_returning_intervention() {
    use modsec::{LogDeliveryObservation, Observer, Outcome, PhaseEvent, RuleMessageDecision};
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Debug, Default)]
    struct Deliveries(Arc<Mutex<Vec<u64>>>);
    impl Observer for Deliveries {
        fn on_phase(&self, _: PhaseEvent) {}
        fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
            self.0.lock().unwrap().push(event.rule_id);
        }
    }
    for (updates, status, fruit, path) in [
        ("pass,redirect:'/fruit/pear'", 418, "pear", "/fruit/pear"),
        (
            "redirect:'/fruit/apple',pass,redirect:'/fruit/pear'",
            418,
            "pear",
            "/fruit/pear",
        ),
        (
            "setvar:TX.fruit=apple,pass,redirect:'/fruit/%{REQUEST_METHOD}'",
            418,
            "apple",
            "/fruit/GET",
        ),
        ("", 307, "pear", "/fruit/pear"),
    ] {
        for log in ["log", "nolog,auditlog", "nolog,noauditlog"] {
            let capture = Deliveries::default();
            let action = if updates.is_empty() {
                "redirect:'/fruit/pear',status:307"
            } else {
                "deny,status:418"
            };
            let update = if updates.is_empty() {
                String::new()
            } else {
                format!("SecRuleUpdateActionById 288601 \"{updates}\"\n")
            };
            let source = format!(
                concat!(
                    "SecRuleEngine On\n",
                    "SecRule REQUEST_METHOD \"@streq GET\" \"id:288601,phase:1,{action},{log},msg:'fruit-%{{TX.fruit}}',logdata:'value=%{{TX.fruit}}',tag:'tag-%{{TX.fruit}}',severity:NOTICE,rev:'7',ver:'fruit-v1',setvar:TX.fruit=pear\"\n",
                    "{update}",
                    "SecAction \"id:288602,phase:1,pass,log,msg:'after-%{{TX.fruit}}'\"\n",
                ),
                action = action,
                log = log,
                update = update
            );
            let rules = Engine
                .load(&source)
                .unwrap()
                .with_phase_observer(capture.clone());
            // Reuse the same immutable rules across intervening nonmatches.
            for method in ["GET", "POST", "GET"] {
                capture.0.lock().unwrap().clear();
                let mut tx = rules.transaction(Request::new(method));
                let outcome = tx.process_request_headers().unwrap();
                if method == "POST" {
                    assert_eq!(outcome, Outcome::Continue);
                    assert_eq!(tx.retained_messages().len(), 1);
                    assert_eq!(tx.retained_messages()[0].message.as_deref(), Some("after-"));
                    assert_eq!(*capture.0.lock().unwrap(), [288602]);
                    continue;
                }
                assert_eq!(
                    outcome,
                    Outcome::Redirect {
                        status,
                        rule_id: 288601,
                        path: path.into()
                    }
                );
                assert!(capture.0.lock().unwrap().is_empty());
                if log == "nolog,noauditlog" {
                    assert!(tx.retained_messages().is_empty());
                    assert!(tx.messages().is_empty());
                    continue;
                }
                assert_eq!(tx.retained_messages().len(), 1);
                let m = &tx.retained_messages()[0];
                assert_eq!(
                    m.message.as_deref(),
                    Some(format!("fruit-{fruit}").as_str())
                );
                assert_eq!(
                    m.logdata.as_deref(),
                    Some(format!("value={fruit}").as_str())
                );
                assert_eq!(m.tags, [format!("tag-{fruit}")]);
                assert_eq!(m.revision.as_deref(), Some("7"));
                assert_eq!(m.version.as_deref(), Some("fruit-v1"));
                assert_eq!(m.severity, Some(modsec::Severity::Notice));
                assert_eq!(tx.retained_message_is_disruptive(0), Some(true));
                assert_eq!(tx.retained_message_is_disruptive(1), None);
                assert!(!tx.message_visibility().next().unwrap().1.server_log);
                if log == "log" {
                    assert_eq!(tx.messages().len(), 1);
                    assert_eq!(
                        tx.message_contexts()[0].decision,
                        RuleMessageDecision::Redirect
                    );
                    assert_eq!(tx.message_contexts()[0].status, Some(status));
                } else {
                    assert!(tx.messages().is_empty());
                    assert!(tx.message_contexts().is_empty());
                }
            }
        }
    }
}

#[test]
fn active_redirect_detection_only_retains_ordinary_records_and_continues() {
    use modsec::{Outcome, RuleMessageDecision};
    let rules = Engine.load(concat!(
        "SecRuleEngine DetectionOnly\n",
        "SecRuleUpdateActionById 288611 \"pass,redirect:'/fruit/pear'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:288611,phase:1,deny,status:418,log,msg:'fruit-%{TX.fruit}',setvar:TX.fruit=pear\"\n",
        "SecAction \"id:288612,phase:1,pass,log,msg:'after-%{TX.fruit}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.retained_messages().len(), 2);
    assert_eq!(
        tx.retained_messages()[0].message.as_deref(),
        Some("fruit-pear")
    );
    assert_eq!(
        tx.retained_messages()[1].message.as_deref(),
        Some("after-pear")
    );
    for i in 0..2 {
        assert_eq!(tx.retained_message_is_disruptive(i), Some(false));
        assert_eq!(
            tx.message_contexts()[i].decision,
            RuleMessageDecision::Ordinary
        );
        assert_eq!(tx.message_contexts()[i].status, None);
    }
    assert!(
        tx.message_visibility()
            .all(|(_, visibility)| visibility.server_log)
    );
}

#[test]
fn active_redirect_same_rule_order_matches_native_public_api() {
    use modsec::Outcome;
    // These exact inputs are also passed to pristine v3.0.17 by native_order.cpp.
    // Native finishes same-rule actions; only subsequent rules are interrupted.
    const ROOT: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/gaps/evidence/T2886/order-inputs/"
    );
    for (name, status, fruit) in [
        ("multiple", 418, "seed"),
        ("post-setvar", 418, "apple"),
        ("pre-setvar", 418, "apple"),
        ("declared-post-setvar", 307, "apple"),
        ("two-redirects", 418, ""),
    ] {
        let source = std::fs::read_to_string(format!("{ROOT}{name}.conf")).unwrap();
        let rules = Engine.load(&source).unwrap();
        for method in ["GET", "POST", "GET"] {
            let mut tx = rules.transaction(Request::new(method));
            let outcome = tx.process_request_headers().unwrap();
            let expected_fruit = if method == "GET" { fruit } else { "" };
            assert_eq!(
                tx.tx_get("fruit").unwrap().unwrap_or_default(),
                expected_fruit.as_bytes(),
                "{name}/{method}"
            );
            assert_eq!(tx.retained_messages().len(), 1, "{name}/{method}");
            let record = &tx.retained_messages()[0];
            if method == "GET" {
                assert_eq!(
                    outcome,
                    Outcome::Redirect {
                        status,
                        rule_id: 288631,
                        path: "/fruit/pear".into(),
                    },
                    "{name}/{method}"
                );
                assert_eq!(record.rule_id, 288631);
                assert_eq!(record.message, Some(format!("fruit-{fruit}")));
                assert_eq!(record.logdata, Some(format!("value={fruit}")));
                assert_eq!(tx.retained_message_is_disruptive(0), Some(true));
            } else {
                assert_eq!(outcome, Outcome::Continue);
                assert_eq!(record.rule_id, 288632);
                assert_eq!(record.message.as_deref(), Some("after-"));
                assert_eq!(tx.retained_message_is_disruptive(0), Some(false));
            }
            println!(
                "{name}/{method}: {outcome:?}; fruit={expected_fruit}; retained={:?}",
                tx.retained_messages()
            );
        }
    }
}

#[test]
fn declared_redirect_macro_expansion_composes_with_retained_messages() {
    use modsec::Outcome;

    // Integration control for main's declared-destination expansion and the
    // deferred retention path. Destinations are inert host metadata only.
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:288641,phase:1,redirect:'/fruit/%{MATCHED_VAR}/%{TX.fruit}',status:307,nolog,auditlog,msg:'fruit-%{TX.fruit}',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:TX.fruit=pear\"\n",
        "SecAction \"id:288642,phase:1,pass,log,msg:'after'\"\n",
    )).unwrap();
    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        let outcome = tx.process_request_headers().unwrap();
        if method == "GET" {
            assert_eq!(
                outcome,
                Outcome::Redirect {
                    status: 307,
                    rule_id: 288641,
                    path: "/fruit/GET/pear".to_owned(),
                }
            );
            assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
            assert!(tx.messages().is_empty());
            let messages = tx.retained_messages();
            assert_eq!(messages.len(), 1);
            assert_eq!(messages[0].message.as_deref(), Some("fruit-pear"));
            assert_eq!(messages[0].logdata.as_deref(), Some("REQUEST_METHOD=GET"));
            assert_eq!(tx.retained_message_is_disruptive(0), Some(true));
            // Contexts describe the legacy logged view, not audit-only retention.
            assert!(tx.message_contexts().is_empty());
            assert!(!tx.message_visibility().next().unwrap().1.server_log);
        } else {
            assert_eq!(outcome, Outcome::Continue);
            assert_eq!(tx.tx_get("fruit").unwrap(), None);
            assert_eq!(tx.retained_messages().len(), 1);
            assert_eq!(tx.retained_messages()[0].rule_id, 288642);
            assert_eq!(tx.retained_message_is_disruptive(0), Some(false));
        }
    }
}

#[test]
fn secaction_default_assignments_compose_with_redirect_retention() {
    use modsec::Outcome;

    // Integration control for #1403's default-assignment insertion before the
    // effective disruptive action. No destination is fetched or followed.
    for log in ["log", "nolog,auditlog", "nolog,noauditlog"] {
        let source = format!(
            concat!(
                "SecRuleEngine On\n",
                "SecDefaultAction \"phase:1,pass,log,setvar:TX.fruit=pear,setvar:TX.count=+1\"\n",
                "SecAction \"id:288651,phase:1,redirect:'/fruit/%{{TX.fruit}}',status:307,{log},setvar:TX.fruit=apple,msg:'fruit-%{{TX.fruit}}',logdata:'count=%{{TX.count}}'\"\n",
                "SecAction \"id:288652,phase:1,pass,log,setvar:TX.after=1,msg:'after'\"\n",
            ),
            log = log,
        );
        let rules = Engine.load(&source).unwrap();
        for method in ["GET", "POST", "GET"] {
            let mut tx = rules.transaction(Request::new(method));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                Outcome::Redirect {
                    status: 307,
                    rule_id: 288651,
                    path: "/fruit/pear".into(),
                },
                "{log}/{method}",
            );
            assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
            assert_eq!(tx.tx_get("count").unwrap(), Some(b"1".as_slice()));
            assert_eq!(tx.tx_get("after").unwrap(), None);
            if log == "nolog,noauditlog" {
                assert!(tx.retained_messages().is_empty());
            } else {
                assert_eq!(tx.retained_messages().len(), 1);
                let message = &tx.retained_messages()[0];
                assert_eq!(message.rule_id, 288651);
                assert_eq!(message.message.as_deref(), Some("fruit-pear"));
                assert_eq!(message.logdata.as_deref(), Some("count=1"));
                assert_eq!(tx.retained_message_is_disruptive(0), Some(true));
                assert!(!tx.message_visibility().next().unwrap().1.server_log);
            }
            println!(
                "secaction/{log}/{method}: fruit={:?}; count={:?}; retained={:?}",
                tx.tx_get("fruit").unwrap(),
                tx.tx_get("count").unwrap(),
                tx.retained_messages()
            );
            // SecAction's legacy message view includes an explicit auditlog
            // record; server-log delivery is independently suppressed above.
            assert_eq!(tx.messages().len(), usize::from(log != "nolog,noauditlog"));
        }
    }
}
