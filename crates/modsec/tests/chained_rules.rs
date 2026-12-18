use modsec::{Engine, Observer, Outcome, PhaseEvent, Request, TxAssignment};
use std::sync::{Arc, Mutex};

#[test]
fn measured_default_action_boundary_fixtures_preserve_chain_members() {
    let cases = [
        (
            include_str!(
                "../../../verification/gaps/evidence/CHAIN-DEFAULT-DIRECTIVE-BOUNDARY-001/public-quoted.conf"
            ),
            [
                (
                    b"fruit=quince&child=lime".as_slice(),
                    Some(b"quince-lime-kiwi".as_slice()),
                ),
                (
                    b"fruit=quince&child=apple".as_slice(),
                    Some(b"quince-kiwi".as_slice()),
                ),
                (
                    b"fruit=apple&child=lime".as_slice(),
                    Some(b"-kiwi".as_slice()),
                ),
                (b"".as_slice(), Some(b"-kiwi".as_slice())),
            ],
        ),
        (
            include_str!(
                "../../../verification/gaps/evidence/CHAIN-DEFAULT-DIRECTIVE-BOUNDARY-001/public-reduction.conf"
            ),
            [
                (
                    b"fruit=quince&child=lime".as_slice(),
                    Some(b"quince-lime".as_slice()),
                ),
                (
                    b"fruit=quince&child=apple".as_slice(),
                    Some(b"quince".as_slice()),
                ),
                (b"fruit=apple&child=lime".as_slice(), None),
                (b"".as_slice(), None),
            ],
        ),
    ];
    for (source, transactions) in cases {
        let rules = Engine.load(source).expect("measured fixture loads");
        for (query, expected) in transactions {
            let uri = format!("/fruit?{}", String::from_utf8_lossy(query));
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("order").unwrap(), expected);
        }
    }
}

#[test]
fn issue_2423_case_four_chain_setvar_is_visible_to_tx_regex_continuation() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"phase:2,setvar:'tx.header_name_%{TX.0}=/%{TX.0}/',deny,t:lowercase,capture,id:500065,msg:'Illegal header [%{MATCHED_VAR}]',logdata:'Restricted header detected: %{MATCHED_VAR}',chain\"\n",
        "SecRule TX:/^header_name_/ \"@within /name1/restricted/name3/\" \"status:437\"\n"
    )).expect("issue 2423 rules load");
    let headers = [
        modsec::Header {
            name: b"Restricted",
            value: b"attack",
        },
        modsec::Header {
            name: b"Other",
            value: b"Value",
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 437,
            rule_id: 500065
        }
    );
}

#[test]
fn default_action_between_chain_members_preserves_chain() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7991,phase:1,pass,nolog,chain\"\n",
            "SecDefaultAction \"phase:1,pass,log,msg:'default fruit'\"\n",
            "SecRule TX:FRUIT \"@streq apple\" \"setvar:TX.result=pear\"\n",
        ))
        .unwrap();

    let mut matching = rules.transaction(Request::new("POST"));
    matching.tx_set("FRUIT", b"apple").unwrap();
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(matching.tx_get("result").unwrap(), Some(&b"pear"[..]));

    let mut missed = rules.transaction(Request::new("POST"));
    missed.tx_set("FRUIT", b"plum").unwrap();
    assert_eq!(missed.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(missed.tx_get("result").unwrap(), None);
}

#[derive(Debug, Default, Clone)]
struct AssignmentObserver(Arc<Mutex<Vec<ObservedAssignment>>>);

type ObservedAssignment = (Option<u64>, String, Vec<u8>);

impl Observer for AssignmentObserver {
    fn on_tx_assignment(&self, event: TxAssignment<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.rule_id, event.name.to_owned(), event.value.to_vec()));
    }

    fn on_phase(&self, _event: PhaseEvent) {}
}

#[test]
fn terminal_actions_run_only_when_all_chain_members_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7001,phase:1,deny,status:451,chain\"\n",
            "SecRule TX:READY \"@streq yes\" \"msg:chain\"\n"
        ))
        .unwrap();

    let mut full = rules.transaction(Request::new("POST"));
    full.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        full.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 7001
        }
    );
    assert_eq!(full.messages().len(), 1);
    // The continuation supplies the missing starter message field, while the
    // retained record remains associated with the starter rule.
    assert_eq!(full.messages()[0].message.as_deref(), Some("chain"));

    let mut starter_only = rules.transaction(Request::new("POST"));
    assert_eq!(
        starter_only.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut neither = rules.transaction(Request::new("GET"));
    neither.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        neither.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn starter_disruption_and_metadata_are_conditional_on_complete_chain() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7010,phase:1,deny,status:454,log,msg:'starter msg',logdata:'starter data',chain\"\n",
        "SecRule TX:READY \"@streq yes\" \"setvar:TX.done=1,log,msg:'terminal msg'\"\n"
    )).unwrap();
    let mut incomplete = rules.transaction(Request::new("POST"));
    assert_eq!(
        incomplete.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(incomplete.messages().is_empty());
    let mut complete = rules.transaction(Request::new("POST"));
    complete.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        complete.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 454,
            rule_id: 7010
        }
    );
    assert_eq!(
        complete.messages()[0].message.as_deref(),
        Some("starter msg")
    );
    assert_eq!(
        complete.messages()[0].logdata.as_deref(),
        Some("starter data")
    );
}

#[test]
fn grouped_conditions_capture_only_on_complete_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@rx ^(POST)$\" \"id:7090,phase:1,capture,chain\"\n",
            "SecRule TX:READY \"@streq yes\" \"setvar:TX.done=%{TX.1}\"\n",
            "SecRule TX:done \"@streq POST\" \"id:7091,phase:1,deny,status:459\"\n",
        ))
        .unwrap();

    let mut failed_group = rules.transaction(Request::new("POST"));
    assert_eq!(
        failed_group.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(failed_group.tx_get("0").unwrap(), Some(b"POST".as_slice()));
    // Native v3.0.17 exposes the starter's capture to later rules even when
    // a continuation fails; the continuation's action still does not run.
    assert_eq!(failed_group.tx_get("1").unwrap(), Some(b"POST".as_slice()));
    assert_eq!(failed_group.tx_get("done").unwrap(), None);

    let mut complete_group = rules.transaction(Request::new("POST"));
    complete_group.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        complete_group.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 459,
            rule_id: 7091
        }
    );
    assert_eq!(
        complete_group.tx_get("0").unwrap(),
        Some(b"POST".as_slice())
    );
    assert_eq!(
        complete_group.tx_get("done").unwrap(),
        Some(b"POST".as_slice())
    );
}

#[test]
fn chained_member_capture_is_owned_by_the_matching_member() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7092,phase:1,pass,chain\"\n",
            "SecRule REQUEST_METHOD \"@rx ^(POST)$\" \"capture\"\n",
            "SecRule TX:1 \"@streq POST\" \"id:7093,phase:1,deny,status:460\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 460,
            rule_id: 7093
        }
    );
    assert_eq!(tx.tx_get("1").unwrap(), Some(&b"POST"[..]));
}

#[test]
fn later_matching_chain_member_replaces_prior_member_capture() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Starter \"@rx ^(apple)$\" \"id:7094,phase:1,pass,capture,chain\"\n",
            "SecRule REQUEST_HEADERS:X-Child \"@rx ^(plum)$\" \"capture,setvar:TX.child=%{TX.1}\"\n",
            "SecRule TX:child \"@streq plum\" \"id:7095,phase:1,deny,status:461\"\n",
        ))
        .unwrap();
    let headers = [
        modsec::Header {
            name: b"X-Starter",
            value: b"apple",
        },
        modsec::Header {
            name: b"X-Child",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 7095
        }
    );
    assert_eq!(tx.tx_get("child").unwrap(), Some(&b"plum"[..]));
}

#[test]
fn disruptive_actions_on_chain_children_are_rejected() {
    for action in ["deny", "pass", "block"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:7011,phase:1,pass,chain\"\nSecRule TX:X \"@streq y\" \"{action}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted child {action}");
    }
}

#[test]
fn interrupted_or_unterminated_chains_are_rejected() {
    for source in [
        // A later ordinary rule is not the observed literal-SecAction boundary.
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7002,phase:1,pass\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\"\n",
    ] {
        assert!(Engine.load(source).is_err());
    }
}

#[test]
fn completed_chain_before_action_and_later_rule_keeps_ordered_effects() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7093,phase:1,pass,chain,setvar:TX.prefix=hit\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.child=matched\"\n",
            "SecAction \"id:7094,phase:1,pass,log,msg:'action',setvar:TX.action=ran\"\n",
            "SecRule TX:action \"@streq ran\" \"id:7095,phase:1,pass,nolog,setvar:TX.after=yes\"\n",
        ))
        .unwrap();
    let groups: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].member_count, 2);
    assert_eq!(groups[1].kind, modsec::EnrolledRuleKind::SecAction);
    for (method, hit) in [("POST", true), ("GET", false)] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.tx_get("prefix").unwrap(),
            hit.then_some(b"hit".as_slice())
        );
        assert_eq!(
            tx.tx_get("child").unwrap(),
            hit.then_some(b"matched".as_slice())
        );
        assert_eq!(tx.tx_get("action").unwrap(), Some(b"ran".as_slice()));
        assert_eq!(tx.tx_get("after").unwrap(), Some(b"yes".as_slice()));
        assert_eq!(tx.messages().len(), if hit { 2 } else { 1 });
        if hit {
            assert_eq!(tx.messages()[0].rule_id, 7093);
        }
        let action_message = tx.messages().last().unwrap();
        assert_eq!(action_message.rule_id, 7094);
        assert_eq!(action_message.message.as_deref(), Some("action"));
    }
}

#[test]
fn pending_chain_crosses_actions_and_attaches_later_idless_child() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule ARGS_GET:fruit \"@streq pear\" \"id:7110,phase:1,pass,chain,log,msg:'group',setvar:TX.order=starter\"\n",
        "SecAction \"id:7111,phase:1,pass,log,msg:'action-one',setvar:TX.order=%{TX.order}-one\"\n",
        "SecAction \"id:7112,phase:1,pass,log,msg:'action-two',setvar:TX.order=%{TX.order}-two\"\n",
        "SecRule ARGS_GET:child \"@streq apple\" \"nolog,setvar:TX.order=%{TX.order}-child\"\n",
    )).unwrap();
    let groups: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(groups.len(), 3);
    assert_eq!(
        (groups[0].declared_id, groups[0].member_count),
        (Some(7110), 2)
    );
    assert_eq!(groups[1].declared_id, Some(7111));
    assert_eq!(groups[2].declared_id, Some(7112));

    for (query, expected_order, messages) in [
        (
            "fruit=pear&child=apple",
            b"starter-child-one-two".as_slice(),
            vec![7110, 7111, 7112],
        ),
        (
            "fruit=pear&child=plum",
            b"starter-one-two".as_slice(),
            vec![7111, 7112],
        ),
        (
            "fruit=plum&child=apple",
            b"-one-two".as_slice(),
            vec![7111, 7112],
        ),
    ] {
        let uri = format!("/?{query}");
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("order").unwrap(), Some(expected_order));
        assert_eq!(
            tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            messages
        );
    }
}

#[test]
fn ordinary_open_chain_before_sec_action_is_independent_and_suppressed() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7091,phase:1,pass,log,msg:'starter',chain,setvar:TX.starter=yes\"\n",
        "SecAction \"id:7092,phase:1,pass,log,msg:'action',setvar:TX.action=ran\"\n",
    );
    let rules = Engine
        .load(source)
        .expect("literal SecAction closes the textual boundary");
    let enrolled: Vec<_> = rules.enrolled_rules().collect();
    assert_eq!(enrolled.len(), 2);
    assert_eq!(enrolled[0].member_count, 1);
    assert!(enrolled[0].chain_starter);
    assert_eq!(enrolled[1].kind, modsec::EnrolledRuleKind::SecAction);
    for (method, expected) in [("POST", true), ("GET", false)] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.tx_get("starter").unwrap(),
            expected.then_some(b"yes".as_slice())
        );
        assert_eq!(tx.tx_get("action").unwrap(), Some(b"ran".as_slice()));
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].rule_id, 7092);
        assert_eq!(tx.messages()[0].message.as_deref(), Some("action"));
    }
}

#[test]
fn pending_chain_does_not_cross_component_signature() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7120,phase:1,pass,chain\"\n",
        "SecComponentSignature \"synthetic/1\"\n",
        "SecRule TX:ready \"@streq yes\" \"nolog,setvar:TX.child=attached\"\n",
    );
    let error = Engine.load(source).expect_err(
        "component signature is not an independent SecAction and must end a pending chain",
    );
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
    assert_eq!(error.line(), 4);
}

#[test]
fn terminal_chain_actions_keep_ordered_setvar_and_skip_behavior() {
    // v3.0.17 rejects a continuation without an explicit chain starter.
    let invalid = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\"\n",
        "SecRule TX:READY \"@streq yes\" \"id:7003,phase:1,pass,setvar:TX.done=1,skip:1\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7004,phase:1,deny,status:452\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7005,phase:1,deny,status:453\"\n"
    );
    assert!(Engine.load(invalid).is_err());

    // Explicit, identified chain starter has the same terminal skip effect.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7002,phase:1,pass,chain\"\n",
            "SecRule TX:READY \"@streq yes\" \"id:7003,phase:1,setvar:TX.done=1,skip:1\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7004,phase:1,deny,status:452\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7005,phase:1,deny,status:453\"\n"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 453,
            rule_id: 7005
        }
    );
    assert_eq!(tx.tx_get("done").unwrap(), Some(b"1".as_slice()));
}

#[test]
fn chain_continuation_cannot_cross_a_directive() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7006,phase:1,pass,chain\"\n",
        "SecAction \"id:7007,phase:1,pass\"\n",
        "SecRule TX:READY \"@streq yes\" \"id:7008,phase:1,deny\"\n"
    );
    assert!(Engine.load(source).is_err());
}

#[test]
fn target_update_between_chain_members_does_not_break_chain() {
    // Native v3.0.17 accepts a target-update directive between explicit
    // chain members. It configures the starter; it is not an executable rule
    // that should be grouped into or terminate the chain.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7010,phase:1,pass,chain\"\n",
            "SecRuleUpdateTargetById 7010 \"ARGS:extra\"\n",
            "SecRule TX:READY \"@streq yes\" \"setvar:TX.chain=matched\"\n"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.tx_set("READY", b"yes").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("chain").unwrap(), Some(b"matched".as_slice()));
}

#[test]
fn starter_setvar_runs_before_child_and_terminal_setvar_runs_after_full_match() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7012,phase:1,pass,setvar:TX.order=starter,chain\"\n",
        "SecRule TX:READY \"@streq yes\" \"setvar:TX.order=%{TX.order}-terminal\"\n"
    )).unwrap();

    let mut partial = rules.transaction(Request::new("POST"));
    assert_eq!(
        partial.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        partial.tx_get("order").unwrap(),
        Some(b"starter".as_slice())
    );

    let mut complete = rules.transaction(Request::new("POST"));
    complete.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        complete.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        complete.tx_get("order").unwrap(),
        Some(b"starter-terminal".as_slice())
    );
}

#[test]
fn starter_assignment_is_visible_to_child_and_to_later_rules_after_child_miss() {
    let matching = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7030,phase:1,pass,setvar:TX.fruit=pear,chain\"\n",
            "SecRule TX:fruit \"@streq pear\" \"setvar:TX.child=matched\"\n",
            "SecRule TX:child \"@streq matched\" \"id:7031,phase:1,deny,status:479\"\n",
        ))
        .unwrap();
    let mut complete = matching.transaction(Request::new("GET"));
    assert_eq!(
        complete.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 479,
            rule_id: 7031
        }
    );
    assert_eq!(complete.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(
        complete.tx_get("child").unwrap(),
        Some(b"matched".as_slice())
    );

    let child_miss = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7032,phase:1,pass,setvar:TX.fruit=pear,chain\"\n",
            "SecRule TX:fruit \"@streq apple\" \"setvar:TX.child=matched\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:7033,phase:1,deny,status:480\"\n",
        ))
        .unwrap();
    let mut incomplete = child_miss.transaction(Request::new("GET"));
    assert_eq!(
        incomplete.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 480,
            rule_id: 7033
        }
    );
    assert_eq!(
        incomplete.tx_get("fruit").unwrap(),
        Some(b"pear".as_slice())
    );
    assert_eq!(incomplete.tx_get("child").unwrap(), None);

    let mut no_starter_match = child_miss.transaction(Request::new("POST"));
    assert_eq!(
        no_starter_match.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(no_starter_match.tx_get("fruit").unwrap(), None);

    // A fresh transaction repeats its own writes but observes none from its peer.
    let mut next = child_miss.transaction(Request::new("GET"));
    assert_eq!(
        next.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 480,
            rule_id: 7033
        }
    );
    assert_eq!(next.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(next.tx_get("child").unwrap(), None);
    let isolated = child_miss.transaction(Request::new("POST"));
    assert_eq!(isolated.tx_get("fruit").unwrap(), None);
    assert_eq!(isolated.tx_get("child").unwrap(), None);
}

#[test]
fn tx_chain_child_assignment_is_visible_after_a_later_link_misses() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7036,phase:1,pass,nolog,setvar:TX.starter=apple,chain\"\n",
        "SecRule TX.starter \"@streq apple\" \"setvar:TX.child=pear,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:7037,phase:1,nolog\"\n",
        "SecRule TX.child \"@streq pear\" \"id:7038,phase:1,pass,log,msg:'TX child marker observed'\"\n",
    )).unwrap();

    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("starter").unwrap(), Some(b"apple".as_slice()));
    assert_eq!(tx.tx_get("child").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("TX child marker observed")
    );
}

#[test]
fn seeded_child_value_controls_chain_continuation() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7034,phase:1,pass,setvar:TX.fruit=pear,chain\"\n",
            "SecRule TX:child \"@streq seeded\" \"setvar:TX.child=matched\"\n",
            "SecRule TX:child \"@streq matched\" \"id:7035,phase:1,deny,status:481\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:7036,phase:1,deny,status:482\"\n",
        ))
        .unwrap();

    // Without the seed the child misses, so its action and terminal-chain
    // action do not run; the independent fruit reader still observes starter.
    let mut unseeded = rules.transaction(Request::new("GET"));
    assert_eq!(
        unseeded.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 482,
            rule_id: 7036
        }
    );
    assert_eq!(unseeded.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(unseeded.tx_get("child").unwrap(), None);

    // Only a pre-seeded child value can make this continuation match.
    let mut seeded = rules.transaction(Request::new("GET"));
    seeded.tx_set("child", b"seeded").unwrap();
    assert_eq!(
        seeded.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 481,
            rule_id: 7035
        }
    );
    assert_eq!(seeded.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
    assert_eq!(seeded.tx_get("child").unwrap(), Some(b"matched".as_slice()));
}

#[test]
fn observer_keeps_documented_non_chain_assignment_scope() {
    let observer = AssignmentObserver::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7040,phase:1,pass,setvar:TX.fruit=pear,chain\"\n",
            "SecRule TX:fruit \"@streq pear\" \"setvar:TX.child=matched\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7041,phase:1,pass,setvar:TX.independent=yes\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        *observer.0.lock().unwrap(),
        vec![(Some(7041), "independent".to_owned(), b"yes".to_vec())]
    );
}

#[test]
fn ordinary_tx_delete_runs_on_matching_chain_member_even_if_chain_later_misses() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7050,phase:1,pass,chain\"\n",
            "SecRule TX:fruit \"@streq pear\" \"setvar:!TX.fruit,chain\"\n",
            "SecRule TX:never \"@streq yes\" \"setvar:TX.unreachable=yes\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:7051,phase:1,pass,setvar:TX.independent_reader=seen\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("fruit", b"pear").unwrap();
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("fruit").unwrap(), None);
    assert_eq!(tx.tx_get("unreachable").unwrap(), None);
    assert_eq!(tx.tx_get("independent_reader").unwrap(), None);
}

#[test]
fn multiple_chain_members_keep_starter_identity_and_ordered_actions() {
    // ModSecurity only permits disruptive actions on the chain starter.
    let invalid = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7013,phase:1,pass,chain\"\n",
        "SecRule TX:MIDDLE \"@streq yes\" \"setvar:TX.order=%{TX.order}-middle,chain\"\n",
        "SecRule TX:READY \"@streq yes\" \"setvar:TX.order=%{TX.order}-terminal,deny,status:455\"\n"
    );
    assert!(Engine.load(invalid).is_err());
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7013,phase:1,pass,setvar:TX.order=starter,chain\"\n",
        "SecRule TX:MIDDLE \"@streq yes\" \"setvar:TX.order=%{TX.order}-middle,chain\"\n",
        "SecRule TX:READY \"@streq yes\" \"setvar:TX.order=%{TX.order}-terminal\"\n"
    )).unwrap();

    let mut partial = rules.transaction(Request::new("POST"));
    partial.tx_set("MIDDLE", b"yes").unwrap();
    assert_eq!(
        partial.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        partial.tx_get("order").unwrap(),
        Some(b"starter-middle".as_slice())
    );

    let mut complete = rules.transaction(Request::new("POST"));
    complete.tx_set("MIDDLE", b"yes").unwrap();
    complete.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        complete.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        complete.tx_get("order").unwrap(),
        Some(b"starter-middle-terminal".as_slice())
    );
}

#[test]
fn actionless_final_continuation_terminates_explicit_chain() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7020,phase:1,deny,status:456,chain\"\n",
            "SecRule TX:READY \"@streq yes\"\n"
        ))
        .unwrap();

    let mut matching = rules.transaction(Request::new("POST"));
    matching.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 456,
            rule_id: 7020
        }
    );

    let mut nonmatching = rules.transaction(Request::new("POST"));
    assert_eq!(
        nonmatching.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn each_chain_member_uses_its_own_transformation_policy() {
    let lower_then_none = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:98501,phase:1,deny,status:457,t:lowercase,chain\"\n",
            "SecRule MATCHED_VAR \"@streq PEAR\" \"t:none\"\n",
        ))
        .unwrap();
    let mut should_not_match =
        lower_then_none.transaction(Request::new("GET").with_headers(&[modsec::Header {
            name: b"X-Fruit",
            value: b"PEAR",
        }]));
    assert_eq!(
        should_not_match.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let none_then_lower = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq PEAR\" \"id:98502,phase:1,deny,status:458,t:none,chain\"\n",
            "SecRule MATCHED_VAR \"@streq pear\" \"t:lowercase\"\n",
        ))
        .unwrap();
    let mut should_match =
        none_then_lower.transaction(Request::new("GET").with_headers(&[modsec::Header {
            name: b"X-Fruit",
            value: b"PEAR",
        }]));
    assert_eq!(
        should_match.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 458,
            rule_id: 98502
        }
    );
}

#[test]
fn chain_message_uses_effective_literal_metadata_without_changing_starter_identity() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Apple \"@streq apple\" \"id:98601,phase:1,pass,log,msg:apple,logdata:apricot,tag:avocado,tag:avocado,chain\"\n",
            "SecRule REQUEST_HEADERS:X-Banana \"@streq banana\" \"log,msg:banana,logdata:berry,tag:banana,tag:banana,chain\"\n",
            "SecRule REQUEST_HEADERS:X-Cherry \"@streq cherry\" \"log,msg:cherry,logdata:citrus,tag:cherry\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:98602,phase:1,pass,log,msg:later,logdata:date,tag:dragonfruit\"\n"
        ))
        .unwrap();
    let headers = [
        modsec::Header {
            name: b"X-Apple",
            value: b"apple",
        },
        modsec::Header {
            name: b"X-Banana",
            value: b"banana",
        },
        modsec::Header {
            name: b"X-Cherry",
            value: b"cherry",
        },
    ];
    let mut complete = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        complete.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(complete.messages().len(), 2);
    let root = &complete.messages()[0];
    assert_eq!(root.rule_id, 98601);
    assert_eq!(root.message.as_deref(), Some("apple"));
    assert_eq!(root.logdata.as_deref(), Some("apricot"));
    assert_eq!(
        root.tags,
        ["cherry", "banana", "banana", "avocado", "avocado"]
    );
    assert_eq!(complete.messages()[1].rule_id, 98602);
    assert_eq!(complete.messages()[1].tags, ["dragonfruit"]);

    let child_only = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_HEADERS:X-Apple \"@streq apple\" \"id:98603,phase:1,pass,log,chain\"\n",
            "SecRule REQUEST_HEADERS:X-Banana \"@streq banana\" \"log,msg:banana,logdata:berry,tag:banana,tag:banana\"\n"
        ))
        .unwrap();
    let mut child = child_only.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(child.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(child.messages().len(), 1);
    assert_eq!(child.messages()[0].rule_id, 98603);
    assert_eq!(child.messages()[0].message.as_deref(), Some("banana"));
    assert_eq!(child.messages()[0].logdata.as_deref(), Some("berry"));
    assert_eq!(child.messages()[0].tags, ["banana", "banana"]);

    let mut miss = child_only.transaction(Request::new("POST"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
}

#[test]
fn omitted_action_terminal_chain_link_rejects_a_later_rule_but_empty_list_does_not() {
    let omitted = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7030,phase:1,pass,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7031,phase:1,pass\"\n"
    );
    assert!(Engine.load(omitted).is_err());

    let empty = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7040,phase:1,pass,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7041,phase:1,pass\"\n"
    );
    assert!(Engine.load(empty).is_ok());
}

#[test]
fn omitted_action_boundary_distinguishes_a_blank_line_from_comment_or_eof() {
    for boundary in ["", "# benign boundary comment\n"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:7050,phase:1,pass,chain\"\nSecRule REQUEST_METHOD \"@streq GET\"\n{boundary}SecRule REQUEST_METHOD \"@streq GET\" \"id:7051,phase:1,pass\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {boundary:?}");
    }

    let bare_blank = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7055,phase:1,pass,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\"\n",
        "\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7056,phase:1,pass\"\n"
    );
    assert!(Engine.load(bare_blank).is_ok());

    let separated = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7053,phase:1,pass,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\"\n",
        "\n# benign boundary comment\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7054,phase:1,pass\"\n"
    );
    assert!(Engine.load(separated).is_ok());

    // Keep the accepted control and its observable effects in this regression:
    // an actionless final continuation closes the chain and runs its starter.
    let accepted = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7052,phase:1,pass,log,msg:continued,chain\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\"\n"
        ))
        .unwrap();
    let mut tx = accepted.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 7052);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("continued"));
}

#[test]
fn reported_x_fruit_omitted_continuation_and_controls() {
    let rejected = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq plum\" \"id:6511,phase:1,pass,log,msg:'fruit matched',chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:6512,phase:1,pass,log,msg:'later reader'\"\n"
    );
    assert!(Engine.load(rejected).is_err());

    let accepted = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq plum\" \"id:6511,phase:1,pass,log,msg:'fruit matched',chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\"\n"
    )).unwrap();
    for (fruit, expected) in [(b"plum".as_slice(), 1), (b"apple".as_slice(), 0)] {
        let headers = [modsec::Header {
            name: b"X-Fruit",
            value: fruit,
        }];
        let mut tx = accepted.transaction(Request::new("GET").with_headers(&headers));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), expected);
        if expected == 1 {
            assert_eq!(tx.messages()[0].rule_id, 6511);
            assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit matched"));
        }
    }
}

type ChainWrite = (u64, u8, usize, Option<u64>, String, Vec<u8>);

#[derive(Debug, Default, Clone)]
struct ChainObserver(Arc<Mutex<Vec<ChainWrite>>>);
impl Observer for ChainObserver {
    fn on_chain_tx_assignment(&self, event: modsec::ChainTxAssignment<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.member_position,
            event.rule_id,
            event.name.to_owned(),
            event.value.to_vec(),
        ));
    }
    fn on_phase(&self, _event: PhaseEvent) {}
}

#[test]
fn opt_in_observes_successful_chain_writes_before_later_miss_only() {
    let observer = ChainObserver::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7771,phase:1,pass,nolog,chain\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=apple,chain\"\n",
            "SecRule REQUEST_METHOD \"@streq NEVER\" \"setvar:TX.fruit=pear\"\n"
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("fruit"), Ok(Some(b"apple".as_slice())));
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        (
            events[0].1,
            events[0].2,
            events[0].3,
            events[0].4.as_str(),
            events[0].5.as_slice()
        ),
        (1, 1, Some(7771), "fruit", b"apple".as_slice())
    );
}

#[test]
fn chain_write_observation_is_ordered_opt_in_and_transaction_local() {
    let observer = ChainObserver::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7781,phase:1,pass,nolog,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=apple,setvar:TX.color=green,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq NEVER\" \"setvar:TX.fruit=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7782,phase:1,pass,nolog,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=plum\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7783,phase:1,pass,nolog\"\n"
    )).unwrap().with_phase_observer(observer.clone());
    for method in ["POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        if method == "POST" {
            assert_eq!(tx.tx_get("fruit"), Ok(Some(b"apple".as_slice())));
            assert_eq!(tx.tx_get("color"), Ok(Some(b"green".as_slice())));
        } else {
            assert_eq!(tx.tx_get("fruit"), Ok(None));
        }
    }
    let events = observer.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .map(|e| (e.1, e.2, e.3, e.4.as_str(), e.5.as_slice()))
            .collect::<Vec<_>>(),
        vec![
            (1, 1, Some(7781), "fruit", b"apple".as_slice()),
            (1, 1, Some(7781), "color", b"green".as_slice()),
        ]
    );
}

#[test]
fn chain_observer_reports_only_performed_writes_and_preserves_member_context() {
    let observer = ChainObserver::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7790,phase:1,pass,nolog,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=pear,setvar:TX.color=red,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"setvar:TX.unreached=yes\"\n",
        "SecRule TX.fruit \"@streq pear\" \"id:7791,phase:1,pass,nolog,setvar:TX.seen=read\"\n",
    )).unwrap().with_phase_observer(observer.clone());

    // The final chain member misses after the prior writes; a later ordinary
    // rule reads the surviving write. A first-member miss fabricates none.
    let mut miss = rules.transaction(Request::new("POST"));
    miss.process_request_headers().unwrap();
    assert_eq!(miss.tx_get("fruit"), Ok(Some(b"pear".as_slice())));
    assert_eq!(miss.tx_get("seen"), Ok(Some(b"read".as_slice())));
    let mut first_miss = rules.transaction(Request::new("GET"));
    first_miss.process_request_headers().unwrap();
    assert_eq!(first_miss.tx_get("fruit"), Ok(None));
    let mut fresh = rules.transaction(Request::new("POST"));
    fresh.process_request_headers().unwrap();

    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 4);
    assert_eq!(
        (
            events[0].3,
            events[0].2,
            events[0].4.as_str(),
            events[0].5.as_slice()
        ),
        (Some(7790), 1, "fruit", b"pear".as_slice())
    );
    assert_eq!(
        (
            events[1].3,
            events[1].2,
            events[1].4.as_str(),
            events[1].5.as_slice()
        ),
        (Some(7790), 1, "color", b"red".as_slice())
    );
    assert_eq!(events[0].0, events[1].0);
    assert_ne!(
        events[0].0, events[2].0,
        "separate transactions have distinct tokens"
    );
}

#[test]
fn borrowed_non_static_request_and_chain_observer_are_sendable_in_scoped_thread() {
    let observer = ChainObserver::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq plum\" \"id:7801,phase:1,pass,nolog,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"setvar:TX.fruit=pear\"\n",
    )).unwrap().with_phase_observer(observer.clone());
    let fruit = String::from("plum");
    let headers = [modsec::Header {
        name: b"X-Fruit",
        value: fruit.as_bytes(),
    }];
    let request = Request::new("POST").with_headers(&headers);

    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut tx = rules.transaction(request);
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(tx.tx_get("fruit"), Ok(Some(b"pear".as_slice())));
            })
            .join()
            .unwrap();
    });
    assert_eq!(fruit, "plum");
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(
        (
            events[0].1,
            events[0].2,
            events[0].3,
            events[0].4.as_str(),
            events[0].5.as_slice()
        ),
        (1, 1, Some(7801), "fruit", b"pear".as_slice())
    );
}

#[path = "chained_rules/query_candidate_effects.rs"]
mod query_candidate_effects;

// Keep related chain and repeated-match regressions in this shared test binary.
#[path = "chained_rules/chain_dynamic_metadata.rs"]
mod chain_dynamic_metadata;
#[path = "chained_rules/multi_match.rs"]
mod multi_match;
#[path = "chained_rules/multi_match_method_return.rs"]
#[allow(clippy::duplicate_mod)]
// Preserve its former standalone registration as well as multi_match's nested registration.
mod multi_match_method_return;
#[path = "chained_rules/replay_design_trial.rs"]
mod replay_design_trial;
#[path = "chained_rules/standalone_uri_rounds.rs"]
mod standalone_uri_rounds;
#[path = "chained_rules/tx_chain_operand.rs"]
mod tx_chain_operand;

#[path = "chained_rules/interior_multi_match.rs"]
mod interior_multi_match;

#[path = "chained_rules/scalar_member_rounds.rs"]
mod scalar_member_rounds;

#[path = "chained_rules/interior_structured_callback.rs"]
mod interior_structured_callback;

#[path = "chained_rules/terminal_query_rounds.rs"]
mod terminal_query_rounds;

#[path = "chained_rules/current_query_positions.rs"]
mod current_query_positions;

#[path = "chained_rules/member_context.rs"]
mod member_context;

#[path = "chained_rules/member_status.rs"]
mod member_status;

#[test]
fn design_prototype_header_chain_failure_keeps_native_tx_effects_only() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS_NAMES \"^.*$\" \"id:800101,phase:2,deny,status:437,capture,t:lowercase,setvar:tx.header_name_%{tx.0}=/%{tx.0}/,setvar:tx.count=+1,msg:'must not retain',chain\"\n",
        "SecRule TX:/^header_name_/ \"@streq impossible\" \"setvar:tx.child=1\"\n",
        "SecAction \"id:800102,phase:2,pass,nolog,setvar:tx.after=%{tx.header_name_restricted}\"\n",
    )).unwrap();
    let headers = [
        modsec::Header {
            name: b"Restricted",
            value: b"inert",
        },
        modsec::Header {
            name: b"Other",
            value: b"value",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("header_name_restricted").unwrap(),
        Some(b"/restricted/".as_slice())
    );
    assert_eq!(
        tx.tx_get("header_name_other").unwrap(),
        Some(b"/other/".as_slice())
    );
    assert_eq!(
        tx.tx_get("after").unwrap(),
        Some(b"/restricted/".as_slice())
    );
    assert_eq!(tx.tx_get("count").unwrap(), Some(b"2".as_slice()));
    assert_eq!(tx.tx_get("child").unwrap(), None);
    assert!(tx.messages().is_empty());
    let mut empty = rules.transaction(Request::new("GET"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(empty.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(empty.tx_get("header_name_restricted").unwrap(), None);
    assert_eq!(empty.tx_get("count").unwrap(), None);
}
