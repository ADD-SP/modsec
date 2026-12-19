use modsec::{
    Engine, Operator, OperatorError, OperatorFailure, OperatorRegistry, Outcome, Request,
};
use std::error::Error;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct FailureObserver(Arc<Mutex<Vec<(u64, u8, u64, modsec::ExtensionFailureKind, Vec<u8>)>>>);
impl modsec::Observer for FailureObserver {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_extension_failure(&self, event: modsec::ExtensionFailureObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.kind,
            event.context.selector.unwrap_or_default().to_vec(),
        ));
    }
}

#[test]
fn operator_failure_reports_selector_context_and_kind() {
    let mut operators = OperatorRegistry::new();
    operators
        .register(
            "fail",
            Fails {
                message: "observed",
            },
        )
        .unwrap();
    let rules = Engine.load_with_operators("SecRuleEngine On\nSecRule REQUEST_METHOD \"@fail x\" \"id:99008,phase:1,deny,status:403\"\n", &operators).unwrap();
    let seen = FailureObserver::default();
    let rules = rules.with_phase_observer(seen.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    let tid = tx.observer_transaction_id();
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::OperatorFailure(_))
    ));
    assert_eq!(
        *seen.0.lock().unwrap(),
        vec![(
            tid,
            1,
            99008,
            modsec::ExtensionFailureKind::Operator,
            b"REQUEST_METHOD".to_vec()
        )]
    );
}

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

#[derive(Debug)]
struct Control;
impl Operator for Control {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}

#[test]
fn operator_controls_and_distinct_causes_use_public_transactions() {
    // A false provider result is a normal non-match; it must not stop later rules.
    let mut controls = OperatorRegistry::new();
    controls.register("control", Control).unwrap();
    let control_rules = Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@control GET\" \"id:99003,phase:1,deny,status:403\"\n", &controls).unwrap();
    let mut nonmatch = control_rules.transaction(Request::new("POST"));
    assert_eq!(
        nonmatch.process_request_headers().unwrap(),
        Outcome::Continue
    );

    // A matching custom result executes its rule action.
    let mut matching = control_rules.transaction(Request::new("GET"));
    assert!(matches!(
        matching.process_request_headers().unwrap(),
        Outcome::Deny { status: 403, .. }
    ));

    let mut operators = OperatorRegistry::new();
    operators
        .register("fail", Fails { message: "cause A" })
        .unwrap();
    let rules = Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fail x\" \"id:99004,phase:1,deny,status:403\"\nSecAction \"id:99006,phase:1,setvar:TX.later=1,pass,nolog\"\n", &operators).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        let error = tx.process_request_headers().unwrap_err();
        let cause = error
            .source()
            .and_then(Error::source)
            .and_then(|e| e.downcast_ref::<Cause>())
            .unwrap();
        assert_eq!(cause.0, "cause A");
        // The action is not evaluated after the provider fails.
        assert_eq!(tx.tx_get("later").unwrap(), None);
        assert!(matches!(
            tx.process_request_headers(),
            Err(modsec::TransactionError::State(_))
        ));
    }

    let mut second_registry = OperatorRegistry::new();
    second_registry
        .register("fail_b", Fails { message: "cause B" })
        .unwrap();
    let second = Engine.load_with_operators(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fail_b x\" \"id:99007,phase:1,deny,status:403\"\n",
        &second_registry,
    ).unwrap();
    let error = second
        .transaction(Request::new("GET"))
        .process_request_headers()
        .unwrap_err();
    assert_eq!(
        error
            .source()
            .and_then(Error::source)
            .and_then(|e| e.downcast_ref::<Cause>())
            .unwrap()
            .0,
        "cause B"
    );
}
