use modsec::{CustomVariableValue, Engine, EngineConfig, Outcome, Request, Variable};

#[derive(Debug)]
struct Fruit;
impl Variable for Fruit {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"FRUIT").then(|| vec![b"pear".to_vec()])
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        self.resolve(selector).map(|values| values.into_iter().map(|value| CustomVariableValue { key: None, value }).collect())
    }
}

#[test]
fn registered_scalar_variable_is_available_in_retained_logdata() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175201,phase:1,pass,log,msg:'fruit check',logdata:'fruit=%{FRUIT}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("fruit=pear"));
}
