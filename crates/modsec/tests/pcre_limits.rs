use modsec::{Engine, Outcome, Request};

#[test]
fn pcre_match_limit_configuration_is_scoped_and_validated() {
    let engine = Engine;
    let default = engine
        .load("SecPcreMatchLimitRecursion 1000\nSecPcreMatchLimit 1000\nSecRuleEngine On\n")
        .unwrap();
    let lower = engine
        .load("SecPcreMatchLimit 10\nSecRuleEngine On\n")
        .unwrap();
    assert!(engine.load("SecPcreMatchLimit 0\n").is_err());
    assert!(engine.load("SecPcreMatchLimit nope\n").is_err());
    assert!(engine.load("SecPcreMatchLimit 10000001\n").is_err());
    assert!(engine.load("SecPcreMatchLimitRecursion nope\n").is_err());

    let rules = |set: &modsec::RuleSet| {
        let mut tx = set.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap()
    };
    assert_eq!(rules(&default), Outcome::Continue);
    assert_eq!(rules(&lower), Outcome::Continue);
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
