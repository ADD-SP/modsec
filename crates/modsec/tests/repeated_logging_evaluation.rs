use modsec::{
    Engine, Header, Observer, Operator, OperatorError, OperatorRegistry, Outcome,
    PhaseCallObservation, PhaseCallResult, Request,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Calls(Arc<Mutex<Vec<PhaseCallObservation>>>);

impl Observer for Calls {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_phase_call(&self, observation: PhaseCallObservation) {
        self.0.lock().unwrap().push(observation);
    }
}

#[test]
fn explicit_evaluations_then_final_logging_run_real_rules_three_times() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:168501,phase:5,pass,log,msg:'fruit',setvar:TX.count=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    for count in 1..=2 {
        assert_eq!(tx.evaluate_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("count").unwrap(),
            Some(count.to_string().as_bytes())
        );
        assert_eq!(tx.messages().len(), count as usize);
    }
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.messages().len(), 3);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.messages().len(), 3);
}

#[test]
fn repeated_logging_observes_updated_tx_action_and_control_state() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:168507,phase:5,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecRuleUpdateActionById 168507 \"setvar:TX.fruit=apple\"\n",
            "SecRule TX.fruit \"@streq apple\" \"id:168508,phase:5,pass,nolog,setvar:TX.updated=+1\"\n",
            "SecRule TX.fruit \"@streq pear\" \"id:168509,phase:5,pass,nolog,setvar:TX.control=+1\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    for expected in 1..=2 {
        assert_eq!(tx.evaluate_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"apple"[..]));
        assert_eq!(
            tx.tx_get("updated").unwrap(),
            Some(expected.to_string().as_bytes())
        );
        assert_eq!(tx.tx_get("control").unwrap(), None);
    }
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("updated").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.tx_get("control").unwrap(), None);
}

#[test]
fn repeated_logging_keeps_plural_projection_and_omits_empty_rule_events() {
    let calls = Calls::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:168504,phase:1,pass,nolog,setvar:TX.fruit_pear=ripe,setvar:TX.fruit_plum=ripe\"\n",
            "SecRule TX:/^fruit_/ \"@streq ripe\" \"id:168505,phase:5,pass,log,msg:'%{MATCHED_VARS_NAMES}'\"\n",
            "SecRule TX:fruit_absent \"@streq ripe\" \"id:168506,phase:5,pass,log,msg:'must-not-appear'\"\n",
        ))
        .unwrap()
        .with_phase_observer(calls.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();

    for expected_len in 1..=2 {
        assert_eq!(tx.evaluate_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), expected_len);
        assert!(
            tx.messages()
                .iter()
                .all(|message| message.message.as_deref() == Some("TX:fruit_pear"))
        );
    }
    tx.process_logging().unwrap();
    assert_eq!(tx.messages().len(), 3);
    assert_eq!(calls.0.lock().unwrap().len(), 3);
    assert_eq!(tx.tx_get("fruit_pear").unwrap(), Some(&b"ripe"[..]));
    assert_eq!(tx.tx_get("fruit_plum").unwrap(), Some(&b"ripe"[..]));
}

#[test]
fn finalized_logging_cannot_be_reopened() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_logging().unwrap();
    assert!(matches!(
        tx.evaluate_logging(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::ConnectionPhaseOutOfOrder
        ))
    ));
}

#[test]
fn every_explicit_and_final_logging_invocation_is_observed() {
    let calls = Calls::default();
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(calls.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    tx.evaluate_logging().unwrap();
    tx.evaluate_logging().unwrap();
    tx.process_logging().unwrap();
    assert!(matches!(
        tx.evaluate_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    let observations = calls.0.lock().unwrap();
    assert_eq!(observations.len(), 4);
    assert!(
        observations[..3]
            .iter()
            .all(|call| call.result == PhaseCallResult::Continue)
    );
    assert!(matches!(observations[3].result, PhaseCallResult::Error(_)));
    assert!(
        observations
            .iter()
            .all(|call| call.phase == modsec::PhaseCall::Logging)
    );
    assert_eq!(
        observations
            .iter()
            .map(|call| call.invocation)
            .collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
}

#[test]
fn explicit_misses_and_fresh_transactions_keep_state_separate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:168502,phase:5,pass,log,msg:'fruit',setvar:TX.count=+1\"\n",
        ))
        .unwrap();

    let mut miss = rules.transaction(Request::new("POST"));
    for _ in 0..2 {
        assert_eq!(miss.evaluate_logging().unwrap(), Outcome::Continue);
        assert!(miss.messages().is_empty());
        assert_eq!(miss.tx_get("count").unwrap(), None);
    }
    miss.process_logging().unwrap();
    assert!(miss.messages().is_empty());
    assert_eq!(miss.tx_get("count").unwrap(), None);

    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.evaluate_logging().unwrap();
    assert_eq!(fresh.tx_get("count").unwrap(), Some(&b"1"[..]));
    assert_eq!(fresh.messages().len(), 1);
}

#[derive(Debug)]
struct FailingFruitOperator;

impl Operator for FailingFruitOperator {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        Err(OperatorError("synthetic fruit evaluation failure".into()))
    }
}

#[test]
fn failed_explicit_evaluation_is_observed_and_poisoning_is_typed() {
    let calls = Calls::default();
    let mut operators = OperatorRegistry::new();
    operators
        .register("fruit_fail", FailingFruitOperator)
        .unwrap();
    let rules = Engine
        .load_with_operators(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_HEADERS:x-fruit \"@fruit_fail pear\" \"id:168503,phase:5,pass,log,msg:'fruit'\"\n",
            ),
            &operators,
        )
        .unwrap()
        .with_phase_observer(calls.clone());
    let headers = [Header {
        name: b"x-fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));

    assert!(matches!(
        tx.evaluate_logging(),
        Err(modsec::TransactionError::Operator(error))
            if error.0 == "synthetic fruit evaluation failure"
    ));
    assert!(matches!(
        tx.evaluate_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    assert!(matches!(
        tx.process_logging(),
        Err(modsec::TransactionError::State(_))
    ));
    assert!(tx.messages().is_empty());

    let observations = calls.0.lock().unwrap();
    assert_eq!(observations.len(), 3);
    assert!(matches!(observations[0].result, PhaseCallResult::Error(_)));
    assert!(matches!(observations[1].result, PhaseCallResult::Error(_)));
    assert!(matches!(observations[2].result, PhaseCallResult::Error(_)));
    assert_eq!(
        observations
            .iter()
            .map(|call| call.invocation)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
}
