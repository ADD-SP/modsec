use modsec::{Engine, Outcome, Request};

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";
#[test]
fn three_independent_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let get = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get.as_bytes(), b"/example"));
    assert_eq!(tx.request_uri(), b"/example");
    assert_eq!(tx.process_request_headers(), Outcome::Continue);
    let post = String::from("POST");
    let mut tx = rules.transaction(Request::with_uri(post.as_bytes(), b"/example"));
    assert_eq!(
        tx.process_request_headers(),
        Outcome::Deny {
            status: 403,
            rule_id: 1001
        }
    );
    let get_again = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get_again.as_bytes(), b"/example"));
    assert_eq!(tx.process_request_headers(), Outcome::Continue);
}

#[test]
fn multiple_rules_decline_then_match_in_source_order() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq PUT\" \"id:10,phase:1,deny,status:401\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:11,phase:1,deny,status:402\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:12,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers(),
        Outcome::Deny {
            status: 402,
            rule_id: 11
        }
    );
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers(), Outcome::Continue);
}
#[test]
fn unsupported_syntax_is_an_error() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecAction \"id:1\"\n")
            .is_err()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule REQUEST_URI \"@streq /\" \"id:1,phase:1,deny\"\n")
            .is_err()
    );
    assert!(Engine.load("SecRuleEngine Invalid\n").is_err());
}

#[test]
fn engine_modes_control_disruptive_actions_and_repeated_mode_uses_last_value() {
    let rule = "SecRule REQUEST_METHOD \"@streq POST\" \"id:8,phase:1,deny,status:418\"\n";
    for (mode, expected) in [
        (
            "On",
            Outcome::Deny {
                status: 418,
                rule_id: 8,
            },
        ),
        ("Off", Outcome::Continue),
        ("DetectionOnly", Outcome::Continue),
    ] {
        let source = format!("SecRuleEngine {mode}\n{rule}");
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(tx.process_request_headers(), expected, "mode {mode}");
    }

    let rules = Engine
        .load(&format!("SecRuleEngine Off\nSecRuleEngine On\n{rule}"))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers(),
        Outcome::Deny {
            status: 418,
            rule_id: 8
        }
    );
}

#[test]
fn engine_mode_case_and_duplicate_directives_match_effective_behavior() {
    let rule = "SecRule REQUEST_METHOD \"@streq POST\" \"id:18,phase:1,deny,status:419\"\n";
    for (source, expected, label) in [
        (
            format!("secruleengine OFF\n{rule}"),
            Outcome::Continue,
            "lowercase directive and uppercase OFF",
        ),
        (
            format!("SecRuleEngine detectiononly\n{rule}"),
            Outcome::Continue,
            "lowercase detectiononly",
        ),
        (
            format!("SecRuleEngine On\nSecRuleEngine Off\n{rule}"),
            Outcome::Continue,
            "On followed by Off",
        ),
        (
            format!("SecRuleEngine Off\nSecRuleEngine On\n{rule}"),
            Outcome::Deny {
                status: 419,
                rule_id: 18,
            },
            "Off followed by On",
        ),
    ] {
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        let mut tx = rules.transaction(Request::new("POST"));
        assert_eq!(tx.process_request_headers(), expected, "{label}");
    }
    assert!(Engine.load("SecRuleEngine bogus\n").is_err());
}
#[test]
fn malformed_rule_reports_line() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule broken\n")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn parser_handles_comments_blank_lines_and_missing_final_newline() {
    let _rules = Engine
        .load("# supported comment\n\nSecRuleEngine On # comment\n")
        .unwrap();

    let rules = Engine
        .load("# heading\n\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:7,phase:1,deny\"")
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers(),
        Outcome::Deny {
            status: 403,
            rule_id: 7
        }
    );
}

#[test]
fn malformed_lexical_input_is_reported_at_its_line() {
    let error = Engine.load("SecRuleEngine On\nSecRule §\n").unwrap_err();
    assert_eq!(error.line(), 2);
}
