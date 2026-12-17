use modsec::{Engine, Request, collections::ResourceBindingError};
fn main() {
 let rules = Engine.load("SecRuleEngine On\n").unwrap();
 let tx = rules.transaction(Request::new("GET"));
 let result = tx.bind_resource("");
 println!("host_empty_bind={result:?}");
 println!("host_empty_bind_assertion={}",matches!(result,Err(ResourceBindingError::EmptyKey)));
 println!("rule_binding_after_host_call={:?}",tx.resource_collection_key());
}
