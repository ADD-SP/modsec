use modsec::{Engine, EngineConfig, Operator, OperatorError, Outcome, Request, Variable};

#[derive(Debug)]
struct CustomVariable;
impl Variable for CustomVariable {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"CUSTOM_VALUE").then(|| vec![b"violet".to_vec()])
    }
}

#[derive(Debug)]
struct CustomOperator;
impl Operator for CustomOperator {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}

#[test]
fn configured_loader_combines_custom_variables_and_operators() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("CUSTOM_VALUE", CustomVariable)
        .unwrap();
    config
        .operators_mut()
        .register("custom_eq", CustomOperator)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule CUSTOM_VALUE \"@custom_eq violet\" \"id:8901,phase:1,deny,status:429\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 8901
        }
    );
}
