use modsec::{Engine, Outcome, Request};

fn fruit_rules(config: &str) -> modsec::RuleSet {
    Engine
        .load(&format!(
            "SecRuleEngine On\n{config}SecRule REQUEST_URI \"@rx ^/(apple|pear|plum)$\" \"id:73010,phase:1,deny,status:403\"\n"
        ))
        .unwrap()
}

fn fruit_result(set: &modsec::RuleSet) -> Result<Outcome, modsec::TransactionError> {
    let mut tx = set.transaction(Request::with_uri(b"GET", b"/pear"));
    tx.process_request_headers()
}

#[test]
fn low_match_limit_uses_native_jit_accounting_for_benign_fruit_rule() {
    let default = fruit_rules("");
    let low = fruit_rules("SecPcreMatchLimit 1\n");

    assert_eq!(
        fruit_result(&default).unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 73010
        }
    );
    assert_eq!(fruit_result(&low).unwrap(), fruit_result(&default).unwrap());
}

#[test]
fn match_limit_default_precedence_invalid_values_and_ruleset_isolation() {
    let engine = Engine;
    let omitted = fruit_rules("");
    let explicit_default = fruit_rules("SecPcreMatchLimit 1000\n");
    assert_eq!(
        fruit_result(&omitted).unwrap(),
        fruit_result(&explicit_default).unwrap()
    );
    assert_eq!(
        fruit_result(&fruit_rules("SecPcreMatchLimit 0\n")).unwrap(),
        fruit_result(&omitted).unwrap()
    );
    assert!(engine.load("SecPcreMatchLimit nope\n").is_err());
    assert_eq!(
        fruit_result(&fruit_rules("SecPcreMatchLimit 10000001\n")).unwrap(),
        fruit_result(&omitted).unwrap()
    );
    assert!(engine.load("SecPcreMatchLimitRecursion nope\n").is_err());

    let last_high = fruit_rules("SecPcreMatchLimit 1\nSecPcreMatchLimit 1000\n");
    let last_low = fruit_rules("SecPcreMatchLimit 1000\nSecPcreMatchLimit 1\n");
    assert_eq!(
        fruit_result(&last_high).unwrap(),
        fruit_result(&omitted).unwrap()
    );
    assert_eq!(
        fruit_result(&last_low).unwrap(),
        fruit_result(&omitted).unwrap()
    );

    let low = fruit_rules("SecPcreMatchLimit 1\n");
    assert_eq!(fruit_result(&low).unwrap(), fruit_result(&omitted).unwrap());
    assert_eq!(
        fruit_result(&omitted).unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 73010
        }
    );
}

#[test]
fn ordinary_fruit_label_regex_matches_with_capture_and_without() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx ^GET$\" \"id:73001,phase:1,pass,capture\"\nSecRule REQUEST_METHOD \"@rx ^POST$\" \"id:73002,phase:1,deny,status:403\"\n";
    let rules = Engine.load(source).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 73002
        }
    );
}

#[test]
fn static_and_expanded_operands_share_ruleset_policy_and_capture_results() {
    for operator in ["@rx", "@rxGlobal"] {
        for limit in [0, 1, 25, 1000, 10_000_000, 10_000_001, u32::MAX] {
            for dynamic in [false, true] {
                let operand = if dynamic {
                    "%{TX.pattern}"
                } else {
                    "^/(apple|pear|plum)$"
                };
                let rules = Engine.load(&format!(
                    "SecRuleEngine On\nSecPcreMatchLimit {limit}\n\
                     SecAction \"id:73110,phase:1,pass,nolog,setvar:TX.pattern=^/(apple|pear|plum)$\"\n\
                     SecRule REQUEST_URI \"{operator} {operand}\" \"id:73111,phase:1,deny,status:409,nolog,capture\"\n"
                )).unwrap();
                assert_eq!(rules.pcre_match_limit(), limit);
                for (uri, expected) in [
                    (
                        b"/pear".as_slice(),
                        Outcome::Deny {
                            status: 409,
                            rule_id: 73111,
                        },
                    ),
                    (b"/fig".as_slice(), Outcome::Continue),
                    (
                        b"/plum".as_slice(),
                        Outcome::Deny {
                            status: 409,
                            rule_id: 73111,
                        },
                    ),
                ] {
                    let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
                    let actual = tx.process_request_headers();
                    println!(
                        "operator={operator} limit={limit} dynamic={dynamic} uri={} outcome={actual:?} capture0={:?} capture1={:?}",
                        String::from_utf8_lossy(uri),
                        tx.tx_get("0").unwrap(),
                        tx.tx_get("1").unwrap()
                    );
                    assert_eq!(
                        actual.unwrap(),
                        expected,
                        "{operator}, limit={limit}, dynamic={dynamic}"
                    );
                    if expected == Outcome::Continue {
                        assert_eq!(tx.tx_get("0").unwrap(), None);
                        assert_eq!(tx.tx_get("1").unwrap(), None);
                    } else {
                        assert_eq!(tx.tx_get("0").unwrap(), Some(uri));
                        assert_eq!(tx.tx_get("1").unwrap(), Some(&uri[1..]));
                    }
                }
            }
        }
    }
}

#[test]
fn expanded_operand_limit_is_recorded_and_does_not_abort_phase() {
    // Explicitly disable JIT on this ordinary label expression to exercise the
    // fallback backend's distinct limit accounting, with no complex input.
    for limit in [1, 25] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecPcreMatchLimit {limit}\n\
             SecAction \"id:73120,phase:1,pass,nolog,setvar:TX.pattern=(*NO_JIT)^/(apple|pear|plum)$\"\n\
             SecRule REQUEST_URI \"@rx %{{TX.pattern}}\" \"id:73121,phase:1,deny,status:409\"\n"
        )).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
        if limit == 1 {
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        } else {
            assert_eq!(
                tx.process_request_headers().unwrap(),
                Outcome::Deny {
                    status: 409,
                    rule_id: 73121
                }
            );
        }
    }
}

#[test]
fn ordinary_match_limit_marker_is_visible_to_following_rule() {
    let rules = Engine.load(
        "SecRuleEngine On\nSecPcreMatchLimit 1\n\
         SecAction \"id:73122,phase:1,pass,nolog,setvar:TX.pattern=(*NO_JIT)^/(apple|pear|plum)$\"\n\
         SecRule REQUEST_URI \"@rx %{TX.pattern}\" \"id:73123,phase:1,pass,nolog\"\n\
         SecRule MSC_PCRE_LIMITS_EXCEEDED \"@streq 1\" \"id:73124,phase:1,deny,status:409\"\n",
    )
    .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 73124,
        }
    );
    assert_eq!(tx.tx_get("MSC_PCRE_LIMITS_EXCEEDED").unwrap(), None);
}

#[test]
fn expanded_budget_precedence_clone_and_ruleset_isolation_are_observable() {
    fn rules(settings: &str) -> modsec::RuleSet {
        Engine.load(&format!(
            "SecRuleEngine On\n{settings}\
             SecAction \"id:73130,phase:1,pass,nolog,setvar:TX.pattern=(*NO_JIT)^/(apple|pear|plum)$\"\n\
             SecRule REQUEST_URI \"@rx %{{TX.pattern}}\" \"id:73131,phase:1,deny,status:409\"\n"
        )).unwrap()
    }
    let high = rules("SecPcreMatchLimit 1\nSecPcreMatchLimit 25\n");
    let low = rules("SecPcreMatchLimit 25\nSecPcreMatchLimit 1\n");
    let cloned = low.clone();
    for _ in 0..2 {
        for set in [&low, &cloned] {
            let mut tx = set.transaction(Request::with_uri(b"GET", b"/pear"));
            assert!(matches!(
                tx.process_request_headers(),
                Ok(Outcome::Continue)
            ));
        }
        let mut tx = high.transaction(Request::with_uri(b"GET", b"/pear"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 409,
                rule_id: 73131
            }
        );
    }
}

#[test]
fn match_limit_admission_uses_unsigned_decimal_syntax() {
    for value in ["4294967296", "+25", "-1", "nope", "\"25\"", "25 extra"] {
        assert!(
            Engine
                .load(&format!("SecPcreMatchLimit {value}\n"))
                .is_err(),
            "{value}"
        );
    }
    for name in ["SecPcreMatchLimit", "sEcPcReMaTcHlImIt"] {
        for value in ["0", "00025", "10000001", "4294967295"] {
            let rules = fruit_rules(&format!("{name} {value}\n"));
            assert_eq!(rules.pcre_match_limit(), value.parse::<u32>().unwrap());
            assert_eq!(
                fruit_result(&rules).unwrap(),
                Outcome::Deny {
                    status: 403,
                    rule_id: 73010
                }
            );
        }
    }
}

#[test]
fn match_limit_public_configuration_keeps_last_value_and_rulesets_independent() {
    let default = fruit_rules("");
    let zero = fruit_rules("SecPcreMatchLimit 25\nSecPcreMatchLimit 0\n");
    let high = fruit_rules("SecPcreMatchLimit 0\nSecPcreMatchLimit 10000001\n");
    assert_eq!(default.pcre_match_limit(), 1000);
    assert_eq!(zero.pcre_match_limit(), 0);
    assert_eq!(high.pcre_match_limit(), 10_000_001);
    let cloned = zero.clone();
    assert_eq!(cloned.pcre_match_limit(), 0);
    assert_eq!(fruit_result(&cloned).unwrap(), fruit_result(&high).unwrap());
}
