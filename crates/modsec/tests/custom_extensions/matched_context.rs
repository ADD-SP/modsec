use modsec::{Engine, Operator, OperatorError, OperatorRegistry, Outcome, Request};

#[derive(Debug)]
struct Equals;

impl Operator for Equals {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}

#[test]
fn custom_operator_in_matched_var_chain_receives_expanded_operand() {
    let mut operators = OperatorRegistry::new();
    operators.register("equals", Equals).unwrap();
    let rules = Engine
        .load_with_operators(
            r#"SecRuleEngine On
SecAction "id:199001,phase:1,setvar:TX.expected=GET,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:199002,phase:1,deny,status:409,chain"
SecRule MATCHED_VAR "@equals %{TX.expected}"
"#,
            &operators,
        )
        .unwrap();

    let mut transaction = rules.transaction(Request::new("GET"));
    assert_eq!(
        transaction.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 409,
            rule_id: 199002
        }
    );
}
