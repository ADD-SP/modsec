use modsec::{Engine, EngineConfig, Operator, OperatorError, Outcome, Request, Variable};

#[derive(Debug)]
struct CustomVariable;
impl Variable for CustomVariable {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"CUSTOM_VALUE").then(|| vec![b"violet".to_vec()])
    }
}

#[derive(Debug)]
struct CustomOperator;
impl Operator for CustomOperator {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}

#[test]
fn configured_loader_combines_custom_variables_and_operators() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("CUSTOM_VALUE", CustomVariable)
        .unwrap();
    config
        .operators_mut()
        .register("custom_eq", CustomOperator)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule CUSTOM_VALUE \"@custom_eq violet\" \"id:8901,phase:1,deny,status:429\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 8901
        }
    );
}

#[test]
fn completed_chain_retains_registered_message_and_keyed_logdata() {
    use modsec::CustomVariableValue;
    #[derive(Debug)]
    struct Labels;
    impl Variable for Labels {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
            match selector {
                b"FRUIT" => Some(vec![CustomVariableValue {
                    key: None,
                    value: b"pear".to_vec(),
                }]),
                b"FRUIT:KIND" => Some(vec![CustomVariableValue {
                    key: Some(b"kind".to_vec()),
                    value: b"pear".to_vec(),
                }]),
                _ => None,
            }
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Labels).unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:8910,phase:1,pass,log,msg:'fruit %{FRUIT}',chain\"\n",
        "SecRule REQUEST_URI \"@streq /pear\" \"logdata:'kind=%{FRUIT:kind}'\"\n",
    ), &config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 8910);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit pear"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("kind=pear"));
}

#[test]
fn retained_chain_uses_child_template_and_resolves_only_after_full_match() {
    use modsec::CustomVariableValue;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    #[derive(Debug)]
    struct Fruit(Arc<AtomicUsize>);
    impl Variable for Fruit {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
            self.0.fetch_add(1, Ordering::SeqCst);
            (selector == b"FRUIT").then(|| {
                vec![CustomVariableValue {
                    key: None,
                    value: b"plum".to_vec(),
                }]
            })
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", Fruit(calls.clone()))
        .unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD @streq GET \"id:8911,phase:1,pass,log,msg:'starter=%{FRUIT}',chain\"\n",
        "SecRule REQUEST_URI @streq /pear \"msg:'child=%{FRUIT}'\"\n",
    ), &config).unwrap();
    let mut miss = rules.transaction(Request::with_uri(b"GET", b"/other"));
    assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
    assert!(miss.messages().is_empty());
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "later-link miss must stay lazy"
    );
    let mut hit = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(hit.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(hit.messages().len(), 1);
    assert_eq!(hit.messages()[0].rule_id, 8911);
    assert_eq!(hit.messages()[0].message.as_deref(), Some("starter=plum"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/other"));
    fresh.process_request_headers().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn retained_chain_preserves_empty_and_non_utf8_provider_bytes() {
    use modsec::CustomVariableValue;
    #[derive(Debug)]
    struct Bytes;
    impl Variable for Bytes {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
            match selector {
                b"FRUIT" => Some(vec![CustomVariableValue {
                    key: None,
                    value: b"\xffpear".to_vec(),
                }]),
                b"FRUIT:EMPTY" => Some(vec![CustomVariableValue {
                    key: Some(b"empty".to_vec()),
                    value: Vec::new(),
                }]),
                _ => None,
            }
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Bytes).unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD @streq GET \"id:8912,phase:1,pass,log,msg:'%{FRUIT}',logdata:'[%{FRUIT:empty}]',chain\"\n",
        "SecRule REQUEST_URI @streq /pear \"\"\n"
    ), &config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("�pear"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("[]"));
}

#[test]
fn retained_chain_missing_value_and_ordinary_tx_label_keep_order() {
    use modsec::CustomVariableValue;
    #[derive(Debug)]
    struct Missing;
    impl Variable for Missing {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, _: &[u8]) -> Option<Vec<CustomVariableValue>> {
            None
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Missing).unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:8913,phase:1,pass,nolog,setvar:TX.fruit=plum\"\n",
        "SecRule REQUEST_METHOD @streq GET \"id:8914,phase:1,pass,log,msg:'tx=%{TX.fruit};custom=[%{FRUIT}]',chain\"\n",
        "SecRule REQUEST_URI @streq /pear \"logdata:'tx=%{TX.fruit};custom=[%{FRUIT}]'\"\n",
    ), &config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 8914);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("tx=plum;custom=[]")
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some("tx=plum;custom=[]")
    );
}

#[test]
fn retained_chain_provider_errors_remain_typed() {
    use modsec::CustomVariableValue;
    #[derive(Debug)]
    struct Broken;
    #[derive(Debug)]
    struct Cause;
    impl std::fmt::Display for Cause {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("broken fruit")
        }
    }
    impl std::error::Error for Cause {}
    impl Variable for Broken {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, _: &[u8]) -> Option<Vec<CustomVariableValue>> {
            None
        }
        fn try_resolve_values_with_context(
            &self,
            _: &[u8],
            _: &Request<'_>,
            _: &modsec::ExtensionContext,
        ) -> Result<Option<Vec<CustomVariableValue>>, modsec::VariableError> {
            Err(modsec::VariableError::new(Cause))
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Broken).unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD @streq GET \"id:8915,phase:1,pass,log,msg:'%{FRUIT}',chain\"\n",
        "SecRule REQUEST_URI @streq /pear \"\"\n",
    ), &config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    match tx.process_request_headers().unwrap_err() {
        modsec::TransactionError::Variable(error) => {
            assert!(std::error::Error::source(&error).unwrap().is::<Cause>());
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(tx.messages().is_empty());
}

#[test]
fn retained_chain_rejects_invalid_keyed_provider_shape() {
    use modsec::CustomVariableValue;
    #[derive(Debug)]
    struct Duplicate;
    impl Variable for Duplicate {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
            (selector == b"FRUIT:KIND").then(|| {
                vec![
                    CustomVariableValue {
                        key: Some(b"kind".to_vec()),
                        value: b"pear".to_vec(),
                    },
                    CustomVariableValue {
                        key: Some(b"KIND".to_vec()),
                        value: b"plum".to_vec(),
                    },
                ]
            })
        }
    }
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Duplicate).unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD @streq GET \"id:8916,phase:1,pass,log,msg:'fruit',chain\"\n",
        "SecRule REQUEST_URI @streq /pear \"logdata:'%{FRUIT:kind}'\"\n",
    ), &config).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    match tx.process_request_headers().unwrap_err() {
        modsec::TransactionError::Variable(error) => {
            assert!(
                std::error::Error::source(&error)
                    .unwrap()
                    .is::<modsec::RegisteredLogdataShapeError>()
            );
        }
        other => panic!("unexpected error: {other:?}"),
    }
    assert!(tx.messages().is_empty());
}
