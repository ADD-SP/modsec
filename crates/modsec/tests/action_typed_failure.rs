use modsec::{
    Action, ActionContext, ActionError, ActionFailure, ActionRegistry, Engine, Request,
    TransactionError,
};
use std::sync::{Arc, Mutex};
use std::{error::Error, fmt};

#[derive(Debug)]
struct ArgumentCause(&'static str);
impl fmt::Display for ArgumentCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "argument cause: {}", self.0)
    }
}
impl Error for ArgumentCause {}

#[derive(Debug)]
struct Parameterized(Arc<Mutex<Vec<String>>>);
impl Action for Parameterized {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn supports_arguments(&self) -> bool {
        true
    }
    fn execute_with_argument(&self, _: &mut ActionContext<'_>, _: &str) -> Result<(), ActionError> {
        panic!("typed argument-and-view dispatch must be used")
    }
    fn try_execute_with_argument_and_view(
        &self,
        context: &mut ActionContext<'_>,
        argument: &str,
        request: Option<&Request<'_>>,
        phase: modsec::defaults::Phase,
    ) -> Result<(), ActionFailure> {
        assert_eq!(phase, modsec::defaults::Phase::RequestHeaders);
        let method = request.map(|r| r.method()).unwrap_or_default();
        self.0
            .lock()
            .unwrap()
            .push(format!("{argument}:{}", String::from_utf8_lossy(method)));
        context.add_label(argument);
        if argument == "bad" {
            return Err(ActionFailure::new(ArgumentCause("bad")));
        }
        Ok(())
    }
}

#[test]
fn parameterized_typed_view_error_preserves_source_occurrences_and_isolation() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions
        .register("typed", Parameterized(calls.clone()))
        .unwrap();
    let rules = Engine.load_with_actions(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:779,phase:1,pass,typed:unconditional\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:780,phase:1,pass,typed:first,typed:bad,typed:later\"\n",
    ), &actions).unwrap();
    let mut miss = rules.transaction(Request::new("POST"));
    assert_eq!(
        miss.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(miss.labels(), ["unconditional"]);
    let mut hit = rules.transaction(Request::new("GET"));
    let error = hit.process_request_headers().unwrap_err();
    assert!(matches!(error, TransactionError::ActionFailure(_)));
    assert!(
        error
            .source()
            .unwrap()
            .source()
            .unwrap()
            .is::<ArgumentCause>()
    );
    assert_eq!(hit.labels(), ["unconditional", "first", "bad"]);
    assert_eq!(
        *calls.lock().unwrap(),
        ["unconditional:", "unconditional:", "first:GET", "bad:GET"]
    );
    let mut fresh = rules.transaction(Request::new("POST"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(fresh.labels(), ["unconditional"]);
}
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
#[derive(Debug)]
struct TypedFails(Arc<Mutex<Vec<&'static str>>>);
impl Action for TypedFails {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Ok(())
    }
    fn try_execute_with_view(
        &self,
        _: &mut ActionContext<'_>,
        _: Option<&Request<'_>>,
        _: modsec::defaults::Phase,
    ) -> Result<(), ActionFailure> {
        self.0.lock().unwrap().push("fails");
        Err(ActionFailure::new(Cause))
    }
}
#[derive(Debug)]
struct Trace(Arc<Mutex<Vec<&'static str>>>, &'static str, bool);
impl Action for Trace {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.0.lock().unwrap().push(self.1);
        if self.2 {
            Err(ActionError("legacy failure".into()))
        } else {
            Ok(())
        }
    }
}
#[test]
fn typed_cause_survives_actual_loaded_rule_execution() {
    let trace = Arc::new(Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions
        .register("prior", Trace(trace.clone(), "prior", false))
        .unwrap();
    actions
        .register("fails", TypedFails(trace.clone()))
        .unwrap();
    actions
        .register("later", Trace(trace.clone(), "later", false))
        .unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:776,phase:1,pass,prior\"\n",
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:777,phase:1,pass,msg:'typed reached',fails\"\n",
                "SecAction \"id:778,phase:1,pass,later\"",
            ),
            &actions,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(matches!(error, TransactionError::ActionFailure(_)));
    assert!(error.source().unwrap().source().unwrap().is::<Cause>());
    assert_eq!(*trace.lock().unwrap(), ["prior", "fails"]);
    assert!(tx.messages().iter().all(|message| message.rule_id != 777));
    assert!(tx.messages().iter().all(|message| message.rule_id != 778));
}

#[test]
fn failure_preserves_prior_action_effect_and_stops_later_rules() {
    let trace = Arc::new(Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions
        .register("prior", Trace(trace.clone(), "prior", false))
        .unwrap();
    actions
        .register("fails", Trace(trace.clone(), "fails", true))
        .unwrap();
    actions
        .register("later", Trace(trace.clone(), "later", false))
        .unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:770,phase:1,pass,prior\"\n",
                "SecAction \"id:771,phase:1,pass,fails\"\n",
                "SecAction \"id:772,phase:1,pass,later\"\n",
            ),
            &actions,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(matches!(error, TransactionError::Action(ref e) if e.0 == "legacy failure"));
    assert_eq!(*trace.lock().unwrap(), ["prior", "fails"]);
    assert!(tx.messages().iter().all(|message| message.rule_id != 772));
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
