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
fn response_mime_lists_gate_phase_four_rules() {
    for directive in [
        "SecResponseBodyMimeType \"application/json text/plain\"\n",
        "SecResponseBodyMimeType application/json text/plain\n",
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeTypesClear\n{directive}SecRule REQUEST_METHOD \"@streq GET\" \"id:9001,phase:4,deny,status:403\"\n"
        )).unwrap();
        let json = [modsec::Header {
            name: b"Content-Type",
            value: b"application/json; charset=utf-8",
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_headers(&json)
                .with_response_body(b"{}"),
        );
        assert_eq!(
            tx.process_response_body().unwrap(),
            Outcome::Deny {
                status: 403,
                rule_id: 9001
            }
        );
        let html = [modsec::Header {
            name: b"Content-Type",
            value: b"text/html",
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_headers(&html)
                .with_response_body(b"<p>"),
        );
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    }
}

#[test]
fn malformed_response_mime_list_is_rejected() {
    for value in ["", "application", "application/json; charset=utf-8"] {
        assert!(
            Engine
                .load(&format!("SecResponseBodyMimeType {value}\n"))
                .is_err()
        );
    }
}

#[test]
fn response_mime_types_clear_removes_defaults_before_custom_types() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecResponseBodyAccess On\n",
            "SecResponseBodyMimeTypesClear\n",
            "SecResponseBodyMimeType application/json\n",
            "SecRule RESPONSE_BODY \"@contains marker\" \"id:9002,phase:4,deny,status:403\"\n",
        ))
        .unwrap();
    for (content_type, body, expected) in [
        (
            b"application/json".as_slice(),
            b"marker".as_slice(),
            Outcome::Deny {
                status: 403,
                rule_id: 9002,
            },
        ),
        (
            b"text/plain".as_slice(),
            b"marker".as_slice(),
            Outcome::Continue,
        ),
    ] {
        let headers = [modsec::Header {
            name: b"Content-Type",
            value: content_type,
        }];
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_response_headers(&headers)
                .with_response_body(body),
        );
        assert_eq!(tx.process_response_body().unwrap(), expected);
    }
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
fn skip_after_state_is_phase_local_across_public_transaction_phases() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8601,phase:1,pass,setvar:TX.early=seen\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8602,phase:1,pass,skipAfter:END\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8603,phase:1,deny,status:460\"\n",
            "SecMarker END\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:8604,phase:3,deny,status:461\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST").with_response_status(201));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("early").unwrap(), Some(b"seen".as_slice()));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 461,
            rule_id: 8604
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
fn phase_one_compares_tx_values_in_order_with_string_numeric_and_dynamic_rhs() {
    use modsec::{Engine, Outcome, Request};
    let engine = Engine;
    let source = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:71,phase:1,pass,setvar:TX.name=ready"
SecRule TX:name "@streq ready" "id:72,phase:1,pass,setvar:TX.number=12"
SecRule TX:number "@eq 12" "id:73,phase:1,pass,setvar:TX.expected=12"
SecRule TX:number "@ge %{TX.expected}" "id:74,phase:1,deny,status:409"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers(),
        Ok(Outcome::Deny {
            status: 409,
            rule_id: 74
        })
    );

    let source = r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq POST" "id:81,phase:1,pass,setvar:TX.empty="
SecRule TX:empty "@streq " "id:82,phase:1,deny,status:410"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers(),
        Ok(Outcome::Deny {
            status: 410,
            rule_id: 82
        })
    );

    let source = r#"SecRuleEngine On
SecRule TX:missing "@streq " "id:90,phase:1,deny,status:411"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers(), Ok(Outcome::Continue));

    let source = r#"SecRuleEngine On
SecRule TX:missing "!@streq x" "id:91,phase:1,deny,status:411"
"#;
    let rules = engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers(),
        Ok(Outcome::Deny {
            status: 411,
            rule_id: 91
        })
    );
}

#[test]
fn public_engine_compares_tx_values_with_dynamic_rhs_and_negation() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:mode \"@streq %{TX.expected}\" \"id:3001,phase:1,deny,status:401\"\n",
            "SecRule TX:score \"@ge %{TX.threshold}\" \"id:3002,phase:1,deny,status:402\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("TX.mode", b"block").unwrap();
    tx.tx_set("TX.expected", b"block").unwrap();
    tx.tx_set("TX.score", b"7tail").unwrap();
    tx.tx_set("TX.threshold", b"7").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 401,
            rule_id: 3001
        }
    );
}

#[test]
fn public_engine_applies_operator_negation_to_tx_values() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule TX:mode \"!@streq other\" \"id:3003,phase:1,deny,status:403\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("mode", b"block").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 3003
        }
    );
}

#[test]
fn public_engine_preserves_empty_and_missing_tx_distinction_for_lookup() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("TX.empty", b"").unwrap();
    assert_eq!(tx.tx_get("empty").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("missing").unwrap(), None);
}

#[test]
fn public_engine_numeric_operator_accepts_leading_vertical_tab() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@gt 1" "id:3004,phase:1,deny""#,
            "\n"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"\x0b2", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 3004
        }
    );
}

#[test]
fn public_engine_executes_original_crs_901_default_score_and_threshold_group() {
    // These are the original REQUEST-901-INITIALIZATION.conf rules (including
    // their action RHSs), without rewriting the SecLang inputs.
    let rules = Engine.load(r#"SecRuleEngine On
SecRule &TX:inbound_anomaly_score_threshold "@eq 0" "id:901100,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.inbound_anomaly_score_threshold=5'"
SecRule &TX:outbound_anomaly_score_threshold "@eq 0" "id:901110,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.outbound_anomaly_score_threshold=4'"
SecRule &TX:reporting_level "@eq 0" "id:901111,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.reporting_level=4'"
SecRule &TX:early_blocking "@eq 0" "id:901115,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.early_blocking=0'"
SecRule &TX:sampling_percentage "@eq 0" "id:901130,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.sampling_percentage=100'"
SecRule &TX:critical_anomaly_score "@eq 0" "id:901140,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.critical_anomaly_score=5'"
SecRule &TX:error_anomaly_score "@eq 0" "id:901141,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.error_anomaly_score=4'"
SecRule &TX:warning_anomaly_score "@eq 0" "id:901142,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.warning_anomaly_score=3'"
SecRule &TX:notice_anomaly_score "@eq 0" "id:901143,phase:1,pass,nolog,tag:'OWASP_CRS',ver:'OWASP_CRS/4.31.0',setvar:'tx.notice_anomaly_score=2'"
"#).unwrap();

    let names = [
        ("inbound_anomaly_score_threshold", b"5".as_slice()),
        ("outbound_anomaly_score_threshold", b"4".as_slice()),
        ("reporting_level", b"4".as_slice()),
        ("early_blocking", b"0".as_slice()),
        ("sampling_percentage", b"100".as_slice()),
        ("critical_anomaly_score", b"5".as_slice()),
        ("error_anomaly_score", b"4".as_slice()),
        ("warning_anomaly_score", b"3".as_slice()),
        ("notice_anomaly_score", b"2".as_slice()),
    ];
    let mut defaults = rules.transaction(Request::new("GET"));
    assert_eq!(
        defaults.process_request_headers().unwrap(),
        Outcome::Continue
    );
    for (name, value) in names {
        assert_eq!(defaults.tx_get(name).unwrap(), Some(value), "{name}");
    }

    let mut configured = rules.transaction(Request::new("GET"));
    for (name, _) in names {
        configured.tx_set(name, b"77").unwrap();
    }
    assert_eq!(
        configured.process_request_headers().unwrap(),
        Outcome::Continue
    );
    for (name, _) in names {
        assert_eq!(
            configured.tx_get(name).unwrap(),
            Some(b"77".as_slice()),
            "{name}"
        );
    }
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

#[test]
fn phase_two_dispatches_in_order_after_phase_one_state() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:8101,phase:1,pass,setvar:tx.stage=ready\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:8102,phase:2,deny,status:409\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 8102
        }
    );
    assert_eq!(tx.tx_get("stage").unwrap(), Some(b"ready".as_slice()));
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);

    let mut other = rules.transaction(Request::new("GET"));
    assert_eq!(other.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(other.process_request_body().unwrap(), Outcome::Continue);
}

#[test]
fn response_status_dispatches_phase_three_and_five_once() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:8201,phase:3,deny,status:451\"\n",
            "SecRule RESPONSE_STATUS \"@eq 201\" \"id:8202,phase:5,deny,status:452\"\n",
        ))
        .unwrap();
    let mut matching = rules.transaction(Request::new("GET").with_response_status(201));
    assert_eq!(
        matching.process_response_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 8201
        }
    );
    assert_eq!(
        matching.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        matching.process_logging().unwrap(),
        Outcome::Deny {
            status: 452,
            rule_id: 8202
        }
    );
    assert_eq!(matching.process_logging().unwrap(), Outcome::Continue);

    let mut nonmatching = rules.transaction(Request::new("GET").with_response_status(202));
    assert_eq!(
        nonmatching.process_response_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(nonmatching.process_logging().unwrap(), Outcome::Continue);
}

#[test]
fn response_body_phase_requires_explicit_access_and_borrows_operand() {
    use modsec::{Engine, Outcome, Request};
    let source = "SecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_BODY \"@contains marker\" \"id:8301,phase:4,deny,status:454\"\n";
    let rules = Engine.load(source).unwrap();
    let body = b"prefix marker suffix";
    let mut tx = rules.transaction(Request::new("GET").with_response_body(body));
    assert_eq!(tx.response_body().unwrap().as_ptr(), body.as_ptr());
    assert_eq!(
        tx.process_response_body().unwrap(),
        Outcome::Deny {
            status: 454,
            rule_id: 8301
        }
    );
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);

    let no_match = Engine.load(source).unwrap();
    let mut tx = no_match.transaction(Request::new("GET").with_response_body(b"other"));
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);

    let off = Engine
        .load(&source.replace("SecResponseBodyAccess On", "SecResponseBodyAccess Off"))
        .unwrap();
    let mut tx = off.transaction(Request::new("GET").with_response_body(body));
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
}

#[test]
fn response_body_access_defaults_off_and_invalid_values_are_rejected() {
    use modsec::{Engine, Outcome, Request};
    let rule = "SecRuleEngine On\nSecRule RESPONSE_BODY \"@contains x\" \"id:8302,phase:4,deny\"\n";
    let rules = Engine.load(rule).unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_body(b"x"));
    assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
    assert!(
        Engine
            .load(&format!("SecResponseBodyAccess Maybe\n{rule}"))
            .is_err()
    );
    for malformed in [
        "SecResponseBodyAccess OnExtra",
        "SecResponseBodyAccess On trailing",
        "SecResponseBodyAccess",
    ] {
        assert!(
            Engine.load(&format!("{malformed}\n{rule}")).is_err(),
            "accepted malformed directive: {malformed}"
        );
    }
}
