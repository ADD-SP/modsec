use modsec::{Engine, Outcome, Request};

#[test]
fn pattern_selected_tx_regex_publishes_capture_for_later_phase() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecAction \"id:208800,phase:1,pass,nolog,setvar:TX.orchard_11=GUAVA\"\n\
             SecRule REQUEST_METHOD \"@rx ^(APRICOT|GUAVA)$\" \"id:208801,phase:1,pass,log,capture,msg:'seed',logdata:'%{TX.0}|%{TX.1}'\"\n\
             SecRule TX:/^orchard_/ \"@rx ^(GUAVA)$\" \"id:208802,phase:1,pass,log,capture,msg:'selected',logdata:'%{TX.0}|%{TX.1}'\"\n\
             SecRule TX:1 \"@streq GUAVA\" \"id:208803,phase:2,pass,log,msg:'guava witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n\
             SecRule TX:1 \"@streq APRICOT\" \"id:208804,phase:2,pass,log,msg:'apricot witness'\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"APRICOT", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [208801, 208802]
    );
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("GUAVA|GUAVA"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [208801, 208802, 208803]
    );
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("TX:1|GUAVA"));
}

#[test]
fn pattern_selected_tx_regex_publishes_capture_from_final_matching_member() {
    for (id, assignments, expected, witness) in [
        (
            208841,
            "setvar:TX.orchard_a=APRICOT,setvar:TX.orchard_b=GUAVA",
            "GUAVA",
            208843,
        ),
        (
            208851,
            "setvar:TX.orchard_b=GUAVA,setvar:TX.orchard_a=APRICOT",
            "APRICOT",
            208854,
        ),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\n\
             SecAction \"id:{id},phase:1,pass,nolog,{assignments}\"\n\
             SecRule TX:/^orchard_/ \"@rx ^(APRICOT|GUAVA)$\" \"id:{},phase:1,pass,log,capture,msg:'selected',logdata:'%{{TX.1}}'\"\n\
             SecRule TX:1 \"@streq GUAVA\" \"id:{},phase:2,pass,log,msg:'guava'\"\n\
             SecRule TX:1 \"@streq APRICOT\" \"id:{},phase:2,pass,log,msg:'apricot'\"\n",
            id + 1, id + 2, id + 3
        )).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let initial = tx.messages().iter().find(|m| m.rule_id == id + 1).unwrap();
        assert_eq!(initial.logdata.as_deref(), Some(expected));
        assert_eq!(tx.tx_get("1").unwrap(), Some(expected.as_bytes()));
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().iter().any(|m| m.rule_id == witness));
    }
}

fn outcome(rules: &str) -> Outcome {
    let rules = Engine.load(rules).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    tx.process_request_headers().unwrap()
}

#[test]
fn numeric_operator_compares_each_regex_selected_tx_value() {
    let prefix = "SecRuleEngine On\nSecAction \"id:9201,phase:1,pass,nolog,setvar:TX.score_a=0,setvar:TX.score_b=-4,setvar:TX.score_c=12tail,setvar:TX.other=99\"\n";
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^score_/ \"@gt 1\" \"id:9202,phase:1,deny,status:403\"\n"
        )),
        Outcome::Deny {
            status: 403,
            rule_id: 9202
        }
    );
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^score_/ \"@lt 0\" \"id:9203,phase:1,deny,status:403\"\n"
        )),
        Outcome::Deny {
            status: 403,
            rule_id: 9203
        }
    );
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^score_/ \"@eq 0\" \"id:9204,phase:1,deny,status:403\"\n"
        )),
        Outcome::Deny {
            status: 403,
            rule_id: 9204
        }
    );
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^score_/ \"!@gt 1\" \"id:9205,phase:1,deny,status:403\"\n"
        )),
        Outcome::Continue
    );
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^missing_/ \"@gt 1\" \"id:9206,phase:1,deny,status:403\"\n"
        )),
        Outcome::Continue
    );
}

#[test]
fn benign_fruit_labels_use_numeric_zero_fallback_for_regex_targets() {
    let prefix = "SecRuleEngine On\nSecAction \"id:9221,phase:1,pass,nolog,setvar:TX.fruit_apple=apple,setvar:TX.fruit_pear=pear\"\n";
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^fruit_/ \"@eq 0\" \"id:9222,phase:1,deny,status:403\"\n"
        )),
        Outcome::Deny {
            status: 403,
            rule_id: 9222
        }
    );
    assert_eq!(
        outcome(&format!(
            "{prefix}SecRule TX:/^fruit_/ \"@gt 0\" \"id:9223,phase:1,deny,status:403\"\n"
        )),
        Outcome::Continue
    );
}

#[test]
fn regex_selected_tx_text_values_are_transformed_without_changing_store() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9250,phase:1,pass,nolog,setvar:TX.fruit_apple=Apple,setvar:TX.fruit_pear=pear\"\n",
        "SecRule TX:/^fruit_/ \"@streq apple\" \"id:9251,phase:1,pass,t:lowercase,setvar:TX.selected=%{MATCHED_VAR_NAME},setvar:TX.value=%{MATCHED_VAR}\"\n",
        "SecRule TX:selected \"@streq TX:fruit_apple\" \"id:9252,phase:1,pass,nolog\"\n",
        "SecRule TX:value \"@streq apple\" \"id:9253,phase:1,deny,status:425\"\n",
    )).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 425,
                rule_id: 9253
            }
        );
        assert_eq!(tx.tx_get("fruit_apple").unwrap(), Some(b"Apple".as_slice()));
        assert_eq!(tx.tx_get("fruit_pear").unwrap(), Some(b"pear".as_slice()));
        assert_eq!(
            tx.tx_get("selected").unwrap(),
            Some(b"TX:fruit_apple".as_slice())
        );
        assert_eq!(tx.tx_get("value").unwrap(), Some(b"apple".as_slice()));
    }
    let negative = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9254,phase:1,pass,nolog,setvar:TX.fruit_apple=Apple,setvar:TX.fruit_pear=pear\"\n",
        "SecRule TX:/^fruit_/ \"@streq apple\" \"id:9255,phase:1,deny,status:426,t:none\"\n",
    )).unwrap();
    let mut tx = negative.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn single_regex_selected_tx_text_value_has_positive_and_negative_transform_controls() {
    let positive = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9256,phase:1,pass,nolog,setvar:TX.fruit_apple=Apple\"\n",
            "SecRule TX:/^fruit_apple$/ \"@streq apple\" \"id:9257,phase:1,deny,status:427,t:lowercase\"\n",
        ))
        .unwrap();
    let mut tx = positive.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 427,
            rule_id: 9257
        }
    );
    assert_eq!(tx.tx_get("fruit_apple").unwrap(), Some(b"Apple".as_slice()));

    let negative = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9258,phase:1,pass,nolog,setvar:TX.fruit_apple=Apple\"\n",
            "SecRule TX:/^fruit_apple$/ \"@streq apple\" \"id:9259,phase:1,deny,status:428,t:none\"\n",
        ))
        .unwrap();
    let mut tx = negative.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("fruit_apple").unwrap(), Some(b"Apple".as_slice()));
}

#[test]
fn regex_numeric_state_is_transaction_local_and_ordinary_tx_numeric_still_works() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:9211,phase:1,pass,nolog,setvar:TX.score=2\"\nSecRule TX:/^score$/ \"@gt 99\" \"id:9212,phase:1,deny,status:403\"\nSecRule TX:score \"@gt 1\" \"id:9213,phase:1,deny,status:404\"\n").unwrap();
    for expected in [
        Outcome::Deny {
            status: 404,
            rule_id: 9213,
        },
        Outcome::Deny {
            status: 404,
            rule_id: 9213,
        },
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
}

#[test]
fn static_regex_operand_matches_and_rejects_ordinary_fruit_labels() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:9231,phase:1,pass,nolog,setvar:TX.label=apple\"\nSecRule TX:label \"@rx ^apple$\" \"id:9232,phase:1,deny,status:403\"\n",
        )
        .unwrap();
    for expected in [
        Outcome::Deny {
            status: 403,
            rule_id: 9232,
        },
        Outcome::Deny {
            status: 403,
            rule_id: 9232,
        },
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }

    let negative = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:9233,phase:1,pass,nolog,setvar:TX.label=pear\"\nSecRule TX:label \"@rx ^apple$\" \"id:9234,phase:1,deny,status:403\"\n",
        )
        .unwrap();
    let mut tx = negative.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn dynamic_regex_operand_uses_transaction_pattern_and_preserves_literal_control() {
    let positive = Engine.load("SecRuleEngine On\nSecAction \"id:9241,phase:1,pass,nolog,setvar:TX.pattern=^apple$,setvar:TX.label=apple\"\nSecRule TX:label \"@rx %{TX.pattern}\" \"id:9242,phase:1,deny,status:403\"\n").unwrap();
    let negative = Engine.load("SecRuleEngine On\nSecAction \"id:9243,phase:1,pass,nolog,setvar:TX.pattern=^apple$,setvar:TX.label=pear\"\nSecRule TX:label \"@rx %{TX.pattern}\" \"id:9244,phase:1,deny,status:403\"\n").unwrap();
    for (rules, expected) in [
        (
            &positive,
            Outcome::Deny {
                status: 403,
                rule_id: 9242,
            },
        ),
        (&negative, Outcome::Continue),
    ] {
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
            assert_eq!(tx.process_request_headers().unwrap(), expected);
        }
    }
}

#[test]
fn malformed_expanded_regex_is_a_nonmatch_and_execution_continues() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:9245,phase:1,pass,nolog,setvar:TX.pattern=[,setvar:TX.label=apple\"\nSecRule TX:label \"@rx %{TX.pattern}\" \"id:9246,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9247,phase:1,deny,status:418\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    // Native v3 treats a malformed dynamically expanded PCRE as a non-match;
    // execution continues to later rules rather than aborting the phase.
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9247,
        }
    );
}

#[test]
fn regex_selected_tx_text_operand_reads_live_request_and_tx_values() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9261,phase:1,pass,nolog,setvar:TX.fruit_apple=GET,setvar:TX.fruit_pear=PEAR,setvar:TX.expected=%{REQUEST_METHOD}\"\n",
        "SecRule TX:/^fruit_/ \"@streq %{REQUEST_METHOD}\" \"id:9262,phase:1,pass,nolog,setvar:TX.selected=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:selected \"@streq TX:fruit_apple\" \"id:9263,phase:1,pass,nolog\"\n",
        "SecRule TX:/^fruit_/ \"@streq %{TX.expected}\" \"id:9264,phase:1,deny,status:426\"\n",
    )).unwrap();

    let mut get = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        get.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 426,
            rule_id: 9264
        }
    );
    assert_eq!(
        get.tx_get("selected").unwrap(),
        Some(b"TX:fruit_apple".as_slice())
    );
    assert_eq!(get.tx_get("expected").unwrap(), Some(b"GET".as_slice()));

    let mut post = rules.transaction(Request::with_uri(b"POST", b"/"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(post.tx_get("selected").unwrap(), None);
    assert_eq!(post.tx_get("fruit_apple").unwrap(), Some(b"GET".as_slice()));
}

#[test]
fn regex_selected_tx_bad_operand_macro_is_an_error() {
    let rules = Engine.load("SecRuleEngine On\nSecAction \"id:9265,phase:1,pass,nolog,setvar:TX.fruit_apple=GET\"\nSecRule TX:/^fruit_/ \"@streq %{NOT_A_SUPPORTED_MACRO}\" \"id:9266,phase:1,pass\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert!(tx.process_request_headers().is_err());
}

#[test]
fn negated_regex_selected_tx_retains_the_last_candidate_match_context() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9270,phase:1,pass,nolog,setvar:TX.fruit_apple=APPLE,setvar:TX.fruit_pear=PEAR\"\n",
            "SecRule TX:/^fruit_/ \"!@streq MANGOSTEEN\" \"id:9271,phase:1,pass,log,msg:'selected',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.witness=%{MATCHED_VAR_NAME}\"\n",
            "SecRule TX:witness \"@streq TX:fruit_pear\" \"id:9272,phase:1,pass,log,msg:'later witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("TX:fruit_pear|PEAR")
    );
    assert_eq!(
        tx.tx_get("witness").unwrap(),
        Some(b"TX:fruit_pear".as_slice())
    );
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("TX:witness|TX:fruit_pear")
    );
}

#[test]
fn negated_selected_and_literal_tx_metadata_controls_and_fresh_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9273,phase:1,pass,nolog,setvar:TX.fruit_apple=APPLE\"\n",
            "SecRule TX:/^fruit_apple$/ \"!@streq PEAR\" \"id:9274,phase:1,pass,log,msg:'selected-single',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
            "SecRule TX:fruit_apple \"!@streq PEAR\" \"id:9275,phase:1,pass,log,msg:'literal-single',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
            "SecRule TX:/^fruit_absent$/ \"@streq PEAR\" \"id:9276,phase:1,pass,log,msg:'selected-no-hit'\"\n",
        ))
        .unwrap();

    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 2, "no-hit selector must not log");
        assert_eq!(tx.messages()[0].rule_id, 9274);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some("TX:fruit_apple|APPLE")
        );
        assert_eq!(tx.messages()[1].rule_id, 9275);
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some("TX:fruit_apple|APPLE")
        );
    }
}

#[test]
fn negated_pattern_selected_string_predicate_is_evaluated_per_candidate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9280,phase:1,pass,nolog,setvar:TX.fruit_apple=POMELO,setvar:TX.fruit_pear=PEAR\"\n",
            "SecRule TX:/^fruit_/ \"!@streq POMELO\" \"id:9281,phase:1,pass,log,msg:'mixed',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
            "SecRule TX:/^fruit_absent$/ \"!@streq POMELO\" \"id:9282,phase:1,pass,log,msg:'absent'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 9281);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("TX:fruit_pear|PEAR")
    );
}

#[test]
fn mixed_negated_selection_uses_last_qualifying_candidate_for_messages_and_actions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9283,phase:1,pass,nolog,setvar:TX.label_a=UGLI,setvar:TX.label_m=CITRON,setvar:TX.label_z=TANGELO\"\n",
            "SecRule TX:/^label_/ \"!@streq CITRON\" \"id:9284,phase:1,pass,log,msg:'static',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.n=%{MATCHED_VAR_NAME},setvar:TX.v=%{MATCHED_VAR}\"\n",
            "SecRule TX:/^label_/ \"!@streq %{REQUEST_METHOD}\" \"id:9285,phase:1,pass,log,msg:'dynamic',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.n=%{MATCHED_VAR_NAME},setvar:TX.v=%{MATCHED_VAR}\"\n",
            "SecRule TX:n \"@streq TX:label_z\" \"id:9286,phase:1,pass,log,msg:'name witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
            "SecRule TX:v \"@streq TANGELO\" \"id:9287,phase:1,pass,log,msg:'value witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(b"UGLI", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [9284, 9285, 9286, 9287]
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("TX:label_z|TANGELO")
    );
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("TX:label_z|TANGELO")
    );
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("TX:n|TX:label_z"));
    assert_eq!(tx.messages()[3].logdata.as_deref(), Some("TX:v|TANGELO"));
}

#[test]
fn negated_selected_candidate_predicate_and_actions_run_in_request_body_phase() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9288,phase:1,pass,nolog,setvar:TX.label_a=POMELO,setvar:TX.label_m=CITRON,setvar:TX.label_z=TANGELO\"\n",
            "SecRule TX:/^label_/ \"!@streq CITRON\" \"id:9289,phase:2,pass,log,msg:'phase two',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}',setvar:TX.n=%{MATCHED_VAR_NAME},setvar:TX.v=%{MATCHED_VAR}\"\n",
            "SecRule TX:n \"@streq TX:label_z\" \"id:9290,phase:2,pass,log,msg:'phase two name witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
            "SecRule TX:v \"@streq TANGELO\" \"id:9291,phase:2,pass,log,msg:'phase two value witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
            "SecRule TX:/^missing_/ \"!@streq CITRON\" \"id:9292,phase:2,pass,log,msg:'absent control'\"\n",
            "SecRule TX:/^label_/ \"@streq DRAGONFRUIT\" \"id:9293,phase:2,pass,log,msg:'positive wrong control'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(b"UGLI", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(
        tx.messages().is_empty(),
        "phase-two rules must not run early"
    );
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [9289, 9290, 9291]
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("TX:label_z|TANGELO")
    );
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("TX:n|TX:label_z"));
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("TX:v|TANGELO"));
}

#[test]
fn pattern_selected_empty_tx_member_is_distinct_from_absent_selector() {
    let empty = Engine
        .load("SecRuleEngine On\nSecRule TX:/^fruit_empty$/ \"@streq %{TX.not_present}\" \"id:9268,phase:1,deny,status:427\"\n")
        .unwrap();
    let mut present = empty.transaction(Request::with_uri(b"GET", b"/"));
    present.tx_set("fruit_empty", b"").unwrap();
    assert_eq!(
        present.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 427,
            rule_id: 9268
        }
    );
    assert_eq!(present.tx_get("fruit_empty").unwrap(), Some(b"".as_slice()));
    assert_eq!(present.tx_get("not_present").unwrap(), None);

    let absent = Engine
        .load("SecRuleEngine On\nSecRule TX:/^fruit_missing$/ \"@streq %{TX.not_present}\" \"id:9269,phase:1,deny,status:428\"\n")
        .unwrap();
    let mut missing = absent.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn empty_pattern_selection_keeps_non_string_negation_semantics() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule TX:/^fruit_missing$/ \"!@gt 0\" \"id:9267,phase:1,pass,log,msg:'existing numeric negation'\"\n",
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 9267);
}

#[test]
fn negated_pattern_selected_tx_regex_matches_a_concrete_nonmatching_value() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9290,phase:1,pass,nolog,setvar:TX.fruit_apple=APPLE,setvar:TX.fruit_pear=PEAR\"\n",
            "SecRule TX:/^fruit_/ \"!@rx ^APPLE$\" \"id:9291,phase:1,pass,log,msg:'selected',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 9291);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("TX:fruit_pear|PEAR")
    );
}

#[test]
fn negated_pattern_selected_tx_regex_capture_probe_fruit() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:9300,phase:1,pass,nolog,setvar:TX.fruit_apple=apple,setvar:TX.fruit_pear=pear\"\n",
        "SecRule TX:/^fruit_/ \"!@rx ^(kiwi)$\" \"id:9301,phase:1,pass,log,capture,msg:'negated selector',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}|%{TX.0}|%{TX.1}',setvar:TX.selected=%{MATCHED_VAR_NAME}\"\n",
        "SecRule TX:1 \"@streq kiwi\" \"id:9302,phase:2,pass,log,msg:'capture witness',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        "SecRule TX:selected \"@streq TX:fruit_pear\" \"id:9303,phase:2,pass,log,msg:'selected witness'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("TX:fruit_pear|pear||")
    );
    assert_eq!(
        tx.tx_get("selected").unwrap(),
        Some(b"TX:fruit_pear".as_slice())
    );
    assert_eq!(tx.tx_get("1").unwrap(), None);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[1].rule_id, 9303);
}

#[test]
fn pattern_selected_tx_regex_without_capture_preserves_previous_capture() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:208810,phase:1,pass,nolog,setvar:TX.orchard_11=GUAVA\"\n",
        "SecRule REQUEST_METHOD \"@rx ^(APRICOT|GUAVA)$\" \"id:208811,phase:1,pass,log,capture,msg:'seed',logdata:'%{TX.0}|%{TX.1}'\"\n",
        "SecRule TX:/^orchard_/ \"@rx ^(GUAVA)$\" \"id:208812,phase:1,pass,log,msg:'selected without capture',logdata:'%{TX.0}|%{TX.1}'\"\n",
        "SecRule TX:1 \"@streq APRICOT\" \"id:208813,phase:2,pass,log,msg:'prior capture remains',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        "SecRule TX:1 \"@streq GUAVA\" \"id:208814,phase:2,pass,log,msg:'capture not published'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"APRICOT", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("APRICOT|APRICOT"));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[2].rule_id, 208813);
    assert_eq!(tx.messages()[2].logdata.as_deref(), Some("TX:1|APRICOT"));
}

#[test]
fn pattern_selected_tx_regex_miss_does_not_publish_candidate_capture() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:208820,phase:1,pass,nolog,setvar:TX.orchard_11=PEAR\"\n",
        "SecRule REQUEST_METHOD \"@rx ^(APRICOT|GUAVA)$\" \"id:208821,phase:1,pass,log,capture,msg:'seed',logdata:'%{TX.0}|%{TX.1}'\"\n",
        "SecRule TX:/^orchard_/ \"@rx ^(GUAVA)$\" \"id:208822,phase:1,pass,log,capture,msg:'not selected',logdata:'%{TX.0}|%{TX.1}'\"\n",
        "SecRule TX:1 \"@streq APRICOT\" \"id:208823,phase:2,pass,log,msg:'prior capture remains',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
        "SecRule TX:1 \"@streq PEAR\" \"id:208824,phase:2,pass,log,msg:'miss capture not published'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"APRICOT", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[1].rule_id, 208823);
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("TX:1|APRICOT"));
}

#[test]
fn absent_pattern_selected_tx_regex_does_not_replace_capture() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@rx ^(APRICOT|GUAVA)$\" \"id:208830,phase:1,pass,log,capture,msg:'seed',logdata:'%{TX.0}|%{TX.1}'\"\n",
        "SecRule TX:/^missing_/ \"@rx ^(GUAVA)$\" \"id:208831,phase:1,pass,log,capture,msg:'absent',logdata:'%{TX.0}|%{TX.1}'\"\n",
        "SecRule TX:1 \"@streq APRICOT\" \"id:208832,phase:2,pass,log,msg:'prior capture remains',logdata:'%{MATCHED_VAR_NAME}|%{MATCHED_VAR}'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"APRICOT", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[1].rule_id, 208832);
    assert_eq!(tx.messages()[1].logdata.as_deref(), Some("TX:1|APRICOT"));
}

#[test]
fn tx_gm_selector_positive_and_negated_controls_preserve_selected_context() {
    for (order, singleton) in [(false, false), (true, false), (false, true)] {
        let declarations = if singleton {
            "SecAction \"id:9310,phase:1,pass,nolog,setvar:TX.mango=kiwi\"\n"
        } else if order {
            "SecAction \"id:9310,phase:1,pass,nolog,setvar:TX.mango=kiwi,setvar:TX.grape=plum\"\n"
        } else {
            "SecAction \"id:9310,phase:1,pass,nolog,setvar:TX.grape=plum,setvar:TX.mango=kiwi\"\n"
        };
        for (op, expected, id) in [
            ("!@rx ^(kiwi)$", "TX:grape|plum", 9311),
            ("@rx ^(kiwi)$", "TX:mango|kiwi", 9312),
        ] {
            let rule = format!(
                "SecRule TX:/^[gm]/ \"{op}\" \"id:{id},phase:1,pass,log,capture,msg:'selector',logdata:'%{{MATCHED_VAR_NAME}}|%{{MATCHED_VAR}}|%{{TX.0}}|%{{TX.1}}',setvar:TX.selected=%{{MATCHED_VAR_NAME}}\"\nSecRule TX:selected \"@streq {name}\" \"id:{},phase:2,pass,log,msg:'readback'\"\n",
                id + 10,
                name = expected.split('|').next().unwrap()
            );
            let rules = Engine
                .load(&format!("SecRuleEngine On\n{declarations}{rule}"))
                .unwrap();
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            let should_match = !singleton || !op.starts_with("!");
            assert_eq!(
                tx.messages().len(),
                usize::from(should_match),
                "order={order} singleton={singleton} op={op}"
            );
            if !should_match {
                continue;
            }
            let capture = if op.starts_with("!") {
                "||"
            } else {
                "|kiwi|kiwi"
            };
            assert_eq!(
                tx.messages()[0].logdata.as_deref(),
                Some(format!("{expected}{capture}").as_str())
            );
            assert_eq!(
                tx.tx_get("selected").unwrap(),
                Some(expected.split('|').next().unwrap().as_bytes())
            );
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(tx.messages()[1].rule_id, id + 10);
        }
    }
}
