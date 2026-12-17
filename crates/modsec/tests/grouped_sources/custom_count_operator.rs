use modsec::{Engine, EngineConfig, Operator, OperatorError, OperatorFailure, Outcome, Request};
use std::{
    error::Error,
    fmt,
    sync::{Arc, Mutex},
};

type Calls = Arc<Mutex<Vec<(Vec<u8>, Vec<u8>)>>>;

#[derive(Clone, Debug)]
struct Observe(Calls);
#[derive(Debug)]
struct Cause;
impl fmt::Display for Cause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("operator cause")
    }
}
impl Error for Cause {}
impl Operator for Observe {
    fn evaluate(&self, value: &[u8], operand: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == operand)
    }
    fn try_evaluate(&self, value: &[u8], operand: &[u8]) -> Result<bool, OperatorFailure> {
        self.0
            .lock()
            .unwrap()
            .push((value.to_vec(), operand.to_vec()));
        if operand == b"fail" {
            return Err(OperatorFailure::new(Cause));
        }
        Ok(value == operand)
    }
}

fn rules_with_operand(calls: Calls, operand: &str) -> modsec::RuleSet {
    let mut config = EngineConfig::new();
    config
        .operators_mut()
        .register("observecount", Observe(calls))
        .unwrap();
    let source = format!(
        "SecRuleEngine On\nSecRule &REQUEST_HEADERS \"@observecount {operand}\" \"id:23101,phase:1,pass,nolog,t:lowercase\"\n"
    );
    Engine.load_with_config(&source, &config).unwrap()
}

#[test]
fn custom_operator_observes_transformed_decimal_count_and_expanded_operand() {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    let rules = rules_with_operand(calls.clone(), "%{REQUEST_METHOD}");
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let seen = calls.lock().unwrap();
    assert_eq!(seen[0], (b"0".to_vec(), b"GET".to_vec()));
    assert_eq!(seen.len(), 1);
}

#[test]
fn custom_count_operator_preserves_typed_failure_source() {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    let rules = rules_with_operand(calls.clone(), "fail");
    let mut tx = rules.transaction(Request::new("GET"));
    let err = tx.process_request_headers().unwrap_err();
    let modsec::TransactionError::OperatorFailure(err) = err else {
        panic!("typed operator error expected")
    };
    assert!(
        err.source()
            .is_some_and(|source| source.downcast_ref::<Cause>().is_some())
    );
    assert_eq!(calls.lock().unwrap().len(), 1);
}
