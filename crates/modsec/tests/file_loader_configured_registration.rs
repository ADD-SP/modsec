use modsec::{
    Action, ActionContext, ActionError, Engine, EngineConfig, Operator, OperatorError, Outcome,
    Request,
};

#[derive(Debug)]
struct Fruit;
impl Operator for Fruit {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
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
fn config() -> EngineConfig {
    let mut c = EngineConfig::new();
    c.operators_mut().register("fruit", Fruit).unwrap();
    c.actions_mut().register("first", Label("first")).unwrap();
    c.actions_mut().register("second", Label("second")).unwrap();
    c
}
const SOURCE: &str = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@fruit POST\" \"id:93001,phase:1,first,second,deny,status:418\"";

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
