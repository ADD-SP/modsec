use modsec::{Engine, Outcome, Request};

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
fn absent_non_tx_operand_reference_still_errors() {
    // MATCHED_VAR is a recognized non-TX reference, but this request-variable
    // operator has no prior match context to supply it.
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@streq %{MATCHED_VAR}" "id:911022,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(tx.process_request_headers().is_err());
}
