use modsec::{CustomVariableValue, Engine, EngineConfig, Outcome, Request, Variable};
use std::error::Error as _;

#[derive(Debug)]
struct Fruit;
impl Variable for Fruit {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"FRUIT").then(|| vec![b"pear".to_vec()])
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        self.resolve(selector).map(|values| {
            values
                .into_iter()
                .map(|value| CustomVariableValue { key: None, value })
                .collect()
        })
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

#[derive(Debug)]
struct Missing;
impl Variable for Missing {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
}

#[test]
fn missing_value_negative_match_and_rule_set_reuse_are_isolated() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Missing).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq POST \"id:175202,phase:1,pass,log,msg:'fruit check',logdata:'[%{FRUIT}]'\"",
        &config,
    ).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert!(get.messages().is_empty());
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(post.messages()[0].logdata.as_deref(), Some("[]"));
    let mut next_get = rules.transaction(Request::new("GET"));
    next_get.process_request_headers().unwrap();
    assert!(next_get.messages().is_empty());
}

#[derive(Debug)]
struct FruitFailure;
impl std::fmt::Display for FruitFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("fruit unavailable")
    }
}
impl std::error::Error for FruitFailure {}
#[derive(Debug)]
struct BrokenFruit;
impl Variable for BrokenFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_context(
        &self,
        _: &[u8],
        _: &Request<'_>,
        _: &modsec::ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValue>>, modsec::VariableError> {
        Err(modsec::VariableError::new(FruitFailure))
    }
}

#[test]
fn provider_error_is_typed_and_does_not_create_a_message() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", BrokenFruit)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175203,phase:1,pass,log,msg:'fruit check',logdata:'fruit=%{FRUIT}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    match error {
        modsec::TransactionError::Variable(error) => {
            assert!(error.source().unwrap().is::<FruitFailure>());
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(tx.messages().is_empty());
}
