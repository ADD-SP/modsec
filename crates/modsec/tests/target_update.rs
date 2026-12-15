use modsec::{Argument, Engine, Header, Outcome, Request};

#[test]
fn target_update_adds_supported_metadata_targets() {
    let cases = [
        (
            "SecRule REQUEST_METHOD \"@streq HTTP/1.1\" \"id:20901,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20901 \"REQUEST_PROTOCOL\"\n",
            Request::new("GET").with_protocol(b"1.1"),
            Outcome::Deny {
                status: 403,
                rule_id: 20901,
            },
        ),
        (
            "SecRule REQUEST_METHOD \"@streq GET /fruit HTTP/1.1\" \"id:20902,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20902 \"REQUEST_LINE\"\n",
            Request::with_uri(b"GET", b"/fruit")
                .with_protocol(b"1.1")
                .with_request_line(b"GET /fruit HTTP/1.1"),
            Outcome::Deny {
                status: 403,
                rule_id: 20902,
            },
        ),
        (
            "SecRule REQUEST_METHOD \"@streq application/x-fruit\" \"id:20903,phase:3,deny,status:403\"\nSecRuleUpdateTargetById 20903 \"RESPONSE_CONTENT_TYPE\"\n",
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&[Header {
                    name: b"Content-Type",
                    value: b"application/x-fruit",
                }]),
            Outcome::Deny {
                status: 403,
                rule_id: 20903,
            },
        ),
        (
            "SecRule REQUEST_METHOD \"@streq apple\" \"id:20904,phase:3,deny,status:403\"\nSecRuleUpdateTargetById 20904 \"RESPONSE_HEADERS:X-Fruit\"\n",
            Request::new("GET")
                .with_response_status(200)
                .with_response_headers(&[Header {
                    name: b"X-Fruit",
                    value: b"apple",
                }]),
            Outcome::Deny {
                status: 403,
                rule_id: 20904,
            },
        ),
    ];
    for (rules, request, expected) in cases {
        let loaded = Engine.load(rules).unwrap();
        let mut tx = loaded.transaction(request);
        if expected
            == (Outcome::Deny {
                status: 403,
                rule_id: 20903,
            })
            || expected
                == (Outcome::Deny {
                    status: 403,
                    rule_id: 20904,
                })
        {
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), expected);
        } else {
            assert_eq!(tx.process_request_headers().unwrap(), expected);
        }
    }
}

#[test]
fn startup_remove_by_id_applies_to_rules_declared_later_too() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19101,phase:1,deny,status:403\"\nSecRuleRemoveById 19101\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19102,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19102
        }
    );
}

#[test]
fn startup_remove_by_id_supports_ranges_unmatched_and_preserves_unselected_rules() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19110,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19111,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19112,phase:1,deny,status:403\"\nSecRuleRemoveById 19110-19111\nSecRuleRemoveById 99999\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19112
        }
    );
}

#[test]
fn startup_remove_by_id_range_removes_later_rules_but_preserves_unselected_rule() {
    let rules = Engine.load("SecRuleEngine On\nSecRuleRemoveById 19120-19121\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19120,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19121,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:19122,phase:1,deny,status:403\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19122
        }
    );
}

#[test]
fn startup_remove_by_id_rejects_reversed_and_empty_ranges() {
    for directive in ["19122-19120", "19120-", "-19120", "19120,,19121"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRuleEngine On\nSecRuleRemoveById {directive}\n"
                ))
                .is_err(),
            "{directive}"
        );
    }
}

#[test]
fn startup_remove_by_id_rejects_invalid_selection() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleRemoveById 19101-nope\n")
            .is_err()
    );
}

#[test]
fn target_update_adds_an_effective_target_to_an_earlier_rule() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19001,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19001 \"ARGS:fruit\"\n",
        )
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19001
        }
    );
}

#[test]
fn target_update_rebuilds_compiled_candidates_for_exclusion_rules() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecRule ARGS:color|!ARGS:blocked \"@streq blue\" \"id:19007,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19007 \"ARGS:fruit\"\n",
        )
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19007
        }
    );
}

#[test]
fn exclusion_after_added_target_applies_to_scalar_only_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq blue\" \"id:19991,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19991 \"ARGS:fruit|!ARGS:fruit\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    // The original scalar method candidate does not match, while the newly
    // added fruit candidate does; exclusion must suppress that candidate.
    let mut tx = rules.transaction(Request::new("POST").with_arguments(&arguments));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    // Without the exclusion the same fruit candidate is a positive control.
    let positive_control = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq blue\" \"id:19992,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19992 \"ARGS:fruit\"\n")
        .unwrap();
    let mut tx = positive_control.transaction(Request::new("POST").with_arguments(&arguments));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19992,
        }
    );

    // The original scalar target remains active after the update.
    let mut tx = rules.transaction(Request::new("blue"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19991,
        }
    );
}

#[test]
fn target_update_reports_malformed_and_missing_targets() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateTargetById 19002 \"ARGS:fruit\"\n")
            .is_ok()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRuleUpdateTargetById 19002 \"BOGUS:fruit\"\n")
            .unwrap_err()
            .to_string()
            .contains("unsupported variable")
    );
    assert!(Engine
        .load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19003,phase:1,deny\"\nSecRuleUpdateTargetById 19003 \"ARGS:\"\n")
        .is_err());
}

#[test]
fn target_update_excludes_named_candidate_without_hiding_other_selectors() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS:color|ARGS:fruit \"@streq blue\" \"id:19008,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19008 \"!ARGS:fruit\"\n")
        .unwrap();
    let arguments = [
        Argument {
            name: b"fruit",
            value: b"blue",
        },
        Argument {
            name: b"color",
            value: b"blue",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19008
        }
    );
}

#[test]
fn target_update_exclusion_before_definition_and_additions_keep_candidate_identity() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19009 \"ARGS:fruit|!ARGS:fruit\"\nSecRule ARGS:color \"@streq blue\" \"id:19009,phase:1,deny,status:403\"\n")
        .unwrap();
    let fruit = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&fruit));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let color = [Argument {
        name: b"color",
        value: b"blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&color));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19009
        }
    );
}

#[test]
fn target_update_excludes_named_cookie_candidate() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_COOKIES:color|REQUEST_COOKIES:fruit \"@streq blue\" \"id:19010,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 19010 \"!REQUEST_COOKIES:fruit\"\n")
        .unwrap();
    let fruit_header = [Header {
        name: b"Cookie",
        value: b"fruit=blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&fruit_header));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let color_header = [Header {
        name: b"Cookie",
        value: b"color=blue",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&color_header));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19010
        }
    );
}

#[test]
fn unmatched_positive_update_is_ineffective_and_other_rules_still_run() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19012 \"ARGS:fruit\"\nSecRule ARGS:fruit \"@streq blue\" \"id:19013,phase:1,deny,status:403\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19013
        }
    );
}

#[test]
fn target_update_before_definition_adds_target_to_later_rule() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRuleUpdateTargetById 19004 \"ARGS:fruit\"\nSecRule ARGS:color \"@streq blue\" \"id:19004,phase:1,deny,status:403\"\n")
        .unwrap();
    let arguments = [Argument {
        name: b"fruit",
        value: b"blue",
    }];
    let mut transaction = rules.transaction(Request::new("GET").with_arguments(&arguments));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 19004
        }
    );
}

#[test]
fn target_update_rejects_unsupported_variable_families() {
    let err = Engine
        .load("SecRuleEngine On\nSecRule ARGS:color \"@streq blue\" \"id:19005,phase:1,deny\"\nSecRuleUpdateTargetById 19005 \"BOGUS:fruit\"\n")
        .unwrap_err();
    assert!(err.to_string().contains("unsupported variable"));
}

#[test]
fn target_update_rejects_selectors_on_scalar_variables() {
    let err = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:19006,phase:1,deny\"\nSecRuleUpdateTargetById 19006 \"REQUEST_METHOD:fruit\"\n")
        .unwrap_err();
    assert!(err.to_string().contains("unsupported variable"));
}

#[test]
fn args_names_update_selects_argument_names_not_values() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD|ARGS_NAMES \"@streq fruit\" \"id:20801,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20801 \"ARGS_NAMES:fruit\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"label",
            value: b"fruit",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 20801
        }
    );

    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq fruit\" \"id:20802,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20802 \"ARGS_NAMES:fruit\"\n").unwrap();
    let args = [Argument {
        name: b"label",
        value: b"fruit",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn args_names_updates_preserve_order_duplicates_and_empty_labels() {
    // Both duplicate names are candidates; the empty name is a real name, not
    // an absent selector. A later exclusion removes only the named candidate.
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq fruit\" \"id:20803,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20803 \"ARGS_NAMES:fruit|ARGS_NAMES:fruit\"\nSecRuleUpdateTargetById 20803 \"!ARGS_NAMES:fruit\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_NAMES \"@streq fruit\" \"id:20804,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20804 \"ARGS_NAMES:fruit|ARGS_NAMES:fruit\"\n").unwrap();
    let args = [
        Argument {
            name: b"fruit",
            value: b"pear",
        },
        Argument {
            name: b"fruit",
            value: b"plum",
        },
    ];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 20804
        }
    );
}

#[test]
fn args_names_negative_update_suppresses_candidate_and_empty_selector_is_valid() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD|ARGS_NAMES \"@streq fruit\" \"id:20805,phase:1,deny,status:403\"\nSecRuleUpdateTargetById 20805 \"!ARGS_NAMES:fruit\"\n").unwrap();
    let args = [Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_arguments(&args));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:20806,phase:1,deny\"\nSecRuleUpdateTargetById 20806 \"ARGS_NAMES:\"\n").is_err());
}
