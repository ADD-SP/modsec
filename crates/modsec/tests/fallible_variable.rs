use modsec::{Engine, EngineConfig, Outcome, Request, Variable, VariableError};
use std::{error::Error, fmt};

#[derive(Debug)]
struct Fruit;
#[derive(Debug, PartialEq, Eq)]
struct FruitFailure;
impl fmt::Display for FruitFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("fruit unavailable")
    }
}
impl Error for FruitFailure {}
impl Variable for Fruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_request(
        &self,
        selector: &[u8],
        request: &Request<'_>,
    ) -> Result<Option<Vec<modsec::CustomVariableValue>>, VariableError> {
        if selector != b"FRUIT" {
            return Ok(None);
        }
        match request.method() {
            b"ERR" => Err(VariableError::new(FruitFailure)),
            b"EMPTY" => Ok(Some(vec![])),
            b"GET" => Ok(Some(vec![modsec::CustomVariableValue {
                key: Some(b"key".to_vec()),
                value: b"pear".to_vec(),
            }])),
            _ => Ok(None),
        }
    }
}

fn rules() -> modsec::RuleSet {
    let mut config = EngineConfig::new();
    config.variables_mut().register("fruit", Fruit).unwrap();
    Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT \"@streq pear\" \"id:1,phase:1,pass\"\nSecAction \"id:2,phase:1,pass\"",
        &config,
    ).unwrap()
}

#[test]
fn fallible_request_provider_distinguishes_empty_missing_and_error() {
    let rules = rules();
    let mut success = rules.transaction(Request::new("GET"));
    assert_eq!(
        success.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut empty = rules.transaction(Request::new("EMPTY"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    let mut missing = rules.transaction(Request::new("OTHER"));
    assert_eq!(
        missing.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut failed = rules.transaction(Request::new("ERR"));
    let err = failed.process_request_headers().unwrap_err();
    let modsec::TransactionError::Variable(provider) = err else {
        panic!("unexpected error variant")
    };
    assert!(
        provider
            .source()
            .is_some_and(|source| source.downcast_ref::<FruitFailure>().is_some())
    );
    let mut later = rules.transaction(Request::new("GET"));
    assert_eq!(later.process_request_headers().unwrap(), Outcome::Continue);
}
