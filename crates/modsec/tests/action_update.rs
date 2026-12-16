use modsec::{Engine, Request};

#[test]
fn shared_native_fixture_matches_effective_logdata_and_later_tx_reader() {
    let rules = Engine
        .load(include_str!(
            "../../../verification/gaps/UPDATE-LOGDATA-001/rules.conf"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.tx_get("captured").unwrap(),
        Some(b"declared=GET".as_slice())
    );
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("declared=GET"));
    assert_eq!(tx.messages()[1].rule_id, 42391);
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("read=declared=GET")
    );
    let mut fresh = rules.transaction(Request::new("POST"));
    fresh.process_request_headers().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(fresh.tx_get("captured").unwrap(), None);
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
        "SecRuleUpdateActionById 42301 \"logdata:''\"",
        "SecRuleUpdateActionById 42301 \"logdata\"",
    ] {
        assert!(Engine.load(input).is_err(), "accepted {input}");
    }
}

#[test]
fn logdata_updates_supply_omitted_value_and_last_update_wins() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42380 \"logdata:'updated=%{REQUEST_METHOD}'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42380,phase:1,pass,log,msg:'fruit'\"\n",
            "SecRuleUpdateActionById 42380 \"logdata:'last=%{REQUEST_METHOD}'\"\n",
        ))
        .unwrap();
    for method in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        if method == "GET" {
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("last=GET"));
            assert_eq!(
                tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
                [42380]
            );
        } else {
            assert!(tx.messages().is_empty());
        }
    }
}

#[test]
fn omitted_logdata_update_is_event_data_not_rule_declaration_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 42381 \"logdata:'fruit=%{REQUEST_METHOD}'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:42381,phase:1,pass,log,msg:'fruit',setvar:TX.declared=%{RULE:logdata}\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("fruit=GET"));
    assert_eq!(tx.tx_get("declared").unwrap(), Some(b"".as_slice()));
}

#[test]
fn explicit_logdata_is_preserved_by_updates_after_declaration() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:42382,phase:1,pass,log,msg:'fruit',logdata:'original'\"\n",
        "SecRuleUpdateActionById 42382 \"logdata:'replacement'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("original"));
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
fn severity_updates_accumulate_for_execution_but_last_update_is_retained() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:42380,phase:1,pass,log,msg:'apple',severity:7\"\n",
            "SecRuleUpdateActionById 42380 \"severity:2\"\n",
            "SecRuleUpdateActionById 42380 \"severity:7\"\n",
            "SecRule HIGHEST_SEVERITY \"@unconditionalMatch\" \"id:42381,phase:1,pass,log,msg:'read=%{HIGHEST_SEVERITY}'\"\n",
            "SecRule REQUEST_URI \"@streq /pear\" \"id:42382,phase:1,pass,log,msg:'pear'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()[0].severity,
        Some(modsec::Severity::Numeric(7))
    );
    assert_eq!(tx.messages()[1].message.as_deref(), Some("read=2"));
    assert_eq!(tx.messages().len(), 2);

    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.messages().len(), 2);
    assert_eq!(fresh.messages()[0].message.as_deref(), Some("read=255"));
    assert_eq!(fresh.messages()[1].message.as_deref(), Some("pear"));
}

#[test]
fn paired_native_minimal_fixture_matches_update_effect_and_fresh_state() {
    let source = include_str!("../../../verification/gaps/SEVERITY-UPDATE-EFFECT-001-minimal.conf");
    let inputs = include_str!("../../../verification/gaps/SEVERITY-UPDATE-EFFECT-001-input.txt");
    let rules = Engine.load(source).unwrap();
    let actual: Vec<_> = inputs
        .lines()
        .map(|uri| {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            tx.process_request_headers().unwrap();
            tx.messages()
                .iter()
                .map(|m| (m.rule_id, m.message.clone(), m.severity.clone()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        actual[0][0],
        (
            7101,
            Some("apple".into()),
            Some(modsec::Severity::Numeric(7))
        )
    );
    assert_eq!(actual[0][1].1.as_deref(), Some("pear-before=2"));
    assert_eq!(actual[1][0].1.as_deref(), Some("pear-before=255"));
    assert_eq!(actual[2], actual[0]);
}

#[test]
fn update_execution_effect_survives_explicit_rule_severity_precedence() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:42383,phase:1,pass,log,msg:'apple',severity:3\"\n",
            "SecRuleUpdateActionById 42383 \"severity:1\"\n",
            "SecRuleUpdateActionById 42383 \"severity:6\"\n",
            "SecRule HIGHEST_SEVERITY \"@unconditionalMatch\" \"id:42384,phase:1,pass,log,msg:'read=%{HIGHEST_SEVERITY}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()[0].severity,
        Some(modsec::Severity::Numeric(3))
    );
    assert_eq!(tx.messages()[1].message.as_deref(), Some("read=1"));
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
            "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-split-first-last.conf"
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
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-pre-first-last.conf"
            ),
            Some("last=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-pre-last-first.conf"
            ),
            Some("first=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-post-first-last.conf"
            ),
            Some("last=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-post-last-first.conf"
            ),
            Some("first=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/omitted-split-last-first.conf"
            ),
            Some("first=GET"),
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/declared-pre-first-last.conf"
            ),
            Some("declared=GET"),
            Some(b"declared=GET".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/declared-split-last-first.conf"
            ),
            Some("declared=GET"),
            Some(b"declared=GET".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/missing-update-target.conf"
            ),
            None,
            Some(b"".as_slice()),
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/absent-target.conf"
            ),
            None,
            None,
        ),
        (
            include_str!(
                "../../../verification/gaps/UPDATE-LOGDATA-001/matrix/fixtures/unmatched-target.conf"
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
            "../../../verification/gaps/UPDATE-MSG-001.conf"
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
            "../../../verification/gaps/UPDATE-MSG-001-nolog.conf"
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
            include_str!("../../../verification/gaps/UPDATE-MSG-001-default.conf"),
            vec![
                (86700, Some("guava-message=HEAD")),
                (86701, Some("note-present")),
                (86702, Some("note-empty")),
            ],
        ),
        (
            include_str!("../../../verification/gaps/UPDATE-MSG-001-default-nolog.conf"),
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
            "../../../verification/gaps/UPDATE-MSG-001-repeat-split.conf"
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
    }
}
