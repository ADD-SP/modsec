use modsec::{Engine, Outcome, Request};

#[test]
fn verify_cc_compile_acceptance_and_explicit_remaining_gaps() {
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
    for operator in ["verifySSN", "verifyCPF", "verifySVNR"] {
        let source =
            format!("SecRule REQUEST_METHOD \"@{operator} .*\" \"id:276301,phase:1,pass\"");
        assert!(
            Engine.load(&source).is_err(),
            "remaining gap must not silently match: {operator}"
        );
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
