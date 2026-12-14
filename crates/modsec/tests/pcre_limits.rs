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
fn low_match_limit_changes_benign_fruit_rule_matching() {
    let default = fruit_rules("");
    let low = fruit_rules("SecPcreMatchLimit 1\n");

    assert_eq!(
        fruit_result(&default).unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 73010
        }
    );
    assert!(fruit_result(&low).is_err());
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
    assert!(
        engine
            .load("SecPcreMatchLimit 0\nSecRuleEngine On\n")
            .is_err()
    );
    assert!(engine.load("SecPcreMatchLimit nope\n").is_err());
    assert!(engine.load("SecPcreMatchLimit 10000001\n").is_err());
    assert!(engine.load("SecPcreMatchLimitRecursion nope\n").is_err());

    let last_high = fruit_rules("SecPcreMatchLimit 1\nSecPcreMatchLimit 1000\n");
    let last_low = fruit_rules("SecPcreMatchLimit 1000\nSecPcreMatchLimit 1\n");
    assert_eq!(
        fruit_result(&last_high).unwrap(),
        fruit_result(&omitted).unwrap()
    );
    assert!(fruit_result(&last_low).is_err());

    let low = fruit_rules("SecPcreMatchLimit 1\n");
    assert!(fruit_result(&low).is_err());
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
