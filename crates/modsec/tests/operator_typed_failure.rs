use modsec::{Engine, Operator, OperatorError, OperatorFailure, OperatorRegistry, Request};
use std::error::Error;

#[derive(Debug)]
struct Cause(&'static str);
impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl Error for Cause {}

#[derive(Debug)]
struct Fails {
    message: &'static str,
}
impl Operator for Fails {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        Err(OperatorError("legacy failure".into()))
    }
    fn try_evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorFailure> {
        Err(OperatorFailure::new(Cause(self.message)))
    }
}

#[derive(Debug)]
struct LegacyFails;
impl Operator for LegacyFails {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        Err(OperatorError("legacy failure".into()))
    }
}

fn setup() -> modsec::RuleSet {
    let mut operators = OperatorRegistry::new();
    operators
        .register(
            "fail",
            Fails {
                message: "first cause",
            },
        )
        .unwrap();
    Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fail x\" \"id:99001,phase:1,deny,status:403\"\n",
        &operators,
    ).unwrap()
}

#[test]
fn typed_provider_failure_downcasts_aborts_and_isolated_between_transactions() {
    let rules = setup();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(matches!(
        error,
        modsec::TransactionError::OperatorFailure(_)
    ));
    let cause = error
        .source()
        .and_then(Error::source)
        .and_then(|e| e.downcast_ref::<Cause>())
        .unwrap();
    assert_eq!(cause.0, "first cause");
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::State(_))
    ));

    let mut fresh = rules.transaction(Request::new("POST"));
    let error = fresh.process_request_headers().unwrap_err();
    assert_eq!(
        error
            .source()
            .and_then(Error::source)
            .and_then(|e| e.downcast_ref::<Cause>())
            .unwrap()
            .0,
        "first cause"
    );
}

#[test]
fn legacy_operator_failure_keeps_legacy_variant() {
    let mut operators = OperatorRegistry::new();
    operators.register("fail", LegacyFails).unwrap();
    let rules = Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fail x\" \"id:99002,phase:1,deny,status:403\"\n",
        &operators,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(
        matches!(tx.process_request_headers(), Err(modsec::TransactionError::Operator(ref e)) if e.0 == "legacy failure")
    );
}
