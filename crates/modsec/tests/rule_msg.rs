use modsec::{Engine, Outcome, Request};

#[test]
fn rule_message_is_visible_only_on_the_current_rule() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:901,phase:1,pass,nolog,msg:fruit-label\"\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:902,phase:1,deny,status:419,msg:other-label\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Continue,
        "the second rule must not see the prior rule's message"
    );

    let matching_control = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:903,phase:1,deny,status:419,msg:fruit-label\"\n",
        ))
        .unwrap();
    let mut tx = matching_control.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 903
        }
    );
}

#[test]
fn rule_message_absent_is_not_a_candidate_and_selector_case_is_insensitive() {
    let absent = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RULE:msg \"@streq fruit-label\" \"id:904,phase:1,deny,status:419\"\n",
        ))
        .unwrap();
    let mut tx = absent.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let alternate = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule rule:MSG \"@streq fruit-label\" \"id:905,phase:1,deny,status:419,msg:fruit-label\"\n",
        ))
        .unwrap();
    let mut tx = alternate.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 905
        }
    );
}
