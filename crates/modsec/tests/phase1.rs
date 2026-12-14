use modsec::{Engine, Outcome, Request};

const RULES: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n";
#[test]
fn three_independent_transactions() {
    let rules = Engine.load(RULES).unwrap();
    let get = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get.as_bytes(), b"/example"));
    assert_eq!(tx.request_uri(), b"/example");
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let post = String::from("POST");
    let mut tx = rules.transaction(Request::with_uri(post.as_bytes(), b"/example"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1001
        }
    );
    let get_again = String::from("GET");
    let mut tx = rules.transaction(Request::with_uri(get_again.as_bytes(), b"/example"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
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
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 11
        }
    );
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 10
        }
    );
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
fn secaction_executes_setvar_in_phase_one_and_exposes_tx() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:900990,phase:1,pass,nolog,setvar:tx.crs_setup_version=4310\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.tx_get("crs_setup_version").unwrap(),
        Some(b"4310".as_slice())
    );
}

#[test]
fn action_compiler_uses_generated_quoted_action_grammar_and_rejects_unknown_transforms() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:901010,phase:1,t:none,pass,nolog,setvar:'tx.note=one,two'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("note").unwrap(), Some(b"one,two".as_slice()));

    for input in [
        "SecAction \"id:901011,phase:1,t:urlDecodeUni,pass\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:901012,phase:1,t:urlDecodeUni,pass\"\n",
    ] {
        let source = format!("SecRuleEngine On\n{input}");
        assert!(Engine.load(&source).is_err(), "silently accepted {input}");
    }
}

#[test]
fn request_method_uses_compiled_string_and_numeric_operators_with_negation() {
    use modsec::{Engine, Outcome, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@contains PO\" \"id:2001,phase:1,deny,status:401\"\n",
            "SecRule REQUEST_METHOD \"!@streq GET\" \"id:2002,phase:1,deny,status:402\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 2001
        }
    );
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut tx = rules.transaction(Request::new("PUT"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 2002
        }
    );

    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@gt 4\" \"id:2003,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("5"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2003
        }
    );
}

#[test]
fn unsupported_method_operator_is_rejected_during_loading() {
    use modsec::Engine;
    let error = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@rx POST\" \"id:2004,phase:1,deny\"\n")
        .unwrap_err();
    assert_eq!(error.line(), 2);
}

#[test]
fn phase_one_skip_counts_following_rules_only_after_a_match() {
    let skipped = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:31,phase:1,pass,skip:1\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:32,phase:1,deny,status:402\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:33,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = skipped.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 33
        }
    );

    let unskipped = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:41,phase:1,pass\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:42,phase:1,deny,status:402\"\n",
        ))
        .unwrap();
    let mut tx = unskipped.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 402,
            rule_id: 42
        }
    );

    let skip_last = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:51,phase:1,pass,skip:3\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:52,phase:1,deny\"\n",
        ))
        .unwrap();
    let mut tx = skip_last.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);

    let mut tx = skipped.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn malformed_skip_argument_is_rejected_during_loading() {
    for argument in ["", "nope", "-1", "'1'"] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:61,phase:1,pass,skip:{argument}\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted skip:{argument}");
    }
}

#[test]
fn skip_after_marker_resumes_after_marker_and_only_after_a_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:71,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:72,phase:1,deny,status:402\"\n",
            "SecMarker END\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:73,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 73
        }
    );
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn skip_after_bypasses_tx_assignment_then_resumes_ordered_updates_per_transaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:74,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:75,phase:1,pass,setvar:TX.path=before\"\n",
            "SecMarker END\n",
            "SecAction \"id:76,phase:1,pass,setvar:TX.resumed=after\"\n",
        ))
        .unwrap();

    let mut post = rules.transaction(Request::new("POST"));
    assert_eq!(post.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(post.tx_get("path").unwrap(), None);
    assert_eq!(post.tx_get("resumed").unwrap(), Some(b"after".as_slice()));

    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(get.tx_get("path").unwrap(), Some(b"before".as_slice()));
    assert_eq!(get.tx_get("resumed").unwrap(), Some(b"after".as_slice()));

    // A fresh transaction must not inherit either transaction's TX value.
    let mut fresh_post = rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh_post.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(fresh_post.tx_get("path").unwrap(), None);
    assert_eq!(
        fresh_post.tx_get("resumed").unwrap(),
        Some(b"after".as_slice())
    );
}

#[test]
fn skip_after_repeated_matches_and_missing_marker() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:81,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:82,phase:1,pass,skipAfter:END\"\n",
            "SecMarker END\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:83,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 83
        }
    );
    let missing = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:84,phase:1,pass,skipAfter:ABSENT\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:85,phase:1,deny,status:405\"\n",
        ))
        .unwrap();
    let mut tx = missing.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let mut tx = missing.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 405,
            rule_id: 85
        }
    );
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
        tx.process_request_headers().unwrap(),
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
fn public_transaction_tx_state_is_byte_preserving_and_isolated() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let bytes = [0, 0xff, b'x'];
    let mut first = rules.transaction(Request::new("GET"));
    let second = rules.transaction(Request::new("GET"));
    first.tx_set("TX.sample", &bytes).unwrap();
    assert_eq!(first.tx_get("sample").unwrap(), Some(bytes.as_slice()));
    assert_eq!(second.tx_get("TX.sample").unwrap(), None);
}

#[test]
fn executes_original_crs_setup_and_paranoia_defaults_with_absent_and_presupplied_tx() {
    // Unmodified excerpts from pinned CRS 4.31.0, including complete statement
    // boundaries (setup lines 947-955; initialization lines 116-134).
    const CRS: &str = "/opt/owasp-crs-4.31.0";
    fn physical_lines(path: &str, first: usize, last: usize) -> String {
        let content = std::fs::read_to_string(format!("{CRS}/{path}")).unwrap();
        let lines: Vec<_> = content.lines().collect();
        lines[first - 1..last].join("\n") + "\n"
    }
    let setup = physical_lines("crs-setup.conf.example", 947, 955);
    let initialization = physical_lines("rules/REQUEST-901-INITIALIZATION.conf", 116, 134);
    let source = format!("SecRuleEngine On\n{setup}{initialization}");
    let rules = Engine.load(&source).unwrap();
    let mut missing = rules.transaction(Request::new("GET"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        missing.tx_get("crs_setup_version").unwrap(),
        Some(b"4310".as_slice())
    );
    assert_eq!(
        missing.tx_get("blocking_paranoia_level").unwrap(),
        Some(b"1".as_slice())
    );
    assert_eq!(
        missing.tx_get("detection_paranoia_level").unwrap(),
        Some(b"1".as_slice())
    );

    let mut existing = rules.transaction(Request::new("GET"));
    existing.tx_set("blocking_paranoia_level", b"3").unwrap();
    existing.tx_set("detection_paranoia_level", b"4").unwrap();
    assert_eq!(
        existing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        existing.tx_get("blocking_paranoia_level").unwrap(),
        Some(b"3".as_slice())
    );
    assert_eq!(
        existing.tx_get("detection_paranoia_level").unwrap(),
        Some(b"4".as_slice())
    );
}

#[test]
fn failed_phase_execution_stays_failed_on_retry() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:990001,phase:1,pass,nolog,setvar:tx.before=done\"\n",
            "SecAction \"id:990002,phase:1,pass,nolog,setvar:tx.after=%{TX.missing}\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::state::StateError::MissingVariable(_))
    ));
    assert_eq!(tx.tx_get("before").unwrap(), Some(b"done".as_slice()));
    assert_eq!(
        tx.process_request_headers(),
        Err(modsec::state::StateError::PreviousExecutionFailed)
    );
    assert_eq!(tx.tx_get("before").unwrap(), Some(b"done".as_slice()));
}
