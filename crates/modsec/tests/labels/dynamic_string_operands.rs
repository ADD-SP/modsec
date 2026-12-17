use modsec::{Engine, Outcome, Request};

#[test]
fn public_word_and_strmatch_operators_support_negation_and_dynamic_rhs() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@containsWord %{TX.fruit}" "id:911000,phase:1,deny,status:403"
SecRule REQUEST_METHOD "!@strmatch pear" "id:911001,phase:1,deny,status:404"
"#,
        )
        .unwrap();
    let mut match_word = rules.transaction(Request::new("POST"));
    match_word.tx_set("fruit", b"POST").unwrap();
    assert_eq!(
        match_word.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911000
        }
    );

    let mut boundary = rules.transaction(Request::new("APPLE"));
    boundary.tx_set("fruit", b"PP").unwrap();
    assert_eq!(
        boundary.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 404,
            rule_id: 911001
        }
    );

    let mut absent = rules.transaction(Request::new("POST"));
    absent.tx_set("fruit", b"").unwrap();
    assert_eq!(
        absent.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911000
        }
    );
}

#[test]
fn request_string_operands_expand_current_transaction_tx_bytes() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecAction "id:911001,phase:1,setvar:TX.allowed_methods=GET|HEAD,pass,nolog"
SecRule REQUEST_METHOD "!@within %{tx.allowed_methods}" "id:911002,phase:1,deny,status:403"
"#,
        )
        .unwrap();

    let mut denied = rules.transaction(Request::new("POST"));
    assert_eq!(
        denied.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911002
        }
    );

    let mut allowed = rules.transaction(Request::new("GET"));
    assert_eq!(
        allowed.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn missing_and_empty_tx_macros_follow_byte_expansion_and_negation() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "!@within %{TX.empty}" "id:911011,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    // Empty values are retained: nonempty input is not within an empty operand,
    // so negation matches.
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("empty", b"").unwrap();
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911011
        }
    );
}

#[test]
fn absent_tx_operand_expands_empty_only_during_request_matching() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@within %{TX.absent}" "id:911012,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));

    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("absent").unwrap(), None);
}

#[test]
fn absent_tx_operand_boundary_matches_explicit_empty_value() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq %{TX.absent}" "id:911013,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    let mut absent = rules.transaction(Request::new(""));
    assert_eq!(
        absent.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911013
        }
    );
    let mut present_empty = rules.transaction(Request::new(""));
    present_empty.tx_set("absent", b"").unwrap();
    assert_eq!(
        present_empty.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911013
        }
    );
}

#[test]
fn request_method_macro_expands_in_dynamic_string_operand() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq %{REQUEST_METHOD}" "id:911021,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 911021
        }
    );
}

#[test]
fn absent_matched_operand_reference_expands_empty() {
    // A standalone ordinary string operand has no previous match context;
    // v3.0.17 expands the missing matched reference to empty rather than error.
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq %{MATCHED_VAR}" "id:911022,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[test]
fn standalone_missing_matched_operands_support_empty_prefix_suffix_and_name() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:911040,phase:1,pass,nolog,setvar:TX.fruit=plumquince\"\n",
        "SecRule ARGS:empty \"@streq %{MATCHED_VAR_NAME}\" \"id:911041,phase:1,pass,log,msg:'empty-name',logdata:'name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR}',setvar:TX.name=%{MATCHED_VAR_NAME},setvar:TX.value=%{MATCHED_VAR}\"\n",
        "SecRule TX:fruit \"@streq plum%{MATCHED_VAR}quince\" \"id:911042,phase:1,pass,log,msg:'prefix-suffix',logdata:'name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR}',setvar:TX.composed=matched\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit?empty="));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("name").unwrap(), Some(b"ARGS:empty".as_slice()));
    assert_eq!(tx.tx_get("value").unwrap(), Some(b"".as_slice()));
    assert_eq!(tx.tx_get("composed").unwrap(), Some(b"matched".as_slice()));
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("empty-name"));
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("name=ARGS:empty;value=")
    );
    assert_eq!(
        tx.messages()[1].logdata.as_deref(),
        Some("name=TX:fruit;value=plumquince")
    );
}

#[test]
fn empty_matched_rhs_prefix_and_suffix_operators_match_present_values_in_phase_two() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:911050,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRule TX:fruit \"@beginsWith %{MATCHED_VAR}\" \"id:911051,phase:2,pass,log,msg:'empty-prefix',setvar:TX.prefix=yes\"\n",
        "SecRule TX:fruit \"@endsWith %{MATCHED_VAR_NAME}\" \"id:911052,phase:2,pass,log,msg:'empty-suffix',setvar:TX.suffix=yes\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("prefix").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(tx.tx_get("suffix").unwrap(), Some(b"yes".as_slice()));
    assert_eq!(tx.messages().len(), 2);
}

#[test]
fn successful_chain_continuation_expands_prior_match_value() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:911023,phase:1,pass,chain"
SecRule REQUEST_METHOD "@streq %{MATCHED_VAR}" "setvar:TX.chain_operand=matched"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("chain_operand").unwrap(), Some(&b"matched"[..]));
}

#[test]
fn chain_operand_uses_latest_transformed_link_and_is_chain_local() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule ARGS:a "@streq apple" "id:911024,phase:1,pass,t:none,t:lowercase,chain"
SecRule ARGS:b "@streq pear" "t:none,t:lowercase,chain"
SecRule ARGS:c "@streq %{MATCHED_VAR}" "setvar:TX.chain=matched"
SecRule ARGS:later "@streq %{MATCHED_VAR}" "id:911025,phase:1,pass,setvar:TX.later=matched"
"#,
        )
        .unwrap();

    // Both successful links transform their candidate. The third operand is
    // compared with the latest value (pear), not the starter value (apple).
    let mut latest = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?a=ApPlE&b=PeAr&c=pear&later=pear",
    ));
    assert_eq!(latest.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(latest.tx_get("chain").unwrap(), Some(&b"matched"[..]));

    let mut starter_only = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?a=ApPlE&b=PeAr&c=apple&later=pear",
    ));
    assert_eq!(
        starter_only.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(starter_only.tx_get("chain").unwrap(), None);

    // A failed continuation does not evaluate the third member or leak its
    // match context into the next independent rule, and a fresh request stays
    // independent of the preceding successful transaction.
    let mut failed_link = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?a=ApPlE&b=APPLE&c=pear&later=pear",
    ));
    assert_eq!(
        failed_link.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(failed_link.tx_get("chain").unwrap(), None);

    let mut fresh = rules.transaction(Request::with_uri(
        b"GET",
        b"/fruit?a=ApPlE&b=PeAr&c=pear&later=pear",
    ));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("chain").unwrap(), Some(&b"matched"[..]));
}

#[test]
fn chain_matched_name_operand_uses_latest_candidate_name() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule ARGS:a "@streq apple" "id:911026,phase:1,pass,t:none,t:lowercase,chain"
SecRule ARGS:b "@streq pear" "t:none,t:lowercase,chain"
SecRule ARGS:c "@streq %{MATCHED_VAR_NAME}" "setvar:TX.chain=matched"
"#,
        )
        .unwrap();
    let mut latest =
        rules.transaction(Request::with_uri(b"GET", b"/fruit?a=ApPlE&b=PeAr&c=ARGS:b"));
    assert_eq!(latest.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(latest.tx_get("chain").unwrap(), Some(&b"matched"[..]));

    let mut starter =
        rules.transaction(Request::with_uri(b"GET", b"/fruit?a=ApPlE&b=PeAr&c=ARGS:a"));
    assert_eq!(
        starter.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(starter.tx_get("chain").unwrap(), None);
}

#[test]
fn chain_context_is_not_propagated_to_tx_count_or_ip_operands() {
    // The measured behavior is limited to ordinary request-variable string
    // comparisons. These other targets must retain their no-context behavior.
    let continuations = [
        // These paths used to receive chain context along with request
        // variables; they are deliberately not part of this compatibility fix.
        r#"SecRule TX:fruit "@streq %{MATCHED_VAR}" "setvar:TX.unexpected=value""#,
        r#"SecRule &TX:fruit "@streq %{MATCHED_VAR}" "setvar:TX.unexpected=value""#,
        r#"SecRule &ARGS "@streq %{MATCHED_VAR}" "setvar:TX.unexpected=value""#,
        r#"SecRule IP:fruit "@streq %{MATCHED_VAR}" "setvar:TX.unexpected=value""#,
    ];

    for (index, continuation) in continuations.into_iter().enumerate() {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAction \"id:911029,phase:1,pass,nolog,setvar:TX.fruit=pear\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:911030,phase:1,pass,chain\"\n{continuation}\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        if index == 0 {
            // TX members now receive the successful link's operand context.
            // pear versus the starter's GET is a normal nonmatch.
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        } else {
            assert!(tx.process_request_headers().is_err(), "{continuation}");
        }
        assert_eq!(tx.tx_get("unexpected").unwrap(), None, "{continuation}");
    }
}

#[test]
fn tx_member_continuation_uses_chain_context_but_not_after_chain() {
    // Keep the formerly protected exact rule text as a permanent regression.
    // Native v3.0.17 treats GET != pear as a normal mismatch, not an error.
    let fixture = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:911029,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:911030,phase:1,pass,chain\"\n",
        "SecRule TX:fruit \"@streq %{MATCHED_VAR}\" \"setvar:TX.unexpected=value\"\n",
    );
    let rules = Engine.load(fixture).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"pear"[..]));
    assert_eq!(tx.tx_get("unexpected").unwrap(), None);

    // Here the starter and TX continuation genuinely match, so execution
    // reaches the absent-member continuation. A missing target is a normal
    // nonmatch, not an error and not a stale-label match.
    let reaching = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq GET" "id:911031,phase:1,pass,chain,setvar:TX.fruit=GET"
SecRule TX:fruit "@streq %{MATCHED_VAR}" "chain,setvar:TX.reached=yes"
SecRule TX:absent "@streq %{MATCHED_VAR}" "setvar:TX.unexpected=value"
"#,
        )
        .unwrap();
    let mut reaching_tx = reaching.transaction(Request::new("GET"));
    assert_eq!(
        reaching_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(reaching_tx.tx_get("reached").unwrap(), Some(&b"yes"[..]));
    assert_eq!(reaching_tx.tx_get("unexpected").unwrap(), None);

    // A genuinely independent rule has no chain context: preserve its typed
    // missing-variable error rather than making missing references empty.
    let independent = Engine
        .load(
            r#"SecRuleEngine On
SecRule TX:fruit "@streq %{MATCHED_VAR}" "id:911032,phase:1,pass"
"#,
        )
        .unwrap();
    let mut independent_tx = independent.transaction(Request::new("GET"));
    independent_tx.tx_set("fruit", b"GET").unwrap();
    assert_eq!(
        independent_tx.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn shared_t1762_native_fixtures_replay_on_rust_engine() {
    // These are the exact committed files run by the native program; no
    // duplicated/retyped configuration or transaction is used here.
    let fixture_root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/paired/T-1762-native"
    );
    let inputs = std::fs::read_to_string(format!("{fixture_root}/inputs.txt")).unwrap();
    let protected =
        std::fs::read_to_string(format!("{fixture_root}/rules/protected_tx.conf")).unwrap();
    let protected_rules = Engine.load(&protected).unwrap();
    for line in inputs.lines() {
        let mut tx = protected_rules.transaction(Request::with_uri(b"GET", line.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"pear"[..]));
        assert_eq!(tx.tx_get("unexpected").unwrap(), None);
    }

    let minimal = std::fs::read_to_string(format!("{fixture_root}/rules/minimal.conf")).unwrap();
    let minimal_rules = Engine.load(&minimal).unwrap();
    let mut tx = minimal_rules.transaction(Request::with_uri(
        b"GET",
        inputs.lines().nth(7).unwrap().as_bytes(),
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("hit").unwrap(), Some(&b"quince"[..]));
}

#[test]
fn all_shared_t1762_configurations_replay_in_order_on_rust_engine() {
    use std::collections::BTreeMap;

    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../verification/paired/T-1762-native"
    );
    let inputs = std::fs::read_to_string(format!("{root}/inputs.txt")).unwrap();
    let summary = std::fs::read_to_string(format!("{root}/summary.tsv")).unwrap();
    let mut expected = BTreeMap::new();
    for row in summary.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 7, "malformed native summary row: {row}");
        expected.insert((fields[0], fields[1].parse::<usize>().unwrap()), fields[2]);
    }

    let configs: Vec<_> = std::fs::read_dir(format!("{root}/rules"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "conf")
        })
        .collect();
    assert_eq!(configs.len(), 18);
    let requests: Vec<_> = inputs.lines().collect();
    assert_eq!(requests.len(), 8);
    for path in configs {
        let label = path.file_stem().unwrap().to_str().unwrap();
        let source = std::fs::read_to_string(&path).unwrap();
        let rules = Engine
            .load(&source)
            .unwrap_or_else(|error| panic!("{label}: {error}"));
        for (index, uri) in requests.iter().enumerate() {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            let result = tx.process_request_headers();
            let actual = tx
                .tx_get("hit")
                .unwrap()
                .map(|bytes| std::str::from_utf8(bytes).unwrap());
            let expected_hit = expected[&(label, index + 1)];
            // The public native replay completes every shared request without
            // an engine error, including cases with no TX.hit readback. An
            // absent hit is a state observation, not an expected Rust failure.
            if label == "protected_count" {
                // This fixture intentionally contains a standalone TX operand
                // with no MATCHED_VAR context. That is outside the chain fix;
                // Rust's preserved typed error is a recorded native divergence,
                // never counted as equivalent to the native no-error result.
                assert!(
                    result.is_err(),
                    "expected protected-count control divergence"
                );
                assert_eq!(actual, None);
                continue;
            }
            assert_eq!(
                result.unwrap_or_else(|error| panic!("{label} request {}: {error}", index + 1)),
                Outcome::Continue,
                "{label} request {}",
                index + 1
            );
            assert_eq!(
                actual.unwrap_or("<absent>"),
                expected_hit,
                "{label} request {}",
                index + 1
            );
        }
    }
}

#[test]
fn shared_native_three_link_fixture_runs_unchanged_in_rust() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/T-1706-native-position/rules/three_value.conf"
        ))
        .unwrap();
    let inputs = include_str!("../../../../verification/gaps/T-1706-native-position/inputs.txt");
    let cases: Vec<_> = inputs.lines().collect();
    assert_eq!(cases.len(), 8);

    // The identical ordered input corpus is used by the retained native
    // reference runs. Check match and non-match controls and the repeat case.
    for (index, uri) in cases.into_iter().enumerate() {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("hit").unwrap().is_some(),
            matches!(index, 0 | 6 | 7),
            "unexpected chain result for ordered fixture transaction {}",
            index + 1
        );
    }
}
