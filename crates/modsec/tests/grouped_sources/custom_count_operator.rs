use modsec::{
    CustomTransformation, Engine, EngineConfig, Operator, OperatorError, OperatorFailure, Outcome,
    Request, TransformationError, TransformationFailure,
};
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
        "SecRuleEngine On\nSecRule &REQUEST_HEADERS \"@observecount {operand}\" \"id:23101,phase:1,pass,log,t:lowercase\"\n"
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

#[derive(Debug)]
struct PrefixCount;
impl CustomTransformation for PrefixCount {
    fn transform(&self, value: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Ok([b"count:".as_slice(), value].concat())
    }
}

#[derive(Debug)]
struct BrokenTransform;
impl CustomTransformation for BrokenTransform {
    fn transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Err(TransformationError("synthetic transform failure".into()))
    }
    fn try_transform(&self, _: &[u8]) -> Result<Vec<u8>, TransformationFailure> {
        Err(TransformationFailure::new(Cause))
    }
}

#[test]
fn custom_count_positive_miss_and_empty_controls_and_negation() {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    let rules = rules_with_operand(calls.clone(), "1");
    let mut empty = rules.transaction(Request::new("GET"));
    empty.process_request_headers().unwrap();
    assert_eq!(empty.messages().len(), 0);
    let headers = [modsec::Header {
        name: b"x",
        value: b"y",
    }];
    let mut positive = rules.transaction(Request::new("GET").with_headers(&headers));
    positive.process_request_headers().unwrap();
    assert_eq!(
        positive
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [23101]
    );
    let mut miss = rules.transaction(Request::new("GET").with_headers(&headers[..0]));
    miss.process_request_headers().unwrap();
    assert_eq!(miss.messages().len(), 0);
    assert_eq!(
        &*calls.lock().unwrap(),
        &[
            (b"0".to_vec(), b"1".to_vec()),
            (b"1".to_vec(), b"1".to_vec()),
            (b"0".to_vec(), b"1".to_vec())
        ]
    );

    let negated_calls: Calls = Arc::new(Mutex::new(Vec::new()));
    let mut negated_config = EngineConfig::new();
    negated_config
        .operators_mut()
        .register("observecount", Observe(negated_calls.clone()))
        .unwrap();
    let negated = Engine.load_with_config("SecRuleEngine On\nSecRule &REQUEST_HEADERS \"!@observecount 1\" \"id:23105,phase:1,pass,log,t:lowercase\"\n", &negated_config).unwrap();
    let mut negated_empty = negated.transaction(Request::new("GET"));
    negated_empty.process_request_headers().unwrap();
    assert_eq!(
        negated_empty
            .messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [23105]
    );
    let mut negated_match = negated.transaction(Request::new("GET").with_headers(&headers));
    negated_match.process_request_headers().unwrap();
    assert!(negated_match.messages().is_empty());
    assert_eq!(
        &*negated_calls.lock().unwrap(),
        &[
            (b"0".to_vec(), b"1".to_vec()),
            (b"1".to_vec(), b"1".to_vec())
        ]
    );
}

#[test]
fn count_transformation_order_and_failure_skip_operator() {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    let mut config = EngineConfig::new();
    config
        .operators_mut()
        .register("observecount", Observe(calls.clone()))
        .unwrap();
    config
        .transformations_mut()
        .register("prefixcount", PrefixCount)
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule &REQUEST_HEADERS \"@observecount count:0\" \"id:23102,phase:1,pass,log,t:prefixcount\"\n", &config).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(calls.lock().unwrap()[0].0, b"count:0");

    let mut broken = EngineConfig::new();
    broken
        .operators_mut()
        .register("observecount", Observe(calls.clone()))
        .unwrap();
    broken
        .transformations_mut()
        .register("broken", BrokenTransform)
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule &REQUEST_HEADERS \"@observecount 0\" \"id:23103,phase:1,pass,t:broken\"\n", &broken).unwrap();
    let before = calls.lock().unwrap().len();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    let modsec::TransactionError::TransformationFailure(error) = error else {
        panic!("typed transformation error expected")
    };
    assert!(
        std::error::Error::source(&error)
            .is_some_and(|source| source.downcast_ref::<Cause>().is_some())
    );
    assert_eq!(calls.lock().unwrap().len(), before);
}

#[test]
fn shared_ruleset_custom_count_dispatch_keeps_transaction_input_local() {
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    let rules = rules_with_operand(calls.clone(), "1");
    let headers = [modsec::Header {
        name: b"x",
        value: b"y",
    }];
    let mut one = rules.transaction(Request::new("GET").with_headers(&headers));
    let mut two = rules.transaction(Request::new("GET"));
    one.process_request_headers().unwrap();
    two.process_request_headers().unwrap();
    assert_eq!(
        &*calls.lock().unwrap(),
        &[
            (b"1".to_vec(), b"1".to_vec()),
            (b"0".to_vec(), b"1".to_vec())
        ]
    );
}
