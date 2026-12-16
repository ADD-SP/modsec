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

#[test]
fn completed_chain_retains_registered_message_and_keyed_logdata() {
    use modsec::CustomVariableValue;
    #[derive(Debug)]
    struct Labels;
    impl Variable for Labels {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
            match selector {
                b"FRUIT" => Some(vec![CustomVariableValue {
                    key: None,
                    value: b"pear".to_vec(),
                }]),
                b"FRUIT:KIND" => Some(vec![CustomVariableValue {
                    key: Some(b"kind".to_vec()),
                    value: b"pear".to_vec(),
                }]),
                _ => None,
            }
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Labels).unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8910,phase:1,pass,log,msg:'fruit %{FRUIT}',chain\"\n",
        "SecRule REQUEST_URI \"@streq /pear\" \"logdata:'kind=%{FRUIT:kind}'\"\n",
    ), &config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 8910);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit pear"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("kind=pear"));
}
