use modsec::{
    Action, ActionContext, ActionError, CustomVariableValue, Engine, EngineConfig, Outcome,
    Request, Variable, VariableError,
};
use std::{error::Error, fmt};

#[derive(Debug)]
struct Store;
impl Action for Store {
    fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.execute_with_argument(c, "")
    }
    fn supports_arguments(&self) -> bool {
        true
    }
    fn execute_with_argument(
        &self,
        c: &mut ActionContext<'_>,
        arg: &str,
    ) -> Result<(), ActionError> {
        c.set_extension_values(
            b"payload",
            vec![if arg == "empty" {
                Vec::new()
            } else {
                arg.as_bytes().to_vec()
            }],
        );
        Ok(())
    }
}
#[derive(Debug)]
struct Read;
impl Variable for Read {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_context(
        &self,
        selector: &[u8],
        _: &Request<'_>,
        c: &modsec::ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValue>>, VariableError> {
        if selector != b"READ" {
            return Ok(None);
        }
        Ok(Some(
            c.values(b"payload")
                .unwrap_or_default()
                .iter()
                .map(|v| CustomVariableValue {
                    key: None,
                    value: v.clone(),
                })
                .collect(),
        ))
    }
}
#[derive(Debug)]
struct Fail;
impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failed")
    }
}
impl Error for Fail {}
#[derive(Debug)]
struct ErrorRead;
impl Variable for ErrorRead {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_context(
        &self,
        _: &[u8],
        _: &Request<'_>,
        _: &modsec::ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValue>>, VariableError> {
        Err(VariableError::new(Fail))
    }
}
fn setup() -> modsec::RuleSet {
    let mut c = EngineConfig::new();
    c.actions_mut().register("store", Store).unwrap();
    c.variables_mut().register("read", Read).unwrap();
    Engine.load_with_config("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GO\" \"id:7101,phase:1,pass,store:'pear'\"\nSecRule READ \"@streq pear\" \"id:7102,phase:1,deny,status:403\"\nSecRule READ \"@streq pear\" \"id:7103,phase:2,deny,status:403\"", &c).unwrap()
}
#[test]
fn action_values_are_visible_same_phase_and_later_phase_without_transaction_leaks() {
    fn assert_send<T: Send>() {}
    assert_send::<modsec::Transaction<'static, 'static>>();
    let rules = setup();
    let mut a = rules.transaction(Request::new("GO"));
    let mut b = rules.transaction(Request::new("NO"));
    assert_eq!(
        a.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7102
        }
    );
    assert_eq!(b.process_request_headers().unwrap(), Outcome::Continue);
    let mut fresh = rules.transaction(Request::new("NO"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    // A separate ruleset reads the persisted transaction context in phase 2.
    let later_rules = later_rules();
    let mut later = later_rules.transaction(Request::new("GO"));
    assert_eq!(later.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        later.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7122
        }
    );
}

#[test]
fn absent_is_known_empty_and_fallible_errors_propagate() {
    let mut c = EngineConfig::new();
    c.variables_mut().register("read", Read).unwrap();
    c.variables_mut().register("bad", ErrorRead).unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule &READ \"@eq 0\" \"id:7110,phase:1,pass\"\nSecRule BAD \"@streq x\" \"id:7111,phase:1,pass\"", &c).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::Variable(_))
    ));
}

fn later_rules() -> modsec::RuleSet {
    let mut c = EngineConfig::new();
    c.actions_mut().register("store", Store).unwrap();
    c.variables_mut().register("read", Read).unwrap();
    Engine.load_with_config("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GO\" \"id:7121,phase:1,pass,store:'pear'\"\nSecRule &READ \"@eq 1\" \"id:7122,phase:2,deny,status:403\"", &c).unwrap()
}

#[test]
fn present_empty_action_value_is_distinct_from_missing_label() {
    let mut c = EngineConfig::new();
    c.actions_mut().register("store", Store).unwrap();
    c.variables_mut().register("read", Read).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GO\" \"id:7131,phase:1,pass,store:'empty'\"\nSecRule &READ \"@eq 1\" \"id:7132,phase:1,deny,status:403\"",
        &c,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GO"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 7132
        }
    );
}
