//! Independent engine regression for GAP-0001's second exact case.
use modsec::{Engine, Outcome, Request};

#[test]
fn gap_0001_second_exact_case_loads_and_records_message() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:31,phase:1,deny,status:431,log,msg:'paired'\"\n";
    let rules = Engine.load(source).unwrap();

    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 431,
            rule_id: 31,
        }
    );
    assert_eq!(post.messages().len(), 1);
    assert_eq!(post.messages()[0].rule_id, 31);
    assert_eq!(post.messages()[0].message.as_deref(), Some("paired"));

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert!(get.messages().is_empty());
}
