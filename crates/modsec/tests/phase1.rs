use modsec::{Engine, Outcome, Request};

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";
#[test]
fn three_independent_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let get = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get.as_bytes(), b"/example"));
    assert_eq!(tx.uri(), b"/example");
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

#[test]
fn validate_byte_range_runs_through_engine_and_method_field() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@validateByteRange 65-90\" \"id:88,phase:1,deny,status:406\"\n",
    )).unwrap();
    let mut valid = rules.transaction(Request::with_uri(b"POST", b"/"));
    assert_eq!(valid.process_request_headers(), Outcome::Continue);
    let mut invalid = rules.transaction(Request::with_uri(b"PoST", b"/"));
    assert_eq!(
        invalid.process_request_headers(),
        Outcome::Deny {
            status: 406,
            rule_id: 88
        }
    );
}

#[test]
fn validate_byte_range_parameter_errors_are_typed_load_failures() {
    let error = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@validateByteRange 256\" \"id:89,phase:1,deny\"\n",
        ))
        .unwrap_err();
    assert_eq!(error.line(), 2);
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .downcast_ref::<modsec::validation::ByteRangeError>()
            .is_some()
    );
}

#[test]
fn url_and_utf8_encoding_validators_match_binary_request_methods() {
    let url = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@validateUrlEncoding\" \"id:90,phase:1,deny\"\n"
        ))
        .unwrap();
    let mut valid = url.transaction(Request::with_uri(b"/x%2f", b"/"));
    assert_eq!(valid.process_request_headers(), Outcome::Continue);
    let mut invalid = url.transaction(Request::with_uri(b"/x%G0", b"/"));
    assert_eq!(
        invalid.process_request_headers(),
        Outcome::Deny {
            status: 403,
            rule_id: 90
        }
    );
    let utf8 = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@validateUtf8Encoding\" \"id:91,phase:1,deny\"\n"
        ))
        .unwrap();
    let mut valid = utf8.transaction(Request::new("é😀"));
    assert_eq!(valid.process_request_headers(), Outcome::Continue);
    let mut non_utf8 = utf8.transaction(Request::with_uri(&[0xff], b"/"));
    assert_eq!(
        non_utf8.process_request_headers(),
        Outcome::Deny {
            status: 403,
            rule_id: 91
        }
    );
}
