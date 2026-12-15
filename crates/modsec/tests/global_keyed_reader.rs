use modsec::{Engine, Outcome, Request};

#[test]
fn global_key_selection_survives_phase_boundary_and_is_transaction_local() {
    use modsec::collections::GlobalCollection;
    let state = GlobalCollection::new();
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
