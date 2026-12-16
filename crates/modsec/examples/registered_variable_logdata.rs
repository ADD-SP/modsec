use modsec::{CustomVariableValue, Engine, EngineConfig, Request, Variable};

#[derive(Debug)]
struct Fruit;
impl Variable for Fruit {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"FRUIT").then(|| vec![b"pear".to_vec()])
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        self.resolve(selector).map(|values| {
            values
                .into_iter()
                .map(|value| CustomVariableValue { key: None, value })
                .collect()
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit)?;
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175201,phase:1,pass,log,msg:'fruit check',logdata:'fruit=%{FRUIT}'\"",
        &config,
    )?;
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers()?;
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("fruit=pear"));
    Ok(())
}
