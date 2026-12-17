use modsec::{
    Action, ActionContext, ActionError, Engine, EngineConfig, Operator, OperatorError, Outcome,
    Request,
};
use std::sync::Arc;

#[derive(Debug)]
struct Fruit;
impl Operator for Fruit {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}
#[derive(Debug)]
struct EmptyParameter;
impl Operator for EmptyParameter {
    fn evaluate(&self, _value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(parameter.is_empty())
    }
}
#[derive(Debug)]
struct Label(&'static str);
impl Action for Label {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.add_label(self.0);
        Ok(())
    }
}
#[derive(Debug)]
struct Broken;
impl Action for Broken {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Err(ActionError("synthetic failure".into()))
    }
}
fn config() -> EngineConfig {
    let mut c = EngineConfig::new();
    c.operators_mut().register("fruit", Fruit).unwrap();
    c.operators_mut()
        .register("emptyparam", EmptyParameter)
        .unwrap();
    c.actions_mut().register("first", Label("first")).unwrap();
    c.actions_mut().register("second", Label("second")).unwrap();
    c.actions_mut().register("broken", Broken).unwrap();
    c
}
const SOURCE: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit POST\" \"id:93001,phase:1,first,second,deny,status:418\"";

#[test]
fn configured_action_and_operator_dispatch_order_is_transaction_local_and_concurrent() {
    let rules = Engine.load_with_config(SOURCE, &config()).unwrap();
    let mut miss = rules.transaction(Request::new("GET"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.labels().is_empty());
    let mut hit = rules.transaction(Request::new("POST"));
    assert_eq!(
        hit.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 93001
        }
    );
    assert_eq!(hit.labels(), ["first", "second"]);

    let shared = Arc::new(rules);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let rules = Arc::clone(&shared);
            scope.spawn(move || {
                for _ in 0..20 {
                    let mut tx = rules.transaction(Request::new("POST"));
                    assert!(matches!(
                        tx.process_request_headers().unwrap(),
                        Outcome::Deny { rule_id: 93001, .. }
                    ));
                    assert_eq!(tx.labels(), ["first", "second"]);
                }
            });
        }
    });
}

#[test]
fn configured_failure_and_unknown_custom_names_are_explicit() {
    let failing =
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit POST\" \"id:93002,phase:1,broken,pass\"";
    let rules = Engine.load_with_config(failing, &config()).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::Action(_))
    ));
    let missing_action = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit POST\" \"id:93003,phase:1,unknown,pass\"";
    assert!(Engine.load_with_config(missing_action, &config()).is_err());
    let missing_operator =
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@unknown POST\" \"id:93004,phase:1,pass\"";
    assert!(
        Engine
            .load_with_config(missing_operator, &config())
            .is_err()
    );
    assert!(Engine.load(SOURCE).is_err());
}

#[test]
fn custom_operator_receives_expanded_tx_operand_for_ordinary_request_variable() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@unconditionalMatch\" \"id:93005,phase:1,pass,setvar:tx.expected=POST\"\n",
        "SecRule REQUEST_METHOD \"@fruit %{TX.expected}\" \"id:93006,phase:1,deny,status:419\""
    );
    let rules = Engine.load_with_config(source, &config()).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 93006
        }
    );
}

#[test]
fn custom_operator_receives_expanded_operand_for_tx_value_and_regex_candidates() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:93007,phase:1,pass,nolog,setvar:TX.subject=POST,setvar:TX.expected=POST\"\n",
        "SecRule TX:subject \"@fruit %{TX.expected}\" \"id:93008,phase:1,pass,nolog\"\n",
        "SecRule TX:/^subject$/ \"@fruit %{TX.expected}\" \"id:93009,phase:1,deny,status:420\""
    );
    let rules = Engine.load_with_config(source, &config()).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 93009
        }
    );
}

#[test]
fn custom_operator_receives_empty_operand_for_missing_tx_macro() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:93010,phase:1,pass,nolog,setvar:TX.subject=value\"\n",
        "SecRule TX:subject \"@emptyparam %{TX.missing}\" \"id:93011,phase:1,deny,status:421\""
    );
    let rules = Engine.load_with_config(source, &config()).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 421,
            rule_id: 93011
        }
    );
}

#[test]
fn file_loader_uses_the_same_combined_configuration() {
    let path =
        std::env::temp_dir().join(format!("modsec-config-actions-{}.conf", std::process::id()));
    std::fs::write(&path, SOURCE).unwrap();
    let loaded = Engine.load_file_with_config(&path, &config());
    std::fs::remove_file(&path).unwrap();
    let rules = loaded.unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 93001
        }
    );
    assert_eq!(tx.labels(), ["first", "second"]);
}
