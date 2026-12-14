use modsec::{Engine, Outcome, Request};

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";
#[test]
fn three_independent_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let get = String::from("GET");
    let mut tx = rules.transaction(Request::new(&get));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let post = String::from("POST");
    let mut tx = rules.transaction(Request::new(&post));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1001
        }
    );
    let get_again = String::from("GET");
    let mut tx = rules.transaction(Request::new(&get_again));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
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
    assert!(Engine.load("SecRuleEngine Off\n").is_err());
}
#[test]
fn malformed_rule_reports_line() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule broken\n")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn regex_rules_compile_and_match_substrings() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx ^(POST|PUT)\" \"id:2001,phase:1,deny,status:451\"").unwrap();
    assert_eq!(
        rules
            .transaction(Request::new("POST"))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 2001
        }
    );
    assert_eq!(
        rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
}

#[test]
fn invalid_regex_is_a_load_error() {
    let error = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx (\" \"id:2002,phase:1,deny\"")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn regex_runtime_error_is_returned_to_host() {
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx (*LIMIT_MATCH=1)(a|b)+$\" \"id:3001,phase:1,deny\"").unwrap();
    let subject = "ab".repeat(100);
    let mut tx = rules.transaction(Request::new(&subject));
    let error = tx.process_request_headers().unwrap_err();
    assert_eq!(error.rule_id(), 3001);
    assert!(std::error::Error::source(&error).is_some());
}
