use modsec::{CustomVariableValue, Engine, EngineConfig, Outcome, Request, Variable};
use std::error::Error as _;
use std::sync::{Arc, Mutex};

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

#[test]
fn registered_scalar_variable_is_available_in_retained_logdata() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175201,phase:1,pass,log,msg:'fruit check',logdata:'fruit=%{FRUIT}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("fruit=pear"));
}

#[derive(Debug)]
struct Missing;
impl Variable for Missing {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
}

#[test]
fn missing_value_negative_match_and_rule_set_reuse_are_isolated() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Missing).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq POST \"id:175202,phase:1,pass,log,msg:'fruit check',logdata:'[%{FRUIT}]'\"",
        &config,
    ).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    assert_eq!(get.process_request_headers().unwrap(), Outcome::Continue);
    assert!(get.messages().is_empty());
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(post.messages()[0].logdata.as_deref(), Some("[]"));
    let mut next_get = rules.transaction(Request::new("GET"));
    next_get.process_request_headers().unwrap();
    assert!(next_get.messages().is_empty());
}

#[derive(Debug)]
struct FruitFailure;
impl std::fmt::Display for FruitFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("fruit unavailable")
    }
}
impl std::error::Error for FruitFailure {}
#[derive(Debug)]
struct BrokenFruit;
impl Variable for BrokenFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_context(
        &self,
        _: &[u8],
        _: &Request<'_>,
        _: &modsec::ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValue>>, modsec::VariableError> {
        Err(modsec::VariableError::new(FruitFailure))
    }
}

#[test]
fn provider_error_is_typed_and_does_not_create_a_message() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", BrokenFruit)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175203,phase:1,pass,log,msg:'fruit check',logdata:'fruit=%{FRUIT}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    match error {
        modsec::TransactionError::Variable(error) => {
            assert!(error.source().unwrap().is::<FruitFailure>());
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(tx.messages().is_empty());
}

#[derive(Debug, Clone)]
struct Observed(Arc<Mutex<Vec<Vec<u8>>>>, Option<Vec<u8>>);
impl Variable for Observed {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_context(
        &self,
        selector: &[u8],
        _: &Request<'_>,
        _: &modsec::ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValue>>, modsec::VariableError> {
        self.0.lock().unwrap().push(selector.to_vec());
        Ok(self
            .1
            .clone()
            .map(|value| vec![CustomVariableValue { key: None, value }]))
    }
}

fn run_logdata(rule: &str, config: &EngineConfig, method: &str) -> Vec<String> {
    let rules = Engine
        .load_with_config(&format!("SecRuleEngine On\n{rule}"), config)
        .unwrap();
    let mut tx = rules.transaction(Request::new(method));
    tx.process_request_headers().unwrap();
    tx.messages()
        .iter()
        .filter_map(|m| m.logdata.clone())
        .collect()
}

#[test]
fn lookup_is_lazy_and_empty_is_distinct_from_absent() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", Observed(calls.clone(), Some(Vec::new())))
        .unwrap();
    let rule = "SecRule REQUEST_METHOD @streq POST \"id:175204,phase:1,pass,log,msg:'fruit',logdata:'[%{FRUIT}]'\"";
    let messages = run_logdata(rule, &config, "GET");
    assert!(messages.is_empty());
    assert!(
        calls.lock().unwrap().is_empty(),
        "provider must not run before a match"
    );
    let messages = run_logdata(rule, &config, "POST");
    assert_eq!(messages, ["[]"]);
    assert_eq!(*calls.lock().unwrap(), [b"FRUIT".to_vec()]);

    let missing = Arc::new(Mutex::new(Vec::new()));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", Observed(missing.clone(), None))
        .unwrap();
    let messages = run_logdata(rule, &config, "POST");
    assert_eq!(messages, ["[]"]);
    assert_eq!(*missing.lock().unwrap(), [b"FRUIT".to_vec()]);
}

#[test]
fn unknown_and_malformed_macro_forms_are_not_silently_swallowed() {
    let config = EngineConfig::new();
    let unknown = "SecRule REQUEST_METHOD @streq GET \"id:175205,phase:1,pass,log,msg:'x',logdata:'%{UNKNOWN}'\"";
    let error = Engine
        .load_with_config(&format!("SecRuleEngine On\n{unknown}"), &config)
        .unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax, "{error:?}");

    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let malformed = "SecRule REQUEST_METHOD @streq GET \"id:175206,phase:1,pass,log,msg:'x',logdata:'%{FRUIT'\"";
    let rules = Engine
        .load_with_config(&format!("SecRuleEngine On\n{malformed}"), &config)
        .unwrap();
    let error = rules
        .transaction(Request::new("GET"))
        .process_request_headers()
        .unwrap_err();
    assert!(
        matches!(error, modsec::TransactionError::State(_)),
        "{error:?}"
    );
}

#[test]
fn named_count_multimatch_retains_each_registered_logdata_expansion() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecAction \"id:175207,phase:1,pass,nolog,setvar:tx.round=0\"\nSecRule &ARGS_GET:guava \"@contains 3\" \"id:175208,phase:1,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:round,logdata:'round=%{TX.round},fruit=%{FRUIT}',setvar:tx.round=+1\"",
            &config,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/basket?guava=green&guava=gold&guava=pink",
    ));
    tx.process_request_headers().unwrap();
    let data: Vec<_> = tx
        .messages()
        .iter()
        .filter(|message| message.rule_id == 175208)
        .map(|message| message.logdata.as_deref())
        .collect();
    assert_eq!(
        data,
        [
            Some("round=1,fruit=pear"),
            Some("round=2,fruit=pear"),
            Some("round=3,fruit=pear"),
        ]
    );

    let mut broken = EngineConfig::new();
    broken
        .variables_mut()
        .register("FRUIT", BrokenFruit)
        .unwrap();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecRule &ARGS_GET:guava \"@contains 3\" \"id:175209,phase:1,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:round,logdata:'round=%{TX.round},fruit=%{FRUIT}',setvar:tx.round=+1\"",
            &broken,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/basket?guava=green&guava=gold&guava=pink",
    ));
    let error = tx.process_request_headers().unwrap_err();
    match error {
        modsec::TransactionError::Variable(error) => {
            assert!(error.source().unwrap().is::<FruitFailure>());
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(tx.messages().is_empty());
}
