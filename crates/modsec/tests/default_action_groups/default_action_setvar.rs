use modsec::{Engine, Outcome, Request};

#[test]
fn default_tx_assignment_runs_only_after_each_matching_ordinary_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83001,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83002,phase:1,pass,nolog\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.fruit").unwrap(), None);
}

#[test]
fn default_tx_increment_delete_and_order_follow_native_observations() {
    let increment = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.count=+1\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83003,phase:1,pass,nolog\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83004,phase:1,pass,nolog\"\n",
        ))
        .unwrap();
    let mut tx = increment.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.count").unwrap(), Some(&b"2"[..]));

    let ordered = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:83005,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
    )).unwrap();
    let mut tx = ordered.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));

    let deleted = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog,setvar:!TX.fruit\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:83006,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
    )).unwrap();
    let mut tx = deleted.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
}

#[test]
fn default_tx_assignment_is_phase_scoped_and_transaction_local() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83007,phase:2,pass,nolog\"\n",
        ))
        .unwrap();
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
    }
}

#[test]
fn phase_two_default_runs_only_when_phase_two_rule_matches() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83011,phase:2,pass,nolog\"\n",
            "SecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83012,phase:2,pass,nolog\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    hit.process_request_headers().unwrap();
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), None);
    hit.process_request_body().unwrap();
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), Some(&b"pear"[..]));

    let mut miss = rules.transaction(Request::new("GET"));
    miss.process_request_headers().unwrap();
    miss.process_request_body().unwrap();
    assert_eq!(miss.tx_get("TX.fruit").unwrap(), None);
}

#[test]
fn default_setvar_supports_runtime_macro_values_and_rejects_unsupported_targets() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",

        "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.copy=%{TX.seed}\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:83031,phase:1,pass,nolog,setvar:TX.seed=pear\"\n",
        "SecRule TX:copy \"@streq pear\" \"id:83032,phase:1,deny,status:432,log,msg:'observed %{TX.copy}'\"\n",
    )).unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 432,
            rule_id: 83032
        }
    );
    assert_eq!(hit.tx_get("TX.copy").unwrap(), Some(&b"pear"[..]));
    assert!(
        hit.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("observed pear"))
    );
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.copy").unwrap(), None);

    for action in ["setvar:IP.fruit=apple", "setvar:TX.fruit"] {
        let source = format!("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,{action}\"\n");
        assert!(Engine.load(&source).is_err(), "{action}");
    }
}

#[test]
fn runtime_default_macros_use_current_transaction_state_for_rules_and_actions() {
    // Measured against unmodified v3.0.17: inherited defaults run after the
    // explicit action on matching SecRule and SecAction, not at load time.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.copy=%{TX.seed}\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83040,phase:1,pass,nolog,setvar:TX.seed=pear\"\n",
            "SecAction \"id:83041,phase:1,pass,log,msg:'action copy [%{TX.copy}] seed [%{TX.seed}]'\"\n",
            "SecRule TX:copy \"@streq pear\" \"id:83042,phase:1,pass,log,msg:'rule copy [%{TX.copy}]'\"\n",
        ))
        .unwrap();
    for (method, expected) in [("POST", Some(&b"pear"[..])), ("GET", Some(&b""[..]))] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.copy").unwrap(), expected);
        if method == "POST" {
            assert!(
                tx.messages()
                    .iter()
                    .any(|m| m.message.as_deref() == Some("action copy [pear] seed [pear]"))
            );
            assert!(
                tx.messages()
                    .iter()
                    .any(|m| m.message.as_deref() == Some("rule copy [pear]"))
            );
        } else {
            assert!(
                tx.messages()
                    .iter()
                    .any(|m| m.message.as_deref() == Some("action copy [] seed []"))
            );
        }
    }

    // With no unconditional observer, the macro default remains unapplied on
    // an ordinary-rule nonmatch (matching native nonmatch_only.conf).
    let ordinary_only = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.copy=%{TX.seed}\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83047,phase:1,pass,nolog,setvar:TX.seed=pear\"\n",
        ))
        .unwrap();
    let mut hit = ordinary_only.transaction(Request::new("POST"));
    hit.process_request_headers().unwrap();
    assert_eq!(hit.tx_get("TX.copy").unwrap(), Some(&b"pear"[..]));
    let mut nonmatch = ordinary_only.transaction(Request::new("GET"));
    nonmatch.process_request_headers().unwrap();
    assert_eq!(nonmatch.tx_get("TX.copy").unwrap(), None);

    // A computed TX destination also uses the ordinary setvar expansion path.
    let dynamic = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.%{TX.seed}=plum\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83043,phase:1,pass,nolog,setvar:TX.seed=pear\"\n",
            "SecRule TX:pear \"@streq plum\" \"id:83044,phase:1,pass,log,msg:'dynamic pear [%{TX.pear}]'\"\n",
        ))
        .unwrap();
    let mut hit = dynamic.transaction(Request::new("POST"));
    hit.process_request_headers().unwrap();
    assert_eq!(hit.tx_get("TX.pear").unwrap(), Some(&b"plum"[..]));
    assert!(
        hit.messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("dynamic pear [plum]"))
    );
    let mut fresh = dynamic.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    assert_eq!(fresh.tx_get("TX.pear").unwrap(), None);

    let action_only = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.copy=%{TX.seed}\"\n",
            "SecAction \"id:83045,phase:1,pass,nolog,setvar:TX.seed=pear\"\n",
            "SecRule TX:copy \"@streq pear\" \"id:83046,phase:2,pass,log,msg:'action copy [%{TX.copy}]'\"\n",
        ))
        .unwrap();
    let mut action_tx = action_only.transaction(Request::new("GET"));
    assert_eq!(
        action_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(action_tx.tx_get("TX.copy").unwrap(), Some(&b"pear"[..]));
    action_tx.process_request_body().unwrap();
    assert!(
        action_tx
            .messages()
            .iter()
            .any(|m| m.message.as_deref() == Some("action copy [pear]"))
    );
}

#[test]
fn secaction_omitted_phase_schedules_in_headers_and_keeps_phase_default_effects() {
    // Default declarations before and after the action both participate in
    // compile-time default resolution, while SecAction itself remains phase 1.
    for source in [
        "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\nSecAction \"id:83020,setvar:TX.seen=pear\"\nSecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=plum\"\n",
        "SecAction \"id:83021,setvar:TX.seen=pear\"\nSecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\nSecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=plum\"\n",
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\n{source}")).unwrap();
        for _ in 0..2 {
            let mut tx = rules.transaction(Request::new("GET"));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("TX.seen").unwrap(), Some(&b"pear"[..]));
            assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
            tx.process_request_body().unwrap();
            assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
        }
    }
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:83022,setvar:TX.fruit=apple\"\n")
            .is_ok()
    );
    // Native v3.0.17 accepts an ID-less SecAction with omitted phase; its
    // effective phase is the request-header phase (see GAP-0131 evidence).
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"setvar:TX.fruit=apple\"\n")
            .is_ok()
    );
}

#[test]
fn secaction_omitted_phase_without_defaults_executes_in_fresh_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:83023,setvar:TX.fruit=pear,log,msg:'omitted phase fruit'\"\n",
            "SecRule TX:fruit \"@streq pear\" \"id:83024,phase:1,pass,nolog,setvar:TX.observed=apple\"\n",
        ))
        .unwrap();

    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"pear"[..]));
        assert_eq!(tx.tx_get("TX.observed").unwrap(), Some(&b"apple"[..]));
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some("omitted phase fruit")
        );
    }
}

#[test]
fn later_default_applies_to_prior_rule_and_ordinary_secaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83008,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule TX:fruit \"@streq apple\" \"id:83009,phase:1,deny,status:431,log\"\n",
        ))
        .unwrap();
    let mut hit = rules.transaction(Request::new("POST"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 83009
        }
    );
    assert_eq!(hit.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(miss.tx_get("TX.fruit").unwrap(), None);

    let action = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:83010,phase:1,pass,nolog\"\n",
            "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
        ))
        .unwrap();
    let mut tx = action.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"apple"[..]));
}

#[test]
fn secaction_default_assignments_precede_effective_disruption() {
    for action in [
        "deny,status:418",
        "drop,status:409",
        "redirect:/local-safe,status:307",
        "allow",
        "allow:phase",
        "allow:request",
    ] {
        for late in [false, true] {
            let default =
                "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.count=+1\"\n";
            let declaration =
                format!("SecAction \"id:83100,phase:1,{action},setvar:TX.fruit=apple\"\n");
            let source = if late {
                format!("SecRuleEngine On\n{declaration}{default}")
            } else {
                format!("SecRuleEngine On\n{default}{declaration}")
            };
            let rules = Engine.load(&source).unwrap();
            for _ in 0..2 {
                let mut tx = rules.transaction(Request::new("POST"));
                let outcome = tx.process_request_headers().unwrap();
                if action.starts_with("deny") {
                    assert!(matches!(outcome, Outcome::Deny { status: 418, .. }));
                } else if action.starts_with("drop") {
                    assert!(matches!(outcome, Outcome::Deny { status: 409, .. }));
                } else if action.starts_with("redirect") {
                    assert!(matches!(outcome, Outcome::Redirect { status: 307, .. }));
                } else {
                    assert_eq!(outcome, Outcome::Continue);
                }
                assert_eq!(
                    tx.tx_get("TX.fruit").unwrap(),
                    Some(&b"pear"[..]),
                    "{action}, late={late}"
                );
                assert_eq!(tx.tx_get("TX.count").unwrap(), Some(&b"1"[..]));
            }
        }
    }
}

#[test]
fn conditional_default_assignments_precede_effective_disruption() {
    for action in [
        "deny,status:425",
        "drop,status:426",
        "redirect:/garden,status:307",
        "allow",
        "allow:phase",
        "allow:request",
        "pass",
    ] {
        for late in [false, true] {
            let default = "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.count=+6,setvar:TX.copy=%{TX.fruit}\"\n";
            let declaration = format!(
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:291511,phase:1,{action},setvar:TX.fruit=apple,setvar:TX.count=2\"\n"
            );
            let source = if late {
                format!("SecRuleEngine On\n{declaration}{default}")
            } else {
                format!("SecRuleEngine On\n{default}{declaration}")
            };
            let rules = Engine.load(&source).unwrap();
            for method in ["POST", "GET", "POST"] {
                let mut tx = rules.transaction(Request::new(method));
                let outcome = tx.process_request_headers().unwrap();
                if method == "GET" {
                    assert_eq!(outcome, Outcome::Continue);
                    assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
                    assert_eq!(tx.tx_get("TX.count").unwrap(), None);
                    assert_eq!(tx.tx_get("TX.copy").unwrap(), None);
                    continue;
                }
                if action.starts_with("deny") {
                    assert_eq!(
                        outcome,
                        Outcome::Deny {
                            status: 425,
                            rule_id: 291511
                        }
                    );
                } else if action.starts_with("drop") {
                    assert_eq!(
                        outcome,
                        Outcome::Deny {
                            status: 426,
                            rule_id: 291511
                        }
                    );
                } else if action.starts_with("redirect") {
                    assert_eq!(
                        outcome,
                        Outcome::Redirect {
                            status: 307,
                            rule_id: 291511,
                            path: "/garden".into()
                        }
                    );
                } else {
                    assert_eq!(outcome, Outcome::Continue);
                }
                assert_eq!(
                    tx.tx_get("TX.fruit").unwrap(),
                    Some(&b"pear"[..]),
                    "{action}, late={late}"
                );
                assert_eq!(tx.tx_get("TX.count").unwrap(), Some(&b"8"[..]));
                assert_eq!(tx.tx_get("TX.copy").unwrap(), Some(&b"pear"[..]));
            }
        }
    }
}

#[test]
fn conditional_disruptive_defaults_delete_and_detection_only_keep_order() {
    for mode in ["On", "DetectionOnly"] {
        let source = format!(
            "SecRuleEngine {mode}\nSecDefaultAction \"phase:1,pass,nolog,setvar:TX.copy=%{{TX.fruit}},setvar:!TX.fruit\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:291512,phase:1,deny,status:424,setvar:TX.fruit=apple\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        let outcome = tx.process_request_headers().unwrap();
        assert_eq!(
            outcome,
            if mode == "On" {
                Outcome::Deny {
                    status: 424,
                    rule_id: 291512,
                }
            } else {
                Outcome::Continue
            }
        );
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
        assert_eq!(tx.tx_get("TX.copy").unwrap(), Some(&b"apple"[..]));
    }
}

#[test]
fn conditional_disruptive_defaults_remain_phase_scoped_and_validate_errors() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecDefaultAction \"phase:2,pass,nolog,setvar:TX.fruit=plum\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:291513,phase:2,deny,status:423,setvar:TX.fruit=apple\"\n",
    )).unwrap();
    for method in ["POST", "GET", "POST"] {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
        let outcome = tx.process_request_body().unwrap();
        if method == "POST" {
            assert_eq!(
                outcome,
                Outcome::Deny {
                    status: 423,
                    rule_id: 291513
                }
            );
            assert_eq!(tx.tx_get("TX.fruit").unwrap(), Some(&b"plum"[..]));
        } else {
            assert_eq!(outcome, Outcome::Continue);
            assert_eq!(tx.tx_get("TX.fruit").unwrap(), None);
        }
    }
    for assignment in ["setvar:TX.fruit", "setvar:IP.fruit=pear"] {
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,nolog,{assignment}\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:291514,phase:1,deny\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{assignment}");
    }
}

#[test]
fn conditional_defaults_preserve_expanded_tx_punctuation_before_disruption() {
    for action in ["deny,status:425", "redirect:/garden,status:307", "pass"] {
        for late in [false, true] {
            let default = "SecDefaultAction \"phase:1,pass,nolog,setvar:TX.%{TX.key}=pear,setvar:TX.copy=%{TX.fruit.-}\"\n";
            let declaration = format!(
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:289751,phase:1,{action},setvar:TX.key=fruit.-\"\n"
            );
            let source = format!(
                "SecRuleEngine On\n{}{}SecRule TX:fruit.- \"@streq pear\" \"id:289752,phase:2,deny,status:419\"\n",
                if late { &declaration } else { default },
                if late { default } else { &declaration },
            );
            let rules = Engine.load(&source).unwrap();
            for method in ["POST", "GET", "POST"] {
                let mut tx = rules.transaction(Request::new(method));
                let outcome = tx.process_request_headers().unwrap();
                if method == "GET" {
                    assert_eq!(outcome, Outcome::Continue);
                    assert_eq!(tx.tx_get("TX.copy").unwrap(), None);
                    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
                    continue;
                }
                assert_eq!(tx.tx_get("TX.copy").unwrap(), Some(&b"pear"[..]));
                match action {
                    "deny,status:425" => assert_eq!(
                        outcome,
                        Outcome::Deny {
                            status: 425,
                            rule_id: 289751
                        }
                    ),
                    "redirect:/garden,status:307" => assert_eq!(
                        outcome,
                        Outcome::Redirect {
                            status: 307,
                            rule_id: 289751,
                            path: "/garden".into()
                        }
                    ),
                    _ => {
                        assert_eq!(outcome, Outcome::Continue);
                        assert_eq!(
                            tx.process_request_body().unwrap(),
                            Outcome::Deny {
                                status: 419,
                                rule_id: 289752
                            }
                        );
                    }
                }
            }
        }
    }
}
