use modsec::{Engine, Outcome, Request};

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";

#[test]
fn engine_applies_transform_order_and_t_none_reset_per_rule_and_transaction() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq post\" \"id:20,phase:1,deny,t:urlDecode,t:lowercase\"\n",
        "SecRule REQUEST_METHOD \"@streq post\" \"id:21,phase:1,deny,t:lowercase,t:urlDecode\"\n",
    )).unwrap();
    let mut ordered = rules.transaction(Request::with_uri(b"%50OST", b"/same"));
    assert_eq!(
        ordered.process_request_headers(),
        Outcome::Deny {
            status: 403,
            rule_id: 20
        }
    );
    assert_eq!(ordered.request_uri(), b"/same");
    let reverse_rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq post\" \"id:21,phase:1,deny,t:lowercase,t:urlDecode\"\n",
    )).unwrap();
    let mut reversed = reverse_rules.transaction(Request::new("%50OST"));
    assert_eq!(reversed.process_request_headers(), Outcome::Continue);

    let reset = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:22,phase:1,deny,t:lowercase,t:none\"\n",
        ))
        .unwrap();
    let mut untouched = reset.transaction(Request::new("post"));
    assert_eq!(untouched.process_request_headers(), Outcome::Continue);
    let mut matches_next_tx = reset.transaction(Request::new("POST"));
    assert_eq!(
        matches_next_tx.process_request_headers(),
        Outcome::Deny {
            status: 403,
            rule_id: 22
        }
    );
}

#[test]
fn unimplemented_transformation_is_an_explicit_load_error() {
    let error = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:23,phase:1,deny,t:unknownTransform\"\n").unwrap_err();
    assert!(error.to_string().contains("unsupported transformation"));
}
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
