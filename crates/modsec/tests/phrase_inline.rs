use modsec::{Engine, Outcome, Request};

fn evaluate(operator: &str, method: &str) -> Outcome {
    let source = format!(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"{operator}\" \"id:77,phase:1,deny,status:418\"\n"
    );
    let rules = Engine.load(&source).unwrap();
    rules
        .transaction(Request::new(method))
        .process_request_headers()
        .unwrap()
}

#[test]
fn inline_pm_matches_any_phrase_case_insensitively_and_nonmatches() {
    assert_eq!(
        evaluate("@pm GET POST", "POST"),
        Outcome::Deny {
            status: 418,
            rule_id: 77
        }
    );
    assert_eq!(
        evaluate("@pm GET POST", "gEt"),
        Outcome::Deny {
            status: 418,
            rule_id: 77
        }
    );
    assert_eq!(evaluate("@pm GET POST", "PUT"), Outcome::Continue);
}

#[test]
fn inline_pm_negation_and_invalid_empty_operand() {
    assert_eq!(
        evaluate("!@pm GET POST", "PUT"),
        Outcome::Deny {
            status: 418,
            rule_id: 77
        }
    );
    assert_eq!(evaluate("!@pm GET POST", "GET"), Outcome::Continue);
    let empty = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@pm   \" \"id:77,phase:1,deny\"\n";
    assert!(Engine.load(empty).is_err());
    let empty_negated =
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"!@pm \" \"id:77,phase:1,deny\"\n";
    assert!(Engine.load(empty_negated).is_err());
}

#[test]
fn malformed_unsupported_operator_remains_a_load_error() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@pm\" \"id:77,phase:1,deny\"\n")
            .is_err()
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx foo\" \"id:77,phase:1,deny\"\n")
            .is_err()
    );
}
