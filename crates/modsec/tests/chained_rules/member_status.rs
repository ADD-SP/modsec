use modsec::{Engine, Outcome, Request};

fn outcome(starter: &str, members: &str, defaults: &str) -> Outcome {
    let source = format!(
        "SecRuleEngine On\n{defaults}SecRule REQUEST_METHOD \"@streq GET\" \"id:9701,phase:1,{starter},chain\"\n{members}"
    );
    let rules = Engine.load(&source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap()
}

#[test]
fn fully_matched_status_only_member_contributes_437() {
    assert_eq!(
        outcome(
            "deny",
            "SecRule REQUEST_METHOD \"@streq GET\" \"status:437\"\n",
            ""
        ),
        Outcome::Deny {
            status: 437,
            rule_id: 9701
        }
    );
}

#[test]
fn unmatched_status_only_member_has_no_effect() {
    assert_eq!(
        outcome(
            "deny",
            "SecRule REQUEST_METHOD \"@streq POST\" \"status:437\"\n",
            ""
        ),
        Outcome::Continue
    );
}
