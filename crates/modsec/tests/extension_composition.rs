use modsec::{
    Action, ActionContext, ActionError, CustomTransformation, CustomVariableValue, Engine,
    EngineConfig, Observer, Operator, OperatorError, Outcome, PhaseEvent, Request, RuleEvent,
    TransformationError, Variable,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
// A host-owned byte collection exposed as a rule variable.
#[derive(Debug)]
struct FruitCollection;
impl Variable for FruitCollection {
    fn resolve(&self, selector: &[u8]) -> Option<Vec<Vec<u8>>> {
        (selector == b"FRUIT").then(|| vec![b"plum".to_vec()])
    }
}
#[derive(Debug)]
struct Prefix;
impl CustomTransformation for Prefix {
    fn transform(&self, bytes: &[u8]) -> Result<Vec<u8>, TransformationError> {
        Ok([b"fruit:".as_slice(), bytes].concat())
    }
}
#[derive(Debug)]
struct ByteEqual;
impl Operator for ByteEqual {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}
#[derive(Debug)]
struct Mark(&'static str);
impl Action for Mark {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.add_label(self.0);
        Ok(())
    }
}
#[derive(Clone, Debug, Default)]
struct Events(Arc<Mutex<Vec<String>>>);
impl Observer for Events {
    fn on_phase(&self, event: PhaseEvent) {
        self.0
            .lock()
            .unwrap()
            .push(format!("phase:{}:{:?}", event.phase, event.boundary));
    }
    fn on_rule(&self, event: RuleEvent) {
        self.0
            .lock()
            .unwrap()
            .push(format!("rule:{}:{}", event.rule_id, event.matched));
    }
}

fn configured() -> (modsec::RuleSet, Events) {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", FruitCollection)
        .unwrap();
    config
        .transformations_mut()
        .register("prefix", Prefix)
        .unwrap();
    config
        .operators_mut()
        .register("byteeq", ByteEqual)
        .unwrap();
    config
        .actions_mut()
        .register("first", Mark("first"))
        .unwrap();
    config
        .actions_mut()
        .register("second", Mark("second"))
        .unwrap();
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule FRUIT \"@byteeq pear\" \"id:9980,phase:1,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq fruit:GET\" \"id:9982,phase:1,pass,nolog,t:prefix\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:9981,phase:1,first,second,deny,status:429\"\n",
    );
    let events = Events::default();
    let rules = Engine
        .load_with_config(source, &config)
        .unwrap()
        .with_phase_observer(events.clone());
    (rules, events)
}

#[test]
fn all_extensions_compose_across_borrowed_scoped_thread_reuse_and_ruleset_replacement() {
    let (old, events) = configured();
    let (replacement, _) = configured();
    let old = Arc::new(old);
    let replacement = Arc::new(replacement);
    // These stack-owned buffers deliberately do not have `'static` lifetime:
    // workers borrow them from the enclosing scoped-thread call.
    let hit_method = *b"GET";
    let miss_method = *b"other";
    let uri = *b"/";
    std::thread::scope(|scope| {
        for _ in 0..2 {
            let rules = Arc::clone(&old);
            let hit_method = &hit_method;
            let miss_method = &miss_method;
            let uri = &uri;
            scope.spawn(move || {
                let mut hit = rules.transaction(Request::with_uri(hit_method, uri));
                assert_eq!(
                    hit.process_request_headers().unwrap(),
                    Outcome::Deny {
                        status: 429,
                        rule_id: 9981
                    }
                );
                assert_eq!(hit.labels(), ["first", "second"]);
                let mut miss = rules.transaction(Request::with_uri(miss_method, uri));
                assert_eq!(miss.process_request_headers().unwrap(), Outcome::Continue);
                assert!(miss.labels().is_empty());
            });
        }
    });
    // Misses are observed during the concurrent phase; assert before clearing
    // its log. Per-transaction event order is tested below in isolation, without
    // assuming callbacks from separate workers are adjacent.
    assert!(
        events
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|e| e == "rule:9982:false")
    );
    // Replacement does not mutate the immutable ruleset already in use.
    events.0.lock().unwrap().clear();
    let mut old_tx = old.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        old_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 9981
        }
    );
    let mut new_tx = replacement.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        new_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 9981
        }
    );
    let observed = events.0.lock().unwrap();
    assert!(observed.iter().any(|e| e == "rule:9981:true"));
    assert!(
        observed
            .windows(2)
            .any(|w| w == ["rule:9982:true", "rule:9981:true"])
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule FRUIT \"@streq pear\" \"id:9982,phase:1,pass\"")
            .is_err()
    );
}

#[test]
fn registered_target_match_is_retained_for_macro_expansion_and_is_transaction_local() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", FruitCollection)
        .unwrap();
    let rules = Engine.load_with_config(concat!(
        "SecRuleEngine On\n",
        "SecRule FRUIT \"@streq plum\" \"id:9985,phase:1,pass,log,msg:'fruit selected',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n",
    ), &config).unwrap();

    let mut selected = rules.transaction(Request::new("GET"));
    assert_eq!(
        selected.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(selected.messages().len(), 1);
    assert_eq!(
        selected.messages()[0].message.as_deref(),
        Some("fruit selected")
    );
    assert_eq!(
        selected.messages()[0].logdata.as_deref(),
        Some("FRUIT=plum")
    );

    let mut second = rules.transaction(Request::new("GET"));
    assert!(second.messages().is_empty());
    assert_eq!(
        second.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(second.messages().len(), 1);
    assert_eq!(
        second.messages()[0].message.as_deref(),
        Some("fruit selected")
    );
    assert_eq!(
        second.messages()[0].logdata.as_deref(),
        Some("FRUIT=plum")
    );
    let negative = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT \"@streq pear\" \"id:9986,phase:1,pass,log,msg:'not selected'\"\n",
        &config,
    ).unwrap();
    let mut not_selected = negative.transaction(Request::new("GET"));
    assert_eq!(
        not_selected.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(not_selected.messages().is_empty());
}

#[test]
fn loaded_custom_collection_rule_accepts_named_exclusion() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", FruitCollection)
        .unwrap();
    let loaded = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:second \"@streq pear\" \"id:9983,phase:1,pass,nolog\"\n",
        &config,
    );
    assert!(loaded.is_ok(), "{loaded:?}");
}

#[test]
fn custom_exclusion_rejects_unknown_provider_and_unsupported_mixing() {
    let engine = Engine;
    let unknown = engine.load(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:second \"@streq pear\" \"id:9987,phase:1,pass,nolog\"\n",
    );
    assert!(
        unknown.is_err(),
        "unknown provider must not be treated as absent"
    );

    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", FruitCollection)
        .unwrap();
    for target in [
        "FRUIT|!FRUIT:second|REQUEST_METHOD",
        "FRUIT|!UNKNOWN:second",
        "FRUIT|!FRUIT:second|!FRUIT:first|REQUEST_METHOD",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"@streq pear\" \"id:9988,phase:1,pass,nolog\"\n"
        );
        assert!(
            engine.load_with_config(&source, &config).is_err(),
            "unsupported custom exclusion combination unexpectedly loaded: {target}"
        );
    }
}

#[test]
fn every_custom_exclusion_must_name_a_member_in_any_position() {
    use modsec::LoadErrorKind;

    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", FruitCollection)
        .unwrap();
    let engine = Engine;
    for target in [
        "FRUIT|!FRUIT:fig|!FRUIT",
        "!FRUIT|!FRUIT:fig|FRUIT",
        "FRUIT|!FRUIT|!FRUIT:fig",
        "FRUIT|!FRUIT:fig|!FRUIT|!FRUIT:plum",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"@streq pear\" \"id:9986,phase:1,pass,nolog\"\n"
        );
        let error = engine.load_with_config(&source, &config).unwrap_err();
        assert_eq!(error.kind(), LoadErrorKind::Unsupported, "{target}");
    }
    for target in [
        "FRUIT|!FRUIT:fig|!FRUIT:fig",
        "!FRUIT:fig|FRUIT",
        "FRUIT|!FRUIT:missing",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule {target} \"@streq pear\" \"id:9986,phase:1,pass,nolog\"\n"
        );
        assert!(
            engine.load_with_config(&source, &config).is_ok(),
            "{target}"
        );
    }
}

#[derive(Debug)]
struct KeyedSelectorFruit;
impl Variable for KeyedSelectorFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        match selector {
            b"ORCHARD" => Some(vec![
                fruit_value(Some(b"apricot"), b"pear"),
                fruit_value(Some(b"guava"), b"plum"),
            ]),
            // Deliberately make a named selector independently selectable.
            b"ORCHARD:apricot" => Some(vec![fruit_value(Some(b"apricot"), b"pear")]),
            _ => None,
        }
    }
}

#[test]
fn custom_exclusion_does_not_reselect_excluded_member_as_positive() {
    let seen = Arc::new(Mutex::new(Vec::<Vec<u8>>::new()));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("ORCHARD", KeyedSelectorFruit)
        .unwrap();
    config
        .operators_mut()
        .register("capture", CaptureInputs(Arc::clone(&seen)))
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule ORCHARD|!ORCHARD:apricot \"@capture\" \"id:9986,phase:1,pass,nolog\"\n",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        *seen.lock().unwrap(),
        vec![b"plum".to_vec()],
        "the keyed apricot slot must not reintroduce an excluded value"
    );
}

#[test]
fn multiple_custom_named_exclusions_remove_all_matching_keys_and_keep_repeats() {
    let values = vec![
        fruit_value(Some(b"First"), b"pear"),
        fruit_value(Some(b"keep"), b"pear"),
        fruit_value(Some(b"keep"), b"pear"),
        fruit_value(Some(b"second"), b"plum"),
        fruit_value(None, b"pear"),
    ];
    let seen = Arc::new(Mutex::new(Vec::<Vec<u8>>::new()));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", CountedFruit(Arc::new(AtomicUsize::new(0)), values))
        .unwrap();
    config
        .operators_mut()
        .register("capture", CaptureInputs(Arc::clone(&seen)))
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:first|!FRUIT:SECOND|!FRUIT:first|!FRUIT:missing \"@capture\" \"id:9989,phase:1,pass,nolog\"\n",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        *seen.lock().unwrap(),
        vec![b"pear".to_vec(), b"pear".to_vec(), b"pear".to_vec()]
    );
}

#[derive(Debug)]
struct NamedFruit;
impl Variable for NamedFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        (selector == b"FRUIT").then(|| {
            vec![
                CustomVariableValue {
                    key: Some(b"first".to_vec()),
                    value: b"pear".to_vec(),
                },
                CustomVariableValue {
                    key: Some(b"second".to_vec()),
                    value: b"plum".to_vec(),
                },
            ]
        })
    }
}

#[test]
fn named_custom_exclusion_filters_loaded_provider_values() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", NamedFruit)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:second \"@streq plum\" \"id:9984,phase:1,deny,status:403,nolog\"\n",
        &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
}

#[derive(Debug)]
struct RequestFruit;
impl Variable for RequestFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, _: &[u8]) -> Option<Vec<CustomVariableValue>> {
        None
    }
    fn resolve_values_with_request(
        &self,
        selector: &[u8],
        request: &Request<'_>,
    ) -> Option<Vec<CustomVariableValue>> {
        (selector == b"FRUIT").then(|| {
            vec![CustomVariableValue {
                key: Some(b"member".to_vec()),
                value: if request.uri() == b"/deny" {
                    b"pear".to_vec()
                } else {
                    b"plum".to_vec()
                },
            }]
        })
    }
}

#[test]
fn custom_named_exclusion_ruleset_reuse_keeps_transactions_isolated() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", RequestFruit)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:other \"@streq pear\" \"id:9991,phase:1,deny,status:403,nolog\"\n",
        &config,
    ).unwrap();
    let mut denied = rules.transaction(Request::with_uri(b"GET", b"/deny"));
    assert_eq!(
        denied.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9991
        }
    );
    let mut allowed = rules.transaction(Request::with_uri(b"GET", b"/allow"));
    assert_eq!(
        allowed.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut denied_again = rules.transaction(Request::with_uri(b"GET", b"/deny"));
    assert_eq!(
        denied_again.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9991
        }
    );
}

#[derive(Debug)]
struct CountedFruit(Arc<AtomicUsize>, Vec<CustomVariableValue>);
impl Variable for CountedFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, selector: &[u8]) -> Option<Vec<CustomVariableValue>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        (selector == b"FRUIT").then(|| self.1.clone())
    }
}

fn custom_named_rule(
    values: Vec<CustomVariableValue>,
    target: &str,
    op: &str,
) -> (modsec::RuleSet, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", CountedFruit(Arc::clone(&calls), values))
        .unwrap();
    let source = format!(
        "SecRuleEngine On\nSecRule {target} \"{op}\" \"id:9985,phase:1,deny,status:403,nolog\"\n"
    );
    (Engine.load_with_config(&source, &config).unwrap(), calls)
}

fn fruit_value(key: Option<&[u8]>, value: &[u8]) -> CustomVariableValue {
    CustomVariableValue {
        key: key.map(<[u8]>::to_vec),
        value: value.to_vec(),
    }
}

#[test]
fn custom_named_exclusion_preserves_duplicate_and_binary_members_and_boundaries() {
    let values = vec![
        fruit_value(Some(b"keep"), b"pear"),
        fruit_value(Some(b"keep"), b"pear"),
        fruit_value(Some(b"binary"), b"x\xff"),
        fruit_value(Some(b"drop"), b"pear"),
    ];
    let seen = Arc::new(Mutex::new(Vec::<Vec<u8>>::new()));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", CountedFruit(Arc::new(AtomicUsize::new(0)), values))
        .unwrap();
    config
        .operators_mut()
        .register("capture", CaptureInputs(Arc::clone(&seen)))
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:drop \"@capture\" \"id:9985,phase:1,pass,nolog\"\n", &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        *seen.lock().unwrap(),
        vec![b"pear".to_vec(), b"pear".to_vec(), b"x\xff".to_vec()]
    );

    let (all_removed, _) = custom_named_rule(
        vec![fruit_value(Some(b"drop"), b"pear")],
        "FRUIT|!FRUIT:drop",
        "@streq pear",
    );
    let mut tx = all_removed.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let (nothing_removed, _) = custom_named_rule(
        vec![fruit_value(Some(b"keep"), b"pear")],
        "FRUIT|!FRUIT:missing",
        "@streq pear",
    );
    let mut tx = nothing_removed.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 9985
        }
    );
}

#[derive(Debug)]
struct CaptureInputs(Arc<Mutex<Vec<Vec<u8>>>>);
impl Operator for CaptureInputs {
    fn evaluate(&self, value: &[u8], _: &[u8]) -> Result<bool, OperatorError> {
        self.0.lock().unwrap().push(value.to_vec());
        Ok(false)
    }
}

#[derive(Debug)]
struct BrokenFruit;
#[derive(Debug)]
struct ProviderFailure;
impl std::fmt::Display for ProviderFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("provider failed")
    }
}
impl std::error::Error for ProviderFailure {}
impl Variable for BrokenFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn resolve_values(&self, _: &[u8]) -> Option<Vec<CustomVariableValue>> {
        Some(vec![])
    }
    fn try_resolve_values_with_request(
        &self,
        _: &[u8],
        _: &Request<'_>,
    ) -> Result<Option<Vec<CustomVariableValue>>, modsec::VariableError> {
        Err(modsec::VariableError::new(ProviderFailure))
    }
}

#[test]
fn custom_provider_failure_remains_an_error_after_named_exclusion_loads() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", BrokenFruit)
        .unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule FRUIT|!FRUIT:drop \"@streq pear\" \"id:9986,phase:1,pass,nolog\"\n", &config,
    ).unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::Variable(_))
    ));
}

#[test]
fn configured_receipt_loaders_preserve_extensions_and_errors() {
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("FRUIT", FruitCollection)
        .unwrap();
    config
        .transformations_mut()
        .register("prefix", Prefix)
        .unwrap();
    config
        .operators_mut()
        .register("byteeq", ByteEqual)
        .unwrap();
    config
        .actions_mut()
        .register("mark", Mark("fruit"))
        .unwrap();
    let rule = concat!(
        "SecRuleEngine On\n",
        "SecRule FRUIT \"@byteeq pear\" \"id:99101,phase:1,pass,nolog\"\n",
        "SecRule REQUEST_METHOD \"@streq fruit:GET\" \"id:99102,phase:1,pass,nolog,t:prefix\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:99103,phase:1,mark,deny,status:429\"\n"
    );
    let dir =
        std::env::temp_dir().join(format!("modsec-configured-receipt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rules.conf");
    std::fs::write(&path, rule).unwrap();
    let (file_rules, reads) = Engine
        .load_file_with_config_and_receipt(&path, &config)
        .unwrap();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].bytes, rule.as_bytes());
    let mut tx = file_rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 429,
            rule_id: 99103
        }
    );
    assert_eq!(tx.labels(), ["fruit"]);
    // An unconfigured read-receipt entry point has the same strict unknown-name behavior.
    assert!(Engine.load_file_with_receipt(&path).is_err());
    let missing = dir.join("missing.conf");
    assert!(
        Engine
            .load_file_with_config_and_receipt(&missing, &config)
            .is_err()
    );
    let first_dir = dir.join("first");
    let second_dir = dir.join("second");
    std::fs::create_dir_all(&first_dir).unwrap();
    std::fs::create_dir_all(&second_dir).unwrap();
    let first_labels = first_dir.join("labels.txt");
    let second_labels = second_dir.join("labels.txt");
    std::fs::write(&first_labels, b"pear\n").unwrap();
    std::fs::write(&second_labels, b"plum\n").unwrap();
    let units = [
        modsec::ConfigSource::new(
            first_dir.join("first.conf"),
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@pmFromFile labels.txt\" \"id:99104,phase:1,pass,nolog\"\n",
        ),
        modsec::ConfigSource::new(
            second_dir.join("second.conf"),
            "SecRule FRUIT \"@byteeq pear\" \"id:99108,phase:1,pass,nolog\"\nSecRule REQUEST_METHOD \"@pmFromFile labels.txt\" \"id:99105,phase:1,deny\"\n",
        ),
    ];
    let (source_rules, phrase_receipts) = Engine
        .load_sources_with_config_and_phrase_receipts(&units, &config)
        .unwrap();
    assert_eq!(phrase_receipts.len(), 2);
    assert_eq!(phrase_receipts[0].path(), first_labels);
    assert_eq!(phrase_receipts[0].contents(), b"pear\n");
    assert_eq!(phrase_receipts[1].path(), second_labels);
    assert_eq!(phrase_receipts[1].contents(), b"plum\n");
    let mut source_tx = source_rules.transaction(Request::new("plum"));
    assert_eq!(
        source_tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 99105
        }
    );
    assert!(Engine.load_sources_with_phrase_receipts(&units).is_err());
    let bad = [
        modsec::ConfigSource::new(
            first_dir.join("good-first.conf"),
            "SecRule REQUEST_METHOD \"@pmFromFile labels.txt\" \"id:99106,phase:1,deny\"\n",
        ),
        modsec::ConfigSource::new(
            second_dir.join("bad.conf"),
            "SecRule REQUEST_METHOD \"@pmFromFile absent.txt\" \"id:99107,phase:1,deny\"\n",
        ),
    ];
    assert!(
        Engine
            .load_sources_with_config_and_phrase_receipts(&bad, &config)
            .is_err()
    );
    std::fs::remove_dir_all(dir).unwrap();
}
