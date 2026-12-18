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

#[test]
fn registered_scalar_is_expanded_in_ordinary_message() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175200,phase:1,pass,log,msg:'fruit=%{FRUIT}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit=pear"));
}

#[test]
fn ordinary_builtin_literal_control_uses_same_rule_files() {
    // The registered-provider path is Rust-specific; this parallel control
    // exercises the ordinary native literal macro with the same rule text.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD @streq GET \"id:175210,phase:1,pass,log,msg:'fruit=%{TX.fruit}'\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.tx_set("TX.fruit", b"pear").unwrap();
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit=pear"));
}

#[test]
fn registered_scalar_is_collected_from_updated_message_template() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175205,phase:1,pass,log,setvar:'TX.fruit=plum'\"\nSecRuleUpdateActionById 175205 \"msg:'fruit=%{FRUIT},native=%{TX.fruit}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("fruit=pear,native=plum")
    );
}

#[test]
fn explicit_declared_message_precedes_update_and_expands_native_macros() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175207,phase:1,pass,log,msg:'declared=%{REQUEST_METHOD}',setvar:'TX.fruit=plum'\"\nSecRuleUpdateActionById 175207 \"msg:'updated=%{FRUIT},native=%{TX.fruit}'\"",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("declared=GET"));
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
    // Native runtime-string parsing rejects an unfinished macro at load time,
    // even when its variable name is registered.
    let error = Engine
        .load_with_config(&format!("SecRuleEngine On\n{malformed}"), &config)
        .unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax, "{error:?}");
}

#[test]
fn named_count_multimatch_retains_each_registered_logdata_expansion() {
    let mut config = EngineConfig::new();
    config.variables_mut().register("FRUIT", Fruit).unwrap();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecAction \"id:175207,phase:1,pass,nolog,setvar:tx.round=0\"\nSecRule &ARGS_GET:guava \"@contains 3\" \"id:175208,phase:1,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:'round=%{TX.round},fruit=%{FRUIT}',logdata:'round=%{TX.round},fruit=%{FRUIT}',setvar:tx.round=+1\"",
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
    let messages: Vec<_> = tx
        .messages()
        .iter()
        .filter(|message| message.rule_id == 175208)
        .map(|message| message.message.as_deref())
        .collect();
    assert_eq!(
        messages,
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

#[derive(Debug)]
struct KeyedFruit;
impl Variable for KeyedFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        selector.eq_ignore_ascii_case(b"FRUIT:PEAR").then(|| {
            vec![
                CustomVariableValue {
                    key: Some(b"pear".to_vec()),
                    value: b"apple".to_vec(),
                },
                CustomVariableValue {
                    key: Some(b"plum".to_vec()),
                    value: b"plum".to_vec(),
                },
            ]
        })
    }
}

#[test]
fn registered_keyed_provider_projects_one_case_insensitive_member_in_logdata() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", KeyedFruit)
        .unwrap();
    let rule = "SecRule REQUEST_METHOD @streq GET \"id:175207,phase:1,pass,log,msg:'fruit',logdata:'%{FRUIT:PEAR}'\"";
    let rules = Engine
        .load_with_config(&format!("SecRuleEngine On\n{rule}"), &config)
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("apple"));
}

#[derive(Debug)]
struct KeyedValues(Vec<CustomVariableValue>);
impl Variable for KeyedValues {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        selector
            .eq_ignore_ascii_case(b"FRUIT:PEAR")
            .then(|| self.0.clone())
    }
}

fn keyed_result(values: Vec<CustomVariableValue>) -> Result<Vec<String>, modsec::TransactionError> {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", KeyedValues(values))
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175208,phase:1,pass,log,msg:'fruit',logdata:'[%{FRUIT:PEAR}]'\"", &config).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers()?;
    Ok(tx
        .messages()
        .iter()
        .filter_map(|m| m.logdata.clone())
        .collect())
}

fn keyed_value(key: Option<&[u8]>, value: &[u8]) -> CustomVariableValue {
    CustomVariableValue {
        key: key.map(<[u8]>::to_vec),
        value: value.to_vec(),
    }
}

#[test]
fn keyed_projection_distinguishes_absent_empty_and_wrong_name() {
    assert_eq!(
        keyed_result(vec![keyed_value(Some(b"plum"), b"plum")]).unwrap(),
        ["[]"]
    );
    assert_eq!(
        keyed_result(vec![keyed_value(Some(b"pear"), b"")]).unwrap(),
        ["[]"]
    );
    assert_eq!(
        keyed_result(vec![keyed_value(Some(b"pear"), b"guava")]).unwrap(),
        ["[guava]"]
    );
}

#[test]
fn keyed_projection_rejects_multiple_selected_values_with_typed_cause() {
    let error = keyed_result(vec![
        keyed_value(Some(b"pear"), b"guava"),
        keyed_value(Some(b"PEAR"), b"mango"),
    ])
    .unwrap_err();
    let modsec::TransactionError::Variable(error) = error else {
        panic!("unexpected error: {error:?}")
    };
    assert!(
        error
            .source()
            .unwrap()
            .is::<modsec::RegisteredLogdataShapeError>()
    );
}

#[test]
fn assignment_keyed_projection_matches_case_insensitively_and_rejects_duplicates() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register(
            "FRUIT",
            KeyedValues(vec![keyed_value(Some(b"pear"), b"guava")]),
        )
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175209,phase:1,pass,setvar:tx.selected=%{FRUIT:PEAR}\"", &config).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("selected").unwrap(), Some(&b"guava"[..]));

    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register(
            "FRUIT",
            KeyedValues(vec![
                keyed_value(Some(b"pear"), b"guava"),
                keyed_value(Some(b"PEAR"), b"mango"),
            ]),
        )
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175210,phase:1,pass,setvar:tx.selected=%{FRUIT:PEAR}\"", &config).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    let modsec::TransactionError::Variable(error) = error else {
        panic!("unexpected error: {error:?}")
    };
    assert!(
        error
            .source()
            .unwrap()
            .is::<modsec::RegisteredLogdataShapeError>()
    );
}

#[derive(Debug)]
struct DotSelector;
impl Variable for DotSelector {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        (selector == b"FRUIT.PEAR").then(|| vec![keyed_value(Some(b"pear"), b"plum")])
    }
}

#[test]
fn dot_delimiter_binds_provider_and_member_at_the_first_boundary() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", DotSelector)
        .unwrap();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175209,phase:1,pass,log,msg:'fruit',logdata:'%{FRUIT.PEAR}'\"",
            &config,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("plum"));
}

mod assignment_prototype {
    use super::*;
    use std::borrow::Cow;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Debug)]
    struct BorrowedFruit(Arc<AtomicUsize>);
    impl Variable for BorrowedFruit {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn try_resolve_borrowed_values_with_context<'a>(
            &self,
            selector: &[u8],
            request: &'a Request<'_>,
            _: &modsec::ExtensionContext,
        ) -> Result<Option<Vec<modsec::CustomVariableValueRef<'a>>>, modsec::VariableError>
        {
            assert_eq!(selector, b"FRUIT");
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(Some(vec![modsec::CustomVariableValueRef {
                key: None,
                value: Cow::Borrowed(request.method()),
            }]))
        }
    }

    #[derive(Debug)]
    struct BorrowedShape(bool);
    impl Variable for BorrowedShape {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn try_resolve_borrowed_values_with_context<'a>(
            &self,
            _: &[u8],
            request: &'a Request<'_>,
            _: &modsec::ExtensionContext,
        ) -> Result<Option<Vec<modsec::CustomVariableValueRef<'a>>>, modsec::VariableError>
        {
            let value = || modsec::CustomVariableValueRef {
                key: None,
                value: Cow::Borrowed(request.method()),
            };
            Ok(Some(if self.0 {
                vec![value(), value()]
            } else {
                vec![modsec::CustomVariableValueRef {
                    key: Some(Cow::Borrowed(b"ripe")),
                    value: Cow::Borrowed(request.method()),
                }]
            }))
        }
    }

    #[test]
    fn borrowed_unkeyed_shapes_reject_but_singleton_and_keyed_selection_work() {
        for (multiple, selector) in [(true, "FRUIT"), (false, "FRUIT")] {
            let mut c = EngineConfig::new();
            c.variables_mut()
                .register("FRUIT", BorrowedShape(multiple))
                .unwrap();
            let rules = Engine.load_with_config(
                &format!("SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175280,phase:1,pass,log,msg:'fruit',logdata:'%{{{selector}}}'\""),
                &c,
            ).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            let error = tx.process_request_headers().unwrap_err();
            match error {
                modsec::TransactionError::Variable(error) => assert!(
                    error
                        .source()
                        .unwrap()
                        .is::<modsec::RegisteredLogdataShapeError>()
                ),
                other => panic!("unexpected error: {other:?}"),
            }
            assert!(tx.messages().is_empty());
        }

        let mut c = EngineConfig::new();
        c.variables_mut()
            .register("FRUIT", BorrowedShape(false))
            .unwrap();
        let rules = Engine.load_with_config(
            "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:175281,phase:1,pass,log,msg:'fruit',logdata:'%{FRUIT:ripe}'\"",
            &c,
        ).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("GET"));
    }

    #[test]
    fn borrowed_bytes_are_retained_without_second_expansion_and_lookup_is_lazy() {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut c = EngineConfig::new();
        c.variables_mut()
            .register("FRUIT", BorrowedFruit(calls.clone()))
            .unwrap();
        let rules = Engine.load_with_config(
            "SecRule REQUEST_URI @streq /basket \"id:175250,phase:1,pass,log,setvar:tx.fruit=%{fRuIt},logdata:'fruit=%{TX.fruit}'\"",
            &c).unwrap();
        let bytes = b"+pear\xff%{TX.missing}=plum".to_vec();
        let mut no = rules.transaction(Request::with_uri(&bytes, b"/other"));
        no.process_request_headers().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        let mut tx = rules.transaction(Request::with_uri(&bytes, b"/basket"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(bytes.as_slice()));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let mut fresh = rules.transaction(Request::with_uri(b"plum", b"/other"));
        fresh.process_request_headers().unwrap();
        assert_eq!(fresh.tx_get("fruit").unwrap(), None);
    }

    #[test]
    fn typed_failure_leaves_old_destination_and_prior_writes_untouched() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", BrokenFruit).unwrap();
        let rules = Engine.load_with_config(
            "SecAction \"id:175251,phase:1,pass,nolog,setvar:tx.fruit=pear,setvar:tx.earlier=plum,setvar:tx.fruit=%{FRUIT},setvar:tx.later=apple\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let error = tx.process_request_headers().unwrap_err();
        let modsec::TransactionError::Variable(error) = error else {
            panic!("{error:?}")
        };
        assert!(error.source().unwrap().is::<FruitFailure>());
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"pear".as_slice()));
        assert_eq!(tx.tx_get("earlier").unwrap(), Some(b"plum".as_slice()));
        assert_eq!(tx.tx_get("later").unwrap(), None);
    }

    #[test]
    fn missing_and_known_empty_store_empty_and_unknown_is_rejected() {
        for value in [None, Some(Vec::new())] {
            let calls = Arc::new(Mutex::new(Vec::new()));
            let mut c = EngineConfig::new();
            c.variables_mut()
                .register("FRUIT", Observed(calls.clone(), value))
                .unwrap();
            let rules = Engine.load_with_config(
                "SecAction \"id:175252,phase:1,pass,log,msg:fruit,setvar:tx.fruit=%{FRUIT},logdata:'[%{TX.fruit}]'\"",
                &c).unwrap();
            let mut tx = rules.transaction(Request::new("GET"));
            tx.process_request_headers().unwrap();
            assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"".as_slice()));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("[]"));
            assert_eq!(*calls.lock().unwrap(), [b"FRUIT".to_vec()]);
        }
        // Preserve the preexisting load/runtime boundary for unknown bare
        // native names: they are not registered-missing values.
        let unknown = Engine
            .load("SecAction \"id:175253,phase:1,pass,setvar:tx.fruit=%{UNKNOWN}\"")
            .unwrap();
        assert!(matches!(
            unknown
                .transaction(Request::new("GET"))
                .process_request_headers(),
            Err(modsec::TransactionError::State(_))
        ));
    }

    #[test]
    fn phase_default_failure_preserves_completed_candidate_writes() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", BrokenFruit).unwrap();
        let rules = Engine.load_with_config(
            "SecDefaultAction \"phase:1,pass,setvar:tx.default=%{FRUIT}\"\nSecRule ARGS_GET:guava @streq pear \"id:292503,phase:1,pass,setvar:tx.hits=+1\"\nSecAction \"id:292504,phase:1,pass,setvar:tx.after=seen\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/basket?guava=pear&GUAVA=pear"));
        let modsec::TransactionError::Variable(error) = tx.process_request_headers().unwrap_err()
        else {
            panic!("expected typed provider error")
        };
        assert!(error.source().unwrap().is::<FruitFailure>());
        assert_eq!(tx.tx_get("hits").unwrap(), Some(b"2".as_slice()));
        assert_eq!(tx.tx_get("default").unwrap(), None);
        assert_eq!(tx.tx_get("after").unwrap(), None);
    }

    #[test]
    fn effective_defaults_updates_and_repeated_query_slots_resolve_at_execution() {
        let calls = Arc::new(AtomicUsize::new(0));
        let default_calls = Arc::new(Mutex::new(Vec::new()));
        let mut c = EngineConfig::new();
        c.variables_mut()
            .register("FRUIT", BorrowedFruit(calls.clone()))
            .unwrap();
        c.variables_mut()
            .register(
                "DEFAULT_FRUIT",
                Observed(default_calls.clone(), Some(b"plum".to_vec())),
            )
            .unwrap();
        let rules = Engine.load_with_config(
            "SecDefaultAction \"phase:1,pass,log,setvar:tx.default=%{DEFAULT_FRUIT}\"\nSecRule ARGS_GET:guava @streq pear \"id:175254,phase:1,pass,log,setvar:tx.fruit=apple\"\nSecRuleUpdateActionById 175254 \"setvar:tx.fruit=%{FRUIT}\"",
            &c).unwrap();
        let mut tx =
            rules.transaction(Request::with_uri(b"plum", b"/basket?guava=pear&guava=pear"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
        assert_eq!(tx.tx_get("default").unwrap(), Some(b"plum".as_slice()));
        // Explicit update assignments visit both candidates; phase defaults
        // resolve only once at full-match commit. Separate counters prevent
        // one path masking an extra/missing call in the other.
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(*default_calls.lock().unwrap(), [b"DEFAULT_FRUIT".to_vec()]);
    }

    #[derive(Debug)]
    struct Many;
    impl Variable for Many {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            Some(vec![b"pear".to_vec(), b"plum".to_vec()])
        }
    }

    #[test]
    fn ambiguous_values_do_not_partially_overwrite() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", Many).unwrap();
        let rules = Engine.load_with_config(
            "SecAction \"id:175255,phase:1,pass,setvar:tx.fruit=apple,setvar:tx.fruit=%{FRUIT}\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let modsec::TransactionError::Variable(error) = tx.process_request_headers().unwrap_err()
        else {
            panic!("expected variable error")
        };
        assert!(
            error
                .source()
                .unwrap()
                .is::<modsec::RegisteredAssignmentShapeError>()
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"apple".as_slice()));
    }
    #[test]
    fn unsupported_provider_forms_are_rejected_not_inert() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", Fruit).unwrap();
        for operand in [
            "setvar:tx.fruit=prefix%{FRUIT}",
            "setvar:tx.fruit=+%{FRUIT}",
            "setvar:tx.%{FRUIT}=pear",
            "setvar:tx.%{TX.name}=%{FRUIT}",
        ] {
            let rule = format!("SecAction \"id:175256,phase:1,pass,{operand}\"");
            assert!(Engine.load_with_config(&rule, &c).is_err(), "{operand}");
        }
        let chain = "SecRule REQUEST_METHOD @streq GET \"id:175257,phase:1,pass,chain\"\nSecRule REQUEST_METHOD @streq GET \"setvar:tx.fruit=%{FRUIT}\"";
        assert!(Engine.load_with_config(chain, &c).is_err());
    }

    #[test]
    fn count_multimatch_resolves_each_round() {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut c = EngineConfig::new();
        c.variables_mut()
            .register("FRUIT", BorrowedFruit(calls.clone()))
            .unwrap();
        let rules = Engine.load_with_config(
            "SecRule &ARGS_GET:guava \"@contains 3\" \"id:175258,phase:1,pass,log,multiMatch,t:none,t:hexEncode,t:hexEncode,msg:fruit,setvar:tx.fruit=%{FRUIT},logdata:'%{TX.fruit}'\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::with_uri(
            b"pear",
            b"/basket?guava=green&guava=gold&guava=pink",
        ));
        tx.process_request_headers().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 3);
        assert_eq!(tx.messages().len(), 3);
        assert!(
            tx.messages()
                .iter()
                .all(|m| m.logdata.as_deref() == Some("pear"))
        );
    }

    #[derive(Debug)]
    struct StoreFruit;
    impl modsec::Action for StoreFruit {
        fn execute(
            &self,
            context: &mut modsec::ActionContext<'_>,
        ) -> Result<(), modsec::ActionError> {
            context.set_extension_values(b"basket", vec![b"plum".to_vec()]);
            Ok(())
        }
    }
    #[derive(Debug)]
    struct ContextFruit;
    impl Variable for ContextFruit {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn try_resolve_values_with_context(
            &self,
            _: &[u8],
            _: &Request<'_>,
            context: &modsec::ExtensionContext,
        ) -> Result<Option<Vec<CustomVariableValue>>, modsec::VariableError> {
            Ok(context.values(b"basket").map(|values| {
                values
                    .iter()
                    .map(|v| CustomVariableValue {
                        key: None,
                        value: v.clone(),
                    })
                    .collect()
            }))
        }
    }
    #[test]
    fn assignment_uses_current_action_context_and_fresh_transaction_context() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", ContextFruit).unwrap();
        c.actions_mut().register("storefruit", StoreFruit).unwrap();
        let rules = Engine.load_with_config(
            "SecRule REQUEST_METHOD @streq pear \"id:175259,phase:1,pass,storefruit,setvar:tx.fruit=%{FRUIT}\"\nSecAction \"id:175260,phase:1,pass,setvar:tx.after=%{FRUIT}\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::new("pear"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
        assert_eq!(tx.tx_get("after").unwrap(), Some(b"plum".as_slice()));
        let mut fresh = rules.transaction(Request::new("apple"));
        fresh.process_request_headers().unwrap();
        assert_eq!(fresh.tx_get("fruit").unwrap(), None);
        assert_eq!(fresh.tx_get("after").unwrap(), Some(b"".as_slice()));
    }
    #[derive(Debug)]
    struct KeyedFruit;
    impl Variable for KeyedFruit {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            None
        }
        fn resolve_values(&self, _: &[u8]) -> Option<Vec<CustomVariableValue>> {
            Some(vec![CustomVariableValue {
                key: Some(b"pear".to_vec()),
                value: b"plum".to_vec(),
            }])
        }
    }
    #[test]
    fn keyed_result_is_not_a_scalar_and_preserves_destination() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", KeyedFruit).unwrap();
        let rules = Engine.load_with_config(
            "SecAction \"id:175261,phase:1,pass,setvar:tx.fruit=apple,setvar:tx.fruit=%{FRUIT}\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let modsec::TransactionError::Variable(error) = tx.process_request_headers().unwrap_err()
        else {
            panic!("expected variable error")
        };
        assert!(
            error
                .source()
                .unwrap()
                .is::<modsec::RegisteredAssignmentShapeError>()
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"apple".as_slice()));
    }

    #[test]
    fn assignment_projects_one_static_collection_key_and_missing_key_is_empty() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", KeyedFruit).unwrap();
        let rules = Engine.load_with_config(
            "SecAction \"id:175263,phase:1,pass,setvar:tx.fruit=%{FRUIT:pear},setvar:tx.missing=%{FRUIT:apple}\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
        assert_eq!(tx.tx_get("missing").unwrap(), Some(b"".as_slice()));
    }

    #[test]
    fn assignment_key_matching_is_case_insensitive_and_duplicate_matches_fail() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", KeyedFruit).unwrap();
        let rules = Engine
            .load_with_config(
                "SecAction \"id:175264,phase:1,pass,setvar:tx.fruit=%{FRUIT:PEAR}\"",
                &c,
            )
            .unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));

        let duplicate = KeyedValues(vec![
            CustomVariableValue {
                key: Some(b"pear".to_vec()),
                value: b"plum".to_vec(),
            },
            CustomVariableValue {
                key: Some(b"PEAR".to_vec()),
                value: b"apple".to_vec(),
            },
        ]);
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", duplicate).unwrap();
        let rules = Engine.load_with_config(
            "SecAction \"id:175265,phase:1,pass,setvar:tx.fruit=old,setvar:tx.fruit=%{FRUIT:pear}\"",
            &c).unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let modsec::TransactionError::Variable(error) = tx.process_request_headers().unwrap_err()
        else {
            panic!("expected typed selector shape error")
        };
        assert!(
            error
                .source()
                .unwrap()
                .is::<modsec::RegisteredLogdataShapeError>()
        );
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"old".as_slice()));
    }
    #[test]
    fn header_candidate_replay_invokes_provider_for_each_match() {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut c = EngineConfig::new();
        c.variables_mut()
            .register("FRUIT", BorrowedFruit(calls.clone()))
            .unwrap();
        let rules = Engine.load_with_config(
            "SecRule REQUEST_HEADERS:X-Fruit @streq pear \"id:175262,phase:1,pass,setvar:tx.fruit=%{FRUIT}\"",
            &c).unwrap();
        let headers = [
            modsec::Header {
                name: b"X-Fruit",
                value: b"pear",
            },
            modsec::Header {
                name: b"X-Fruit",
                value: b"pear",
            },
        ];
        let mut tx = rules.transaction(Request::new("plum").with_headers(&headers));
        tx.process_request_headers().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"plum".as_slice()));
    }

    #[derive(Debug)]
    struct EmptyList;
    impl Variable for EmptyList {
        fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
            Some(Vec::new())
        }
    }
    #[test]
    fn known_empty_list_is_empty_scalar_interpolation() {
        let mut c = EngineConfig::new();
        c.variables_mut().register("FRUIT", EmptyList).unwrap();
        let rules = Engine
            .load_with_config(
                "SecAction \"id:175263,phase:1,pass,setvar:tx.fruit=%{FRUIT}\"",
                &c,
            )
            .unwrap();
        let mut tx = rules.transaction(Request::new("pear"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"".as_slice()));
    }
}
