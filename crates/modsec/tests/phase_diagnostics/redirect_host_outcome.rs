use modsec::{Engine, Outcome, Request};

#[test]
fn redirect_is_a_host_observation_and_status_order_is_irrelevant() {
    for actions in [
        "redirect:/fruit/pear,status:307",
        "status:307,redirect:/fruit/pear",
    ] {
        let rules = Engine
            .load(&format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83001,phase:1,{actions}\"\n"))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: 307,
                rule_id: 83001,
                path: "/fruit/pear".to_owned()
            }
        );
    }
}

#[test]
fn redirect_defaults_to_302_and_does_not_leak_between_transactions() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83002,phase:1,redirect:/fruit/apple\"\n").unwrap();
    let mut hit = rules.transaction(Request::new("GET"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Redirect {
            status: 302,
            rule_id: 83002,
            path: "/fruit/apple".to_owned()
        }
    );
    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn redirect_status_selection_matches_v3_fallback_and_default_inheritance() {
    for (requested, expected) in [
        (301, 301),
        (307, 307),
        (200, 302),
        (300, 302),
        (308, 302),
        (403, 302),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83004,phase:1,redirect:/fruit/pear,status:{requested}\"\n"
        )).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: expected,
                rule_id: 83004,
                path: "/fruit/pear".to_owned()
            },
            "requested status {requested}"
        );
    }
    let rules = Engine.load("SecRuleEngine On\nSecDefaultAction \"phase:1,pass,status:307\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83005,redirect:/fruit/pear\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Redirect {
            status: 307,
            rule_id: 83005,
            path: "/fruit/pear".to_owned()
        }
    );
}

#[test]
fn redirect_accepts_inert_absolute_and_scheme_relative_destinations() {
    for destination in [
        "https://example.invalid/fruit",
        "//example.invalid/fruit",
        "fruit/pear",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83003,phase:1,redirect:{destination}\"\n"
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: 302,
                rule_id: 83003,
                path: destination.to_owned()
            }
        );
    }
}

#[test]
fn redirect_mode_gates_match_native_controls() {
    for (mode, expected) in [
        (
            "On",
            Outcome::Redirect {
                status: 302,
                rule_id: 83006,
                path: "/fruit/pear".to_owned(),
            },
        ),
        ("DetectionOnly", Outcome::Continue),
        ("Off", Outcome::Continue),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine {mode}\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83006,phase:1,redirect:/fruit/pear\"\n"
        )).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            expected,
            "mode {mode}"
        );
    }
}

#[test]
fn original_absolute_redirects_and_drop_are_preserved() {
    // Unmodified rules from v3.0.17 actions.json #2/#3 and action-disruptive.json #6.
    for (action, status) in [
        ("redirect:'http://www.google.com'", 302),
        ("status:306,redirect:'http://www.google.com'", 306),
    ] {
        let source =
            format!("SecRuleEngine On\nSecRule ARGS \"@contains test\" \"id:1,t:trim,{action}\"\n");
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(
            b"GET",
            b"/test.pl?param1=   test   &param2=test2",
        ));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status,
                rule_id: 1,
                path: "http://www.google.com".to_owned()
            }
        );
    }
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:'1',phase:request,drop,nolog,t:none\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1
        }
    );
}

#[test]
fn ordinary_and_unconditional_disruptive_actions_use_native_last_selection() {
    for unconditional in [false, true] {
        for (actions, expected) in [
            (
                "drop",
                Outcome::Deny {
                    status: 403,
                    rule_id: 83100,
                },
            ),
            (
                "drop,status:409",
                Outcome::Deny {
                    status: 409,
                    rule_id: 83100,
                },
            ),
            (
                "drop,status:200",
                Outcome::Deny {
                    status: 403,
                    rule_id: 83100,
                },
            ),
            ("drop,pass", Outcome::Continue),
            ("drop,allow", Outcome::Continue),
            (
                "pass,drop",
                Outcome::Deny {
                    status: 403,
                    rule_id: 83100,
                },
            ),
            (
                "redirect:/fruit,drop",
                Outcome::Deny {
                    status: 403,
                    rule_id: 83100,
                },
            ),
            (
                "drop,redirect:https://example.invalid/fruit",
                Outcome::Redirect {
                    status: 302,
                    rule_id: 83100,
                    path: "https://example.invalid/fruit".to_owned(),
                },
            ),
            ("redirect:/fruit,pass", Outcome::Continue),
        ] {
            let rule = if unconditional {
                format!("SecAction \"id:83100,phase:1,{actions}\"")
            } else {
                format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:83100,phase:1,{actions}\"")
            };
            let rules = Engine.load(&format!("SecRuleEngine On\n{rule}\n")).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            assert_eq!(tx.process_request_headers().unwrap(), expected, "{rule}");
        }
    }
}

#[test]
fn redirect_expands_request_and_tx_data_without_fetching_it() {
    for destination in [
        "https://example.invalid/%{REQUEST_METHOD}",
        "//example.invalid/%{TX.fruit}",
        "fruit/%{TX.absent}/pear",
    ] {
        let expected = destination
            .replace("%{REQUEST_METHOD}", "GET")
            .replace("%{TX.fruit}", "apple")
            .replace("%{TX.absent}", "");
        let rules = Engine.load(&format!("SecRuleEngine On\nSecAction \"id:83101,phase:1,setvar:tx.fruit=apple\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83102,phase:1,redirect:'{destination}'\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Redirect {
                status: 302,
                rule_id: 83102,
                path: expected
            }
        );
    }
}

#[test]
fn malformed_redirects_drop_arguments_and_chain_disruption_are_rejected() {
    for actions in [
        "redirect",
        "redirect:''",
        "drop:pear",
        "redirect:/fruit/%{UNKNOWN}",
    ] {
        for prefix in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
            assert!(
                Engine
                    .load(&format!("{prefix} \"id:83103,phase:1,{actions}\"\n"))
                    .is_err(),
                "{prefix} {actions}"
            );
        }
    }
    for action in ["drop", "redirect:/fruit"] {
        assert!(Engine.load(&format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:83104,phase:1,chain\"\nSecRule REQUEST_METHOD \"@streq GET\" \"{action}\"\n")).is_err());
    }
}

#[test]
fn drop_modes_and_redirect_nonredirect_default_status_are_native_compatible() {
    for mode in ["DetectionOnly", "Off"] {
        let rules = Engine.load(&format!("SecRuleEngine {mode}\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83105,phase:1,drop\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    }
    let rules = Engine.load("SecRuleEngine On\nSecDefaultAction \"phase:1,deny,status:406\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:83106,phase:1,redirect:/fruit,block\"\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Redirect {
            status: 302,
            rule_id: 83106,
            path: "/fruit".to_owned()
        }
    );
}

#[test]
fn redirect_member_macros_compose_with_newest_argument_projection() {
    for kind in ["SecRule REQUEST_METHOD \"@streq GET\"", "SecAction"] {
        for selector in ["ARGS.resource", "ARGS:resource"] {
            let rules = Engine.load(&format!(
                "SecRuleEngine On\n{kind} \"id:83020,phase:1,redirect:'https://example.invalid/%{{{selector}}}'\"\n"
            )).unwrap();
            for (uri, value) in [
                ("/garden?resource=peach&resource=plum", "plum"),
                ("/garden?RESOURCE=plum&resource=peach", "peach"),
                ("/garden?resource=plum&resource=", ""),
                ("/garden", ""),
                ("/garden?resource=peach", "peach"),
            ] {
                let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    Outcome::Redirect {
                        status: 302,
                        rule_id: 83020,
                        path: format!("https://example.invalid/{value}"),
                    },
                    "{kind} {selector} {uri}"
                );
            }
        }
    }
}
