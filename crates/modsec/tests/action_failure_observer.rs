use modsec::{
    Action, ActionContext, ActionError, ActionFailure, ActionRegistry, Engine, Observer, Request,
};
use std::{
    error::Error,
    sync::{Arc, Mutex},
};
#[derive(Debug)]
struct Typed;
impl std::fmt::Display for Typed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("typed fruit failure")
    }
}
impl Error for Typed {}
#[derive(Debug)]
struct Step {
    fail: bool,
}
impl Action for Step {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn supports_arguments(&self) -> bool {
        true
    }
    fn try_execute_with_argument_and_view(
        &self,
        c: &mut ActionContext<'_>,
        _: &str,
        _: Option<&Request<'_>>,
        _: modsec::defaults::Phase,
    ) -> Result<(), ActionFailure> {
        c.add_label("effect");
        if self.fail {
            Err(ActionFailure::new(Typed))
        } else {
            Ok(())
        }
    }
}
#[derive(Clone, Debug, Default)]
struct Seen(Arc<Mutex<Vec<modsec::ActionFailureObservation>>>);
impl Observer for Seen {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_action_failure(&self, e: modsec::ActionFailureObservation) {
        self.0.lock().unwrap().push(e);
    }
}
#[test]
fn second_rule_failure_is_attributed_and_preserves_error_and_prior_effects() {
    let mut a = ActionRegistry::new();
    a.register("first", Step { fail: false }).unwrap();
    a.register("second", Step { fail: true }).unwrap();
    let rules=Engine.load_with_actions("SecRuleEngine On\nSecAction \"id:701,phase:1,pass,first:pear\"\nSecAction \"id:702,phase:1,pass,second:pear\"",&a).unwrap();
    let seen = Seen::default();
    let rules = rules.with_phase_observer(seen.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    let tid = tx.observer_transaction_id();
    let e = tx.process_request_headers().unwrap_err();
    assert_eq!(e.to_string(), "custom action failed: typed fruit failure");
    assert_eq!(
        Error::source(&e).unwrap().to_string(),
        "typed fruit failure"
    );
    assert_eq!(tx.labels(), &["effect", "effect"]);
    let got = seen.0.lock().unwrap();
    assert_eq!(
        got.as_slice(),
        &[modsec::ActionFailureObservation {
            transaction_id: tid,
            phase: 1,
            rule_id: 702
        }]
    );
    let fresh = rules.transaction(Request::new("GET"));
    assert_ne!(tid, fresh.observer_transaction_id());
}
#[test]
fn miss_and_disabled_observer_work() {
    let mut a = ActionRegistry::new();
    a.register("second", Step { fail: true }).unwrap();
    let rules=Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:703,phase:1,pass,second:pear\"",&a).unwrap();
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(
        miss.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let mut hit = rules.transaction(Request::new("POST"));
    assert!(hit.process_request_headers().is_err());
}
