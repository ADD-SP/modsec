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
fn absent_tx_operand_returns_an_error_instead_of_becoming_empty() {
    let rules = Engine
        .load(
            r#"SecRuleEngine On
SecRule REQUEST_METHOD "@within %{TX.absent}" "id:911012,phase:1,deny,status:403"
"#,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));

    assert!(tx.process_request_headers().is_err());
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
