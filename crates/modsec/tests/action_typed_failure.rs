use modsec::{
    Action, ActionContext, ActionError, ActionFailure, ActionRegistry, Engine, Request,
    TransactionError,
};
use std::{error::Error, fmt};
#[derive(Debug)]
struct Cause;
impl fmt::Display for Cause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("typed cause")
    }
}
impl Error for Cause {}
#[derive(Debug)]
struct Fails;
impl Action for Fails {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn try_execute_with_view(
        &self,
        _: &mut ActionContext<'_>,
        _: Option<&Request<'_>>,
        _: modsec::defaults::Phase,
    ) -> Result<(), ActionFailure> {
        Err(ActionFailure::new(Cause))
    }
}
#[test]
fn typed_cause_survives_actual_loaded_rule_execution() {
    let mut actions = ActionRegistry::new();
    actions.register("fails", Fails).unwrap();
    let rules = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:777,phase:1,pass,fails\"",
            &actions,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(matches!(error, TransactionError::ActionFailure(_)));
    assert!(error.source().unwrap().source().unwrap().is::<Cause>());
}

#[test]
fn miss_then_hit_on_reused_ruleset_has_no_stale_cause() {
    let mut actions = ActionRegistry::new();
    actions.register("fails", Fails).unwrap();
    let rules = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:778,phase:1,pass,fails\"",
            &actions,
        )
        .unwrap();
    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(
        miss.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let mut hit = rules.transaction(Request::new("GET"));
    let error = hit.process_request_headers().unwrap_err();
    assert!(error.source().unwrap().source().unwrap().is::<Cause>());
}
