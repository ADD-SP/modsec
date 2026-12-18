//! Physical terminal Rev scanner boundaries, through the public loader.
use modsec::{Engine, Outcome, Request, RuleLabelLookup};

#[test]
fn bare_terminal_revision_retains_outer_quote_padding_and_physical_ending() {
    for declaration in ["SecRule REQUEST_METHOD \"@streq GET\"", "SecAction"] {
        for value in ["berry-r9", " berry-r9  ", "pear\\", "%{TX.fruit}", ""] {
            for ending in ["", "\n", "\r\n", "\n\n"] {
                for padding in ["", " \t"] {
                    let source = format!(
                        "SecRuleEngine On\n{declaration} \"id:293901,phase:1,pass,log,msg:'fruit',rev:{value}\"{padding}{ending}"
                    );
                    let rules = Engine
                        .load(&source)
                        .unwrap_or_else(|e| panic!("{source:?}: {e}"));
                    let expected = format!("{value}\"{padding}{ending}");
                    let RuleLabelLookup::Rule(label) = rules.rule_label(293901) else {
                        panic!("missing rule");
                    };
                    assert_eq!(label.revision, Some(expected.as_str()), "{source:?}");
                    for method in ["GET", "POST", "GET"] {
                        let mut tx = rules.transaction(Request::new(method));
                        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                        if declaration == "SecAction" || method == "GET" {
                            assert_eq!(
                                tx.messages()[0].revision.as_deref(),
                                Some(expected.as_str())
                            );
                        } else {
                            assert!(tx.messages().is_empty());
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn quoted_and_comma_delimited_revision_controls_do_not_gain_framing() {
    for declaration in ["SecRule REQUEST_METHOD \"@streq GET\"", "SecAction"] {
        for actions in [
            "rev:'berry-r9'",
            "rev:berry-r9,log",
            "rev:'pear\\'",
            "rev:'berry-r9',rev:plum,log",
        ] {
            let expected = if actions.contains("plum") {
                "plum"
            } else if actions.contains("pear") {
                "pear\\"
            } else {
                "berry-r9"
            };
            for ending in ["", "\n", "\r\n"] {
                let rules = Engine.load(&format!("SecRuleEngine On\n{declaration} \"id:293901,phase:1,pass,log,{actions}\"{ending}")).unwrap();
                let RuleLabelLookup::Rule(label) = rules.rule_label(293901) else {
                    panic!("missing rule");
                };
                assert_eq!(label.revision, Some(expected));
            }
        }
    }
}

#[test]
fn terminal_rev_changes_its_own_rule_candidate_not_the_operator() {
    for (actions, expected_messages) in [
        ("rev:berry-r9", 0),
        ("rev:'berry-r9'", 1),
        ("rev:berry-r9,log", 1),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule RULE:rev \"@streq berry-r9\" \"id:293901,phase:1,pass,log,{actions}\"\n")).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), expected_messages);
    }
}

#[test]
fn malformed_revision_and_prior_action_still_reject() {
    for actions in ["rev:'", "rev:'berry", "rev:berry'", "notAnAction,rev:berry"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule REQUEST_METHOD \"@streq GET\" \"id:293901,phase:1,pass,{actions}\"\n"
                ))
                .is_err()
        );
    }
}
