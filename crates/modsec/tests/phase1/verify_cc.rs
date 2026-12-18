use modsec::{Engine, Outcome, Request};

#[test]
fn verify_cc_compile_acceptance() {
    for operator in ["@verifyCC", "@VeRiFyCc", "!@verifyCC"] {
        let source =
            format!("SecRule REQUEST_METHOD \"{operator} [0-9]+\" \"id:276301,phase:1,pass\"");
        assert!(Engine.load(&source).is_ok(), "{source}");
    }
    assert!(
        Engine
            .load("SecRule REQUEST_METHOD \"@verifyCC (\" \"id:276301,phase:1,pass\"")
            .is_err()
    );
    for operand in ["@verifyCC", "@verifyCC "] {
        let source = format!("SecRule REQUEST_METHOD \"{operand}\" \"id:276301,phase:1,pass\"");
        assert!(Engine.load(&source).is_err());
    }
}

#[test]
fn verify_cc_transaction_capture_checksum_and_reuse() {
    // Deliberately tiny synthetic strings, not actual payment identifiers.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@verifyCC ([0-9]{2})\" \"id:276302,phase:1,pass,capture\"\n",
            "SecRule TX:0 \"@streq 18\" \"id:276303,phase:1,deny,status:409\"\n",
        ))
        .unwrap();
    for (method, expected) in [
        (b"19".as_slice(), Outcome::Continue),
        (
            b"118",
            Outcome::Deny {
                status: 409,
                rule_id: 276303,
            },
        ),
        (b"19", Outcome::Continue),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/example"));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
        assert!(tx.readback(b"TX:1").unwrap().unwrap_or_default().is_empty());
    }
}

#[test]
fn verify_cc_negation_and_transformation() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"!@verifyCC ^[0-9]{2}$\" \"id:276304,phase:1,deny,status:410,t:trim\"\n",
    )).unwrap();
    for (method, expected) in [
        (b" 18 ".as_slice(), Outcome::Continue),
        (
            b" 19 ",
            Outcome::Deny {
                status: 410,
                rule_id: 276304,
            },
        ),
        (
            b"",
            Outcome::Deny {
                status: 410,
                rule_id: 276304,
            },
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/example"));
        assert_eq!(tx.process_request_headers().unwrap(), expected);
    }
}

#[test]
fn remaining_verification_family_normal_boundary_and_controls() {
    // Fictional, locally constructed checksum fixtures; no identity lookup.
    for (operator, positive, negative) in [
        ("verifySSN", "123-45-6788", "740-12-3456"),
        ("verifyCPF", "00000000191", "00000000192"),
        ("verifySVNR", "0006000001", "0005000001"),
    ] {
        let rules = Engine.load(&format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@{operator} ^.*$\" \"id:278601,phase:1,pass,capture,t:trim\"\n\
             SecRule TX:0 \"@streq {positive}\" \"id:278602,phase:1,deny,status:409\"\n"
        )).unwrap();
        for input in [negative, "", "garden", "00000000000", positive, negative] {
            let method = format!(" {input} ");
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/example"));
            let expected = if input == positive {
                Outcome::Deny {
                    status: 409,
                    rule_id: 278602,
                }
            } else {
                Outcome::Continue
            };
            assert_eq!(
                tx.process_request_headers().unwrap(),
                expected,
                "{operator}: {input}"
            );
            assert!(tx.readback(b"TX:1").unwrap().unwrap_or_default().is_empty());
        }
        let negated = Engine.load(&format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"!@{} .*\" \"id:278603,phase:1,deny,status:410\"", operator.to_uppercase()
        )).unwrap();
        for (input, matched) in [(positive, false), (negative, true)] {
            let mut tx = negated.transaction(Request::with_uri(input.as_bytes(), b"/example"));
            assert_eq!(
                tx.process_request_headers().unwrap(),
                if matched {
                    Outcome::Deny {
                        status: 410,
                        rule_id: 278603,
                    }
                } else {
                    Outcome::Continue
                }
            );
        }
        for operand in [format!("@{operator}"), format!("@{operator} ")] {
            assert!(
                Engine
                    .load(&format!(
                        "SecRule REQUEST_METHOD \"{operand}\" \"id:278604,phase:1,pass\""
                    ))
                    .is_err()
            );
        }
    }
}

#[test]
fn remaining_verification_family_suffix_group_and_reverse_search() {
    for (operator, pattern, input, capture) in [
        ("verifySSN", "^[0-9-]+$", "x123-45-6788", "123-45-6788"),
        (
            "verifyCPF",
            "[0-9]{11}",
            "00000000191 00000000272",
            "00000000272",
        ),
        ("verifyCPF", "(00000000191)x", "00000000191x", "00000000191"),
        ("verifySVNR", ".*", "00060000019", "00060000019"),
        ("verifySVNR", "^.*$", "8888888888", "8888888888"),
        ("verifySVNR", "^.*$", "9999999999", "9999999999"),
        ("verifySSN", "^.*$", "123-45-67880", "23-45-67880"),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@{operator} {pattern}\" \"id:278605,phase:1,pass,capture\"\nSecRule TX:0 \"@streq {capture}\" \"id:278606,phase:1,deny,status:411\""
        );
        let rules = Engine.load(&source).unwrap();
        let mut tx = rules.transaction(Request::with_uri(input.as_bytes(), b"/example"));
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Deny {
                status: 411,
                rule_id: 278606
            },
            "{operator}: {input}"
        );
    }
}

#[test]
fn negated_checksums_publish_capture_before_rule_negation() {
    // Tiny CC value is not payment data; other fixtures are fictional local strings.
    for (operator, positive) in [
        ("verifyCC", "18"),
        ("verifySSN", "123-45-6788"),
        ("verifyCPF", "00000000191"),
        ("verifySVNR", "0006000001"),
    ] {
        for capture in [false, true] {
            let source = format!(
                "SecRuleEngine On\n\
                 SecAction \"id:278610,phase:1,pass,setvar:tx.0=seed,setvar:tx.1=keep\"\n\
                 SecRule REQUEST_METHOD \"!@{operator} ^.*$\" \"id:278611,phase:1,pass,t:trim,setvar:tx.action=ran{}\"\n\
                 SecRule TX:0 \"@streq {positive}\" \"id:278612,phase:1,deny,status:411\"\n\
                 SecRule TX:action \"@streq ran\" \"id:278613,phase:1,deny,status:412\"\n\
                 SecRule TX:0 \"@streq seed\" \"id:278614,phase:1,deny,status:413\"\n",
                if capture { ",capture" } else { "" }
            );
            let rules = Engine.load(&source).unwrap();
            for input in [positive, "garden", positive] {
                let method = format!(" {input} ");
                let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), b"/example"));
                let (status, rule_id) = if input != positive {
                    (412, 278613)
                } else if capture {
                    (411, 278612)
                } else {
                    (413, 278614)
                };
                assert_eq!(
                    tx.process_request_headers().unwrap(),
                    Outcome::Deny { status, rule_id },
                    "{operator}: {input}, capture={capture}"
                );
                assert_eq!(
                    tx.readback(b"TX:1").unwrap().unwrap()[0].bytes.as_ref(),
                    b"keep"
                );
            }
        }
    }
}

#[test]
fn remaining_checksums_admit_invalid_patterns_without_substitution() {
    for operator in ["verifySSN", "verifyCPF", "verifySVNR"] {
        for pattern in ["(", "[", "(?", "*"] {
            let source = format!(
                "SecRuleEngine On\nSecRule REQUEST_METHOD \"@{operator} {pattern}\" \"id:278609,phase:1,pass,capture\""
            );
            let rules = Engine.load(&source).unwrap();
            // Rust-only protective check, NOT a claim about native execution
            // of an invalid compiled pattern. Do not silently use a replacement
            // regex or turn this into an ordinary successful non-match.
            for method in [b"garden".as_slice(), b"", b"x"] {
                let mut tx = rules.transaction(Request::with_uri(method, b"/example"));
                assert!(matches!(
                    tx.process_request_headers(),
                    Err(modsec::TransactionError::Regex(_))
                ));
            }
        }
    }
    for operator in ["rx", "verifyCC"] {
        for pattern in ["(", "[", "(?", "*"] {
            let source = format!(
                "SecRule REQUEST_METHOD \"@{operator} {pattern}\" \"id:278610,phase:1,pass\""
            );
            assert!(Engine.load(&source).is_err(), "{source}");
        }
    }
}
