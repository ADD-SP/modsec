use modsec::{Engine, Outcome, Request};

#[test]
fn initcol_global_binding_takes_effect_after_the_current_action_list() {
    use modsec::collections::GlobalCollection;

    for actions in [
        "initcol:global=fruit,setvar:GLOBAL.label=seed",
        "setvar:GLOBAL.label=seed,initcol:global=fruit",
    ] {
        let state = GlobalCollection::new();
        let host = state.bind();
        host.set_for("fruit", "label", b"Tamarind".to_vec())
            .unwrap();
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:217300,phase:1,pass,nolog,{actions}\"\nSecRule GLOBAL.label \"@streq Tamarind\" \"id:217301,phase:1,pass,log,msg:'bound-value',logdata:'%{{MATCHED_VAR}}'\"\nSecRule GLOBAL.label \"@streq seed\" \"id:217302,phase:1,pass,log,msg:'new-value'\"\n"
            ))
            .unwrap()
            .with_global_state(&state);

        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages: Vec<_> = tx
            .messages()
            .iter()
            .filter_map(|message| message.message.as_deref())
            .collect();
        assert_eq!(messages, ["bound-value"]);
        assert_eq!(
            host.get_for("fruit", "label").unwrap(),
            Some(b"Tamarind".to_vec())
        );
        assert_eq!(host.get_for("", "label").unwrap(), Some(b"seed".to_vec()));
    }
}

#[test]
fn global_key_selection_survives_phase_boundary_and_is_transaction_local() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
    state
        .bind()
        .create_for("fruit", "label", Vec::<u8>::new())
        .unwrap();
    let host = state.bind();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217100,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecAction \"id:217101,phase:1,setvar:GLOBAL.label=apple,pass,nolog\"\n",
            "SecRule GLOBAL.label \"@streq apple\" \"id:217102,phase:2,deny,status:430,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&state);

    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        first.process_request_body().unwrap(),
        Outcome::Deny {
            status: 430,
            rule_id: 217102
        }
    );

    // A new transaction has no selected key, even though the collection data
    // exists in the shared store. Its phase-2 miss must not mutate that data.
    let before = host.get_for("fruit", "label").unwrap();
    let reader = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule GLOBAL.label \"@streq apple\" \"id:217103,phase:2,deny,status:431,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&state);
    let mut fresh = reader.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(host.get_for("fruit", "label").unwrap(), before);
}

#[test]
fn phase_two_reinitialization_keeps_same_key_and_replaces_with_different_key() {
    use modsec::collections::GlobalCollection;

    for (phase_two_key, expected_status) in [("fruit", 432), ("berry", 433)] {
        let state = GlobalCollection::new();
        let host = state.bind();
        host.set_for("fruit", "label", b"apple".to_vec()).unwrap();
        host.set_for("berry", "label", b"apple".to_vec()).unwrap();
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:217110,phase:1,initcol:global=fruit,pass,nolog\"\nSecAction \"id:217111,phase:2,initcol:global={phase_two_key},pass,nolog\"\nSecRule GLOBAL.label \"@streq apple\" \"id:217112,phase:2,deny,status:{expected_status},nolog\"\n"
            ))
            .unwrap()
            .with_global_state(&state);
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: expected_status,
                rule_id: 217112
            }
        );
    }
}

#[test]
fn explicit_global_state_is_shared_across_rulesets_and_host_operations() {
    use modsec::collections::GlobalCollection;

    let state = GlobalCollection::new();
    let host = state.bind();
    host.set_for("fruit", "label", b"apple".to_vec()).unwrap();
    let source = |id: u32| {
        format!(
            "SecRuleEngine On\nSecAction \"id:{id},phase:1,initcol:global=fruit,pass,nolog\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:{},phase:1,pass,nolog,setvar:GLOBAL.label=pear\"\nSecRule GLOBAL.label \"@streq apple\" \"id:{},phase:1,deny,status:403\"\n",
            id + 2,
            id + 1
        )
    };
    let rules_a = Engine
        .load(&source(217000))
        .unwrap()
        .with_global_state(&state);
    let rules_b = Engine
        .load(&source(217002))
        .unwrap()
        .with_global_state(&state);

    for rules in [&rules_a, &rules_b] {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: if std::ptr::eq(rules, &rules_a) {
                    217001
                } else {
                    217003
                }
            }
        );
    }

    // An already-created transaction sees ordinary updates through its original
    // state binding, even while callers use a different immutable ruleset.
    let mut old = rules_a.transaction(Request::new("GET"));
    let mut writer = rules_b.transaction(Request::new("POST"));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"pear".to_vec())
    );

    // Rebind a replacement ruleset to a different handle before processing the
    // transaction created under rules_a. The two values deliberately produce
    // opposite outcomes, proving the old transaction retained handle A.
    let other_state = GlobalCollection::new();
    let replacement = Engine.load(&source(217004)).unwrap();
    let replacement = replacement.with_global_state(&other_state);
    let other_host = other_state.bind();
    other_host
        .set_for("fruit", "label", b"apple".to_vec())
        .unwrap();
    assert_eq!(
        other_host.get_for("fruit", "label").unwrap(),
        Some(b"apple".to_vec())
    );
    let mut other = replacement.transaction(Request::new("GET"));
    assert_eq!(
        other.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 217005
        }
    );
    assert_eq!(old.process_request_headers().unwrap(), Outcome::Continue);
    let mut fresh = rules_b.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    let mut same_handle = replacement.transaction(Request::new("GET"));
    assert_eq!(
        same_handle.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 217005
        }
    );
    let default = Engine.load(&source(217006)).unwrap();
    let mut independent = default.transaction(Request::new("GET"));
    assert_eq!(
        independent.process_request_headers().unwrap(),
        Outcome::Continue
    );
    drop(old);
}

#[test]
fn global_dotted_and_colon_readers_share_engine_collection_across_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9980,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9981,phase:1,pass,nolog,setvar:GLOBAL.color=red\"\n",
            "SecRule GLOBAL.color \"@streq red\" \"id:9982,phase:1,deny,status:418\"\n",
            "SecRule GLOBAL:color \"@streq red\" \"id:9983,phase:1,deny,status:419\"\n",
        ))
        .unwrap();

    let mut write = rules.transaction(Request::new("POST"));
    assert_eq!(
        write.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9982
        }
    );

    let mut dotted = rules.transaction(Request::new("GET"));
    assert_eq!(
        dotted.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 9982,
        }
    );

    let colon_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:9984,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:9985,phase:1,pass,nolog,setvar:GLOBAL.color=red\"\n",
            "SecRule GLOBAL:color \"@streq red\" \"id:9986,phase:1,deny,status:419\"\n",
        ))
        .unwrap();
    let mut writer = colon_rules.transaction(Request::new("POST"));
    assert_eq!(
        writer.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 9986
        }
    );
    let mut reader = colon_rules.transaction(Request::new("GET"));
    assert_eq!(
        reader.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 9986,
        }
    );
}

#[test]
fn global_colon_setvar_matches_modsecurity_colon_conf_across_transactions() {
    // Exact rule text from the independent #142 reproduction fixture.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:215000,phase:1,initcol:global=demo,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:215001,phase:1,setvar:GLOBAL:name=apple,pass,nolog\"\n",
            "SecRule GLOBAL:name \"@streq apple\" \"id:215002,phase:1,deny,status:403,msg:'GLOBAL colon matched'\"\n",
        ))
        .unwrap();
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 215002
            }
        );
    }
}

#[test]
fn global_assignment_rhs_reads_same_key_without_mutating_source() {
    use modsec::collections::GlobalCollection;

    let globals = GlobalCollection::new();
    let host = globals.bind();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217100,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:217101,phase:1,pass,nolog,setvar:GLOBAL.label=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:217102,phase:1,pass,nolog,setvar:GLOBAL.saved=%{GLOBAL.label}\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:217103,phase:1,pass,nolog,setvar:GLOBAL.label=plum\"\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:217106,phase:1,pass,nolog,setvar:GLOBAL.frame=left[%{GLOBAL.missing}]right\"\n",
            "SecRule GLOBAL.saved \"@streq pear\" \"id:217104,phase:1,deny,status:421\"\n",
            "SecRule GLOBAL.label \"@streq plum\" \"id:217105,phase:1,deny,status:422\"\n",
        ))
        .unwrap()
        .with_global_state(&globals);

    let mut writer = rules.transaction(Request::new("POST"));
    assert_eq!(
        writer.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 217104
        }
    );
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"plum".to_vec())
    );
    assert_eq!(
        host.get_for("fruit", "saved").unwrap(),
        Some(b"pear".to_vec())
    );

    let mut missing = rules.transaction(Request::new("PUT"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 217104
        }
    );
    assert_eq!(
        host.get_for("fruit", "frame").unwrap(),
        Some(b"left[]right".to_vec())
    );

    let mut fresh_same_key = rules.transaction(Request::new("GET"));
    assert_eq!(
        fresh_same_key.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 217104
        }
    );
    assert_eq!(
        host.get_for("fruit", "saved").unwrap(),
        Some(b"pear".to_vec())
    );

    // Select a different key through the same collection binding. A miss must
    // not read fruit's label or change fruit's stored values.
    let other_key_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217110,phase:1,initcol:global=fruit-other,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:217111,phase:1,pass,nolog,setvar:GLOBAL.saved=%{GLOBAL.label}\"\n",
        ))
        .unwrap()
        .with_global_state(&globals);
    let mut fresh_other_key = other_key_rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh_other_key.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        host.get_for("fruit-other", "saved").unwrap(),
        Some(Vec::new())
    );
    assert_eq!(
        host.get_for("fruit", "saved").unwrap(),
        Some(b"pear".to_vec())
    );

    // Revisit the original key after selecting fruit-other in a separate
    // transaction and verify its source and copied value remain intact.
    let mut revisit_fruit = rules.transaction(Request::new("GET"));
    assert_eq!(
        revisit_fruit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 217104
        }
    );
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"plum".to_vec())
    );
    assert_eq!(
        host.get_for("fruit", "saved").unwrap(),
        Some(b"pear".to_vec())
    );
}

#[test]
fn malformed_global_assignment_macro_remains_a_typed_transaction_error() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217120,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:217121,phase:1,pass,nolog,setvar:GLOBAL.copy=%{GLOBAL.bad-name}\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::InvalidMacro(_)
        ))
    ));
}

#[test]
fn malformed_macro_names_in_global_assignment_are_typed_load_errors() {
    for reference in ["%{TX.}", "%{UNRECOGNIZED.quince}"] {
        let source = format!(
            "SecRuleEngine On\nSecAction \"id:217122,phase:1,initcol:global=fruit,pass,nolog\"\nSecAction \"id:217123,phase:1,pass,nolog,setvar:GLOBAL.copy={reference}\"\n"
        );
        let error = Engine.load(&source).unwrap_err();
        assert!(error.to_string().contains("GLOBAL assignment macro"));
        assert_eq!(error.line(), 3);
    }

    // A supported built-in macro in the assignment context remains accepted.
    assert!(
        Engine
            .load(concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:217124,phase:1,initcol:global=fruit,pass,nolog\"\n",
                "SecAction \"id:217125,phase:1,pass,nolog,setvar:GLOBAL.copy=%{REQUEST_METHOD}\"\n",
            ))
            .is_ok()
    );
    // Ordinary retained messages reject an unrecognized bare scalar at load;
    // dotted dynamic references remain outside this narrow validation.
    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217126,phase:1,pass,nolog,msg:'%{UNRECOGNIZED}'\"\n",
        ))
        .unwrap_err();
    assert_eq!(error.line(), 2);
    assert!(
        error
            .to_string()
            .contains("unknown retained-text macro family")
    );
}

#[test]
fn ordinary_setvar_unset_deletes_only_the_bound_global_member() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
    let host = state.bind();
    host.set_for("fruit", "label", b"seed".to_vec()).unwrap();
    host.set_for("fruit", "other", b"keep".to_vec()).unwrap();
    host.set_for("vehicle", "label", b"isolated".to_vec())
        .unwrap();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217100,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:217101,phase:1,pass,nolog,setvar:!GLOBAL.label\"\n",
        "SecRule GLOBAL.label \"@streq seed\" \"id:217102,phase:1,deny,status:403\"\n",
    )).unwrap().with_global_state(&state);
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(host.get_for("fruit", "label").unwrap(), None);
    assert_eq!(
        host.get_for("fruit", "other").unwrap(),
        Some(b"keep".to_vec())
    );
    assert_eq!(
        host.get_for("vehicle", "label").unwrap(),
        Some(b"isolated".to_vec())
    );
    let mut nonmatch = rules.transaction(Request::new("GET"));
    assert_eq!(
        nonmatch.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn global_unset_transitions_preserve_other_state_and_are_repeatable() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
    let host = state.bind();
    host.set_for("fruit", "label", b"pear".to_vec()).unwrap();
    host.set_for("fruit", "other", b"untouched".to_vec())
        .unwrap();
    host.set_for("other-fruit", "label", b"plum".to_vec())
        .unwrap();
    let unset = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217200,phase:1,initcol:global=fruit,pass,nolog,setvar:TX.local=preserved\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:217201,phase:1,pass,nolog,setvar:!GLOBAL.label\"\n",
    )).unwrap().with_global_state(&state);
    let assign = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217210,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq ASSIGN\" \"id:217211,phase:1,pass,nolog,setvar:GLOBAL.label=apple\"\n",
    )).unwrap().with_global_state(&state);
    for method in ["DELETE", "DELETE"] {
        let mut tx = unset.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(host.get_for("fruit", "label").unwrap(), None);
        assert_eq!(
            host.get_for("fruit", "other").unwrap(),
            Some(b"untouched".to_vec())
        );
        assert_eq!(
            host.get_for("other-fruit", "label").unwrap(),
            Some(b"plum".to_vec())
        );
    }
    // An absent member stays absent; a new transaction initialized to the same
    // key sees that absence while a distinct key retains its own value.
    let mut same = unset.transaction(Request::new("GET"));
    assert_eq!(same.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(host.get_for("fruit", "label").unwrap(), None);
    let distinct = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217220,phase:1,initcol:global=other-fruit,pass,nolog\"\n",
            "SecRule GLOBAL.label \"@streq plum\" \"id:217221,phase:1,deny,status:403\"\n",
        ))
        .unwrap()
        .with_global_state(&state);
    let mut other = distinct.transaction(Request::new("GET"));
    assert_eq!(
        other.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 217221
        }
    );
    let mut writer = assign.transaction(Request::new("ASSIGN"));
    assert_eq!(writer.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"apple".to_vec())
    );
    let readback = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217240,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule GLOBAL.label \"@streq apple\" \"id:217241,phase:1,deny,status:403\"\n",
        ))
        .unwrap()
        .with_global_state(&state);
    let mut check_tx = readback.transaction(Request::new("GET"));
    assert_eq!(
        check_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 217241
        }
    );
}

#[test]
fn global_unset_invalid_member_is_load_error_without_mutation() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
    let host = state.bind();
    host.set_for("fruit", "label", b"keep".to_vec()).unwrap();
    let invalid = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217230,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:217231,phase:1,pass,nolog,setvar:!GLOBAL.\"\n",
    )).unwrap().with_global_state(&state);
    let mut tx = invalid.transaction(Request::new("DELETE"));
    assert!(tx.process_request_headers().is_err());
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"keep".to_vec())
    );
}

#[test]
fn global_setvar_in_chain_is_visible_to_child_only_after_starter_matches() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217110,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:217111,phase:1,pass,nolog,chain,setvar:GLOBAL.starter=apple\"\n",
        "SecRule GLOBAL.starter \"@streq apple\" \"setvar:GLOBAL.child=pear\"\n",
    )).unwrap().with_global_state(&state);
    let mut matched = rules.transaction(Request::new("POST"));
    assert_eq!(
        matched.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut missed = rules.transaction(Request::new("GET"));
    assert_eq!(missed.process_request_headers().unwrap(), Outcome::Continue);
    let read = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:217112,phase:1,initcol:global=fruit,pass,nolog\"\n",
            "SecRule GLOBAL.starter \"@streq apple\" \"id:217113,phase:1,deny,status:431,nolog\"\n",
            "SecRule GLOBAL.child \"@streq pear\" \"id:217114,phase:1,deny,status:432,nolog\"\n",
        ))
        .unwrap()
        .with_global_state(&state);
    let mut tx = read.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 217113
        }
    );
}

#[test]
fn global_chain_assignments_follow_each_matching_member_without_duplicate_dispatch() {
    use modsec::collections::GlobalCollection;

    let state = GlobalCollection::new();
    let host = state.bind();
    host.set_for("fruit", "child", b"unset".to_vec()).unwrap();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217250,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:217251,phase:1,pass,nolog,chain,setvar:GLOBAL.starter=apple\"\n",
        "SecRule GLOBAL.starter \"@streq apple\" \"setvar:GLOBAL.child=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:217253,phase:1,pass,nolog,setvar:GLOBAL.final=plum\"\n",
        // The last chain link misses; the already-matched child assignment
        // remains visible to this independent rule during the same pass.
        "SecRule GLOBAL.child \"@streq pear\" \"id:217252,phase:1,pass,log,msg:'child marker observed'\"\n",
    )).unwrap().with_global_state(&state);

    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        host.get_for("fruit", "starter").unwrap(),
        Some(b"apple".to_vec())
    );
    assert_eq!(
        host.get_for("fruit", "child").unwrap(),
        Some(b"pear".to_vec())
    );
    assert_eq!(host.get_for("fruit", "final").unwrap(), None);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("child marker observed")
    );

    // A fresh GET misses the starter and therefore cannot dispatch either
    // chain-member assignment or the independent marker rule.
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages().len(), 1);
    assert_eq!(
        host.get_for("fruit", "starter").unwrap(),
        Some(b"apple".to_vec())
    );
    assert_eq!(
        host.get_for("fruit", "child").unwrap(),
        Some(b"pear".to_vec())
    );

    let empty_state = GlobalCollection::new();
    let empty_host = empty_state.bind();
    let empty_rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217260,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:217261,phase:1,pass,nolog,chain,setvar:GLOBAL.starter=apple\"\n",
        "SecRule GLOBAL.starter \"@streq apple\" \"setvar:GLOBAL.child=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:217262,phase:1,pass,nolog,setvar:GLOBAL.final=plum\"\n",
        "SecRule GLOBAL.child \"@streq pear\" \"id:217263,phase:1,pass,log,msg:'child marker observed'\"\n",
    )).unwrap().with_global_state(&empty_state);
    let mut starter_miss = empty_rules.transaction(Request::new("GET"));
    assert_eq!(
        starter_miss.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(starter_miss.messages().is_empty());
    assert_eq!(empty_host.get_for("fruit", "starter").unwrap(), None);
    assert_eq!(empty_host.get_for("fruit", "child").unwrap(), None);
}

#[test]
fn global_delete_on_matched_chain_member_survives_later_link_miss() {
    use modsec::collections::GlobalCollection;

    let state = GlobalCollection::new();
    let host = state.bind();
    host.set_for("fruit", "label", b"apple".to_vec()).unwrap();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217270,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:217271,phase:1,pass,nolog,chain\"\n",
        "SecRule GLOBAL.label \"@streq apple\" \"setvar:!GLOBAL.label,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:217272,phase:1,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:217273,phase:1,pass,log,msg:'post-chain reader reached'\"\n",
    )).unwrap().with_global_state(&state);

    let mut starter_miss = rules.transaction(Request::new("GET"));
    assert_eq!(
        starter_miss.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(starter_miss.messages().is_empty());
    assert_eq!(
        host.get_for("fruit", "label").unwrap(),
        Some(b"apple".to_vec())
    );

    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(host.get_for("fruit", "label").unwrap(), None);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("post-chain reader reached")
    );
}

#[test]
fn global_expirevar_namespace_is_case_sensitive_and_does_not_skip_later_actions() {
    use modsec::collections::GlobalCollection;

    for (expiry_action, expected) in [
        ("expirevar:GLOBAL.positive=0", Some(b"apple".as_slice())),
        ("expirevar:global.positive=0", None),
    ] {
        let state = GlobalCollection::new();
        let host = state.bind();
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:124701,phase:1,pass,nolog,initcol:global=fruit\"\nSecAction \"id:124702,phase:1,pass,nolog,setvar:GLOBAL.positive=apple,{expiry_action},setvar:GLOBAL.baseline=apple\"\n"
            ))
            .unwrap()
            .with_global_state(&state);
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            host.get_for("fruit", "positive").unwrap(),
            expected.map(ToOwned::to_owned)
        );
        assert_eq!(
            host.get_for("fruit", "baseline").unwrap(),
            Some(b"apple".to_vec())
        );
    }
}

#[test]
fn global_expiry_original_two_second_sequence_keeps_uppercase_value() {
    use modsec::collections::GlobalCollection;
    use std::time::Duration;

    let state = GlobalCollection::new();
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecRule REQUEST_URI \"@streq /seed\" \"id:812301,phase:1,pass,nolog,setvar:GLOBAL.positive=apple,expirevar:GLOBAL.positive=2,setvar:GLOBAL.baseline=apple\"\n\
             SecRule GLOBAL:positive \"@streq apple\" \"id:812303,phase:1,pass,log,msg:'positive-apple',logdata:'value=%{GLOBAL.positive}'\"\n\
             SecRule GLOBAL:baseline \"@streq apple\" \"id:812304,phase:1,pass,log,msg:'baseline-apple',logdata:'value=%{GLOBAL.baseline}'\"\n",
        )
        .unwrap()
        .with_global_state(&state);

    for uri in ["/seed", "/read"] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let labels: Vec<_> = tx
            .messages()
            .iter()
            .filter_map(|m| m.message.as_deref())
            .collect();
        assert!(labels.contains(&"positive-apple"));
        assert!(labels.contains(&"baseline-apple"));
    }
    std::thread::sleep(Duration::from_millis(2500));
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/read-after-natural-wait"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let labels: Vec<_> = tx
        .messages()
        .iter()
        .filter_map(|m| m.message.as_deref())
        .collect();
    assert!(labels.contains(&"positive-apple"));
    assert!(labels.contains(&"baseline-apple"));
}

#[test]
fn global_member_count_numeric_equality_tracks_presence_and_empty_values() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:217130,phase:1,initcol:global=fruit,pass,nolog\"\n",
        "SecRule &GLOBAL:label \"@eq 0\" \"id:217131,phase:1,pass,log,msg:'absent-count-zero'\"\n",
        "SecAction \"id:217136,phase:1,setvar:GLOBAL.label=%{GLOBAL.missing},pass,nolog\"\n",
        "SecRule &GLOBAL:label \"@eq 1\" \"id:217133,phase:1,pass,log,msg:'empty-is-present'\"\n",
        "SecAction \"id:217134,phase:1,setvar:!GLOBAL.label,pass,nolog\"\n",
        "SecRule &GLOBAL:label \"@eq 0\" \"id:217135,phase:1,pass,log,msg:'unset-count-zero'\"\n",


    )).unwrap().with_global_state(&state);
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    assert!(messages.iter().any(|m| {
        m.message
            .as_deref()
            .unwrap_or("")
            .contains("absent-count-zero")
    }));
    assert!(messages.iter().any(|m| {
        m.message
            .as_deref()
            .unwrap_or("")
            .contains("empty-is-present")
    }));
    assert!(messages.iter().any(|m| {
        m.message
            .as_deref()
            .unwrap_or("")
            .contains("unset-count-zero")
    }));
    assert_eq!(state.bind().get_for("fruit", "label").unwrap(), None);
}
