use modsec::{Action, ActionContext, ActionError, ActionRegistry, Engine, Request};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[derive(Debug)]
struct Label(&'static str, Arc<AtomicUsize>);
impl Action for Label {
    fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        c.add_label(self.0);
        Ok(())
    }
}
fn registry(name: &'static str, calls: Arc<AtomicUsize>) -> ActionRegistry {
    let mut r = ActionRegistry::new();
    r.register("mark", Label(name, calls)).unwrap();
    r
}
#[test]
fn custom_action_runs_only_for_matched_rule_and_is_transaction_local() {
    let calls = Arc::new(AtomicUsize::new(0));
    let actions = registry("pear", calls.clone());
    let rules=Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8801,phase:1,pass,mark\"\n",&actions).unwrap();
    let mut no = rules.transaction(Request::new("GET"));
    no.process_request_headers().unwrap();
    assert!(no.labels().is_empty());
    let mut yes = rules.transaction(Request::new("POST"));
    yes.process_request_headers().unwrap();
    assert_eq!(yes.labels(), &["pear"]);
    let mut another = rules.transaction(Request::new("GET"));
    another.process_request_headers().unwrap();
    assert!(another.labels().is_empty());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
#[test]
fn custom_action_observes_short_circuit_and_chained_match() {
    let calls = Arc::new(AtomicUsize::new(0));
    let actions = registry("matched", calls.clone());
    let rules=Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8810,phase:1,deny,status:403\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8811,phase:1,pass,mark\"\n",&actions).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert!(tx.labels().is_empty());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let chained=Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8812,phase:1,chain,pass\"\nSecRule REQUEST_METHOD \"@streq GET\" \"t:none,mark\"\n",&actions).unwrap();
    let mut tx = chained.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert!(tx.labels().is_empty());
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    let fully_matched = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8813,phase:1,chain,pass\"\nSecRule REQUEST_METHOD \"@streq POST\" \"t:none,mark\"\n",
            &actions,
        )
        .unwrap();
    let mut tx = fully_matched.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.labels(), &["matched"]);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
#[derive(Debug)]
struct Fail;
impl Action for Fail {
    fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
        Err(ActionError("synthetic failure".into()))
    }
}
#[test]
fn action_failure_is_typed_and_stops_action_chain() {
    let mut a = ActionRegistry::new();
    a.register("fail", Fail).unwrap();
    let rules=Engine.load_with_actions("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8820,phase:1,pass,fail\"\n",&a).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    let err = tx.process_request_headers().unwrap_err();
    assert!(matches!(err,modsec::TransactionError::Action(ref e) if e.0=="synthetic failure"));
}

#[test]
fn action_error_keeps_prior_messages_but_not_failing_or_later_messages() {
    let mut a = ActionRegistry::new();
    a.register("fail", Fail).unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:8840,phase:1,pass,log,msg:'first fruit'\"\n",
                "SecAction \"id:8841,phase:1,pass,log,msg:'failing fruit',fail\"\n",
                "SecAction \"id:8842,phase:1,pass,log,msg:'later fruit'\"\n",
            ),
            &a,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let error = tx.process_request_headers().unwrap_err();
    assert!(matches!(&error, modsec::TransactionError::Action(e) if e.0 == "synthetic failure"));
    assert_eq!(
        std::error::Error::source(&error).unwrap().to_string(),
        "synthetic failure"
    );
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [8840]
    );
    assert_eq!(tx.message_contexts().len(), tx.messages().len());
    assert_eq!(tx.message_contexts()[0].phase, 1);
    assert_eq!(
        tx.message_contexts()[0].decision,
        modsec::RuleMessageDecision::Ordinary
    );
    assert_eq!(tx.message_contexts()[0].status, None);
    assert!(tx.process_request_headers().is_err());
    assert_eq!(
        tx.messages()
            .iter()
            .map(|message| message.rule_id)
            .collect::<Vec<_>>(),
        [8840]
    );
}

#[test]
fn action_error_on_first_rule_and_in_later_phase_keeps_only_committed_prefix() {
    let mut a = ActionRegistry::new();
    a.register("fail", Fail).unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:8850,phase:1,pass,log,msg:'phase one fruit'\"\n",
                "SecAction \"id:8851,phase:2,pass,log,msg:'failure fruit',fail\"\n",
                "SecAction \"id:8852,phase:2,pass,log,msg:'later fruit'\"\n",
            ),
            &a,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [8850]
    );
    let error = tx.process_request_body().unwrap_err();
    assert!(matches!(error, modsec::TransactionError::Action(ref e) if e.0 == "synthetic failure"));
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [8850]
    );

    let first_fails = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:8853,phase:1,pass,log,msg:'failure fruit',fail\"\n",
                "SecAction \"id:8854,phase:1,pass,log,msg:'later fruit'\"\n",
            ),
            &a,
        )
        .unwrap();
    let mut tx = first_fails.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_request_headers(),
        Err(modsec::TransactionError::Action(_))
    ));
    assert!(tx.messages().is_empty());
}

#[test]
fn shared_ruleset_runs_custom_actions_concurrently_without_transaction_leaks() {
    let calls = Arc::new(AtomicUsize::new(0));
    let actions = registry("shared", calls.clone());
    let rules = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8830,phase:1,pass,mark\"\n",
            &actions,
        )
        .unwrap();

    std::thread::scope(|scope| {
        for _ in 0..8 {
            let rules = &rules;
            scope.spawn(move || {
                let mut tx = rules.transaction(Request::new("POST"));
                tx.process_request_headers().unwrap();
                assert_eq!(tx.labels(), &["shared"]);
            });
        }
    });

    assert_eq!(calls.load(Ordering::SeqCst), 8);
}

#[derive(Debug)]
struct FruitLabel;
impl Action for FruitLabel {
    fn execute(&self, c: &mut ActionContext<'_>) -> Result<(), ActionError> {
        c.add_label("legacy");
        Ok(())
    }
    fn supports_arguments(&self) -> bool {
        true
    }
    fn execute_with_argument(
        &self,
        c: &mut ActionContext<'_>,
        argument: &str,
    ) -> Result<(), ActionError> {
        c.add_label(argument);
        Ok(())
    }
}

#[test]
fn literal_arguments_are_per_occurrence_for_secaction_and_matched_secrule() {
    let mut actions = ActionRegistry::new();
    actions.register("fruit_label", FruitLabel).unwrap();
    let rules = Engine.load_with_actions(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:8860,phase:1,pass,fruit_label:pear,fruit_label:'plum'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:8861,phase:1,pass,fruit_label:pear,fruit_label:plum\"\n",
        "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:8862,phase:1,pass,fruit_label\"\n",
    ), &actions).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert_eq!(get.labels(), &["pear", "plum"]);
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert_eq!(post.labels(), &["pear", "plum", "pear", "plum"]);
    let mut patch = rules.transaction(Request::new("PATCH"));
    patch.process_request_headers().unwrap();
    assert_eq!(patch.labels(), &["pear", "plum", "legacy"]);
}

#[test]
fn parameterized_actions_load_through_include_and_share_across_scoped_threads() {
    let mut actions = ActionRegistry::new();
    actions.register("fruit_label", FruitLabel).unwrap();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("modsec-action-{}-{nonce}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let child = dir.join("fruit.conf");
    let parent = dir.join("main.conf");
    std::fs::write(
        &child,
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:8881,phase:1,pass,fruit_label:pear,fruit_label:plum\"\n",
    )
    .unwrap();
    std::fs::write(&parent, "SecRuleEngine On\nInclude fruit.conf\n").unwrap();

    let rules = Engine
        .load_file_with_config(
            &parent,
            &modsec::EngineConfig::default().with_actions(actions),
        )
        .unwrap();
    std::thread::scope(|scope| {
        for _ in 0..6 {
            let rules = &rules;
            scope.spawn(move || {
                for _ in 0..2 {
                    let mut hit = rules.transaction(Request::new("POST"));
                    hit.process_request_headers().unwrap();
                    assert_eq!(hit.labels(), &["pear", "plum"]);
                    let mut miss = rules.transaction(Request::new("GET"));
                    miss.process_request_headers().unwrap();
                    assert!(miss.labels().is_empty());
                }
            });
        }
    });
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn argument_opt_in_and_literal_validation_are_explicit() {
    #[derive(Debug)]
    struct TypedFruit(Arc<std::sync::Mutex<Vec<String>>>, bool);
    impl Action for TypedFruit {
        fn execute(&self, _: &mut ActionContext<'_>) -> Result<(), ActionError> {
            Ok(())
        }
        fn supports_arguments(&self) -> bool {
            self.1
        }
        fn execute_with_argument(
            &self,
            context: &mut ActionContext<'_>,
            argument: &str,
        ) -> Result<(), ActionError> {
            self.0.lock().unwrap().push(argument.to_owned());
            context.add_label("dispatched");
            Ok(())
        }
    }

    let calls = Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions
        .register("fruit", TypedFruit(Arc::clone(&calls), true))
        .unwrap();
    let valid = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:8871,phase:1,pass,fruit:'pear'\"\n",
            ),
            &actions,
        )
        .unwrap();
    let mut tx = valid.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.labels(), &["dispatched"]);
    assert_eq!(
        calls.lock().unwrap().last().map(String::as_str),
        Some("pear")
    );
    assert_eq!(*calls.lock().unwrap(), ["pear"]);

    let percent = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PUT\" \"id:8873,phase:1,pass,fruit:%\"\n",
            &actions,
        )
        .unwrap_err();
    assert_eq!(percent.kind(), modsec::LoadErrorKind::Unsupported);
    assert_eq!(*calls.lock().unwrap(), ["pear"]);

    let empty_quoted = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PATCH\" \"id:8872,phase:1,pass,fruit:''\"\n",
            &actions,
        )
        .unwrap_err();
    assert_eq!(empty_quoted.kind(), modsec::LoadErrorKind::Syntax);
    assert_eq!(*calls.lock().unwrap(), ["pear"]);

    let no_opt_in = Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions
        .register("fruit", TypedFruit(Arc::clone(&no_opt_in), false))
        .unwrap();
    let invalid = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8874,phase:1,pass,fruit:pear\"\n",
            &actions,
        )
        .unwrap_err();
    assert_eq!(invalid.kind(), modsec::LoadErrorKind::Unsupported);
    assert!(no_opt_in.lock().unwrap().is_empty());
}

#[derive(Debug)]
struct StoreFruit;
impl Action for StoreFruit {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.set_extension_values(b"FRUIT", vec![b"pear".to_vec(), b"x\xff".to_vec()]);
        Ok(())
    }
}
#[derive(Debug)]
struct ReadFruit(Arc<std::sync::Mutex<Vec<Vec<u8>>>>);
impl Action for ReadFruit {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.0
            .lock()
            .unwrap()
            .extend_from_slice(context.extension_values(b"FRUIT").unwrap_or_default());
        Ok(())
    }
}
#[test]
fn registered_actions_share_owned_bytes_within_one_transaction_only() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions.register("storefruit", StoreFruit).unwrap();
    actions
        .register("readfruit", ReadFruit(Arc::clone(&seen)))
        .unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:8870,phase:1,pass,storefruit\"\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:8871,phase:2,pass,readfruit\"\n",
            ),
            &actions,
        )
        .unwrap();
    let mut first = rules.transaction(Request::new("POST"));
    first.process_request_headers().unwrap();
    first.process_request_body().unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        vec![b"pear".to_vec(), b"x\xff".to_vec()]
    );
    seen.lock().unwrap().clear();
    let mut second = rules.transaction(Request::new("GET"));
    second.process_request_headers().unwrap();
    second.process_request_body().unwrap();
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn host_reads_committed_extension_values_without_observer() {
    let mut actions = ActionRegistry::new();
    actions.register("write", WriteSequence(2)).unwrap();
    actions.register("writefail", WriteThenFail).unwrap();
    let rules = Engine
        .load_with_actions(
            concat!(
                "SecRuleEngine On\n",
                "SecAction \"id:8895,phase:1,pass,write\"\n",
                "SecAction \"id:8896,phase:2,pass,writefail\"\n",
            ),
            &actions,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.extension_values(b"FRUIT"), None);
    assert_eq!(tx.extension_values(b"fruit"), None);
    tx.process_request_headers().unwrap();
    assert_eq!(tx.extension_values(b"FRUIT"), Some(&[b"plum".to_vec()][..]));
    assert!(matches!(
        tx.process_request_body(),
        Err(modsec::TransactionError::Action(_))
    ));
    // The action's write is committed before its error is surfaced.
    assert_eq!(tx.extension_values(b"FRUIT"), Some(&[b"pear".to_vec()][..]));
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.extension_values(b"FRUIT"), None);
    fresh.process_request_headers().unwrap();
    assert_eq!(
        fresh.extension_values(b"FRUIT"),
        Some(&[b"plum".to_vec()][..])
    );
    assert!(fresh.messages().is_empty());
}

#[derive(Debug)]
struct StoreEmptyValues;
impl Action for StoreEmptyValues {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.set_extension_values(b"EMPTY-LIST", vec![]);
        context.set_extension_values(b"EMPTY-VALUE", vec![vec![]]);
        context.set_extension_values(b"\xff", vec![b"binary-key".to_vec()]);
        Ok(())
    }
}

#[test]
fn host_readback_preserves_empty_and_binary_byte_distinctions() {
    let mut actions = ActionRegistry::new();
    actions.register("storeempties", StoreEmptyValues).unwrap();
    let rules = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecAction \"id:8897,phase:1,pass,storeempties\"\n",
            &actions,
        )
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.extension_values(b"MISSING"), None);
    assert_eq!(tx.extension_values(b"EMPTY-LIST"), Some(&[][..]));
    assert_eq!(tx.extension_values(b"EMPTY-VALUE"), Some(&[vec![]][..]));
    assert_eq!(
        tx.extension_values(b"\xff"),
        Some(&[b"binary-key".to_vec()][..])
    );
    assert_eq!(tx.extension_values(b"\\xff"), None);
}

type ExtensionObservedWrite = (u64, u8, u64, Vec<u8>, Vec<Vec<u8>>);
#[derive(Debug, Default)]
struct ExtensionWriteObserver(Arc<std::sync::Mutex<Vec<ExtensionObservedWrite>>>);
impl modsec::Observer for ExtensionWriteObserver {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_extension_values(&self, event: modsec::ExtensionValuesObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.name.to_vec(),
            event.values.to_vec(),
        ));
    }
}

#[derive(Debug)]
struct WriteThenFail;
impl Action for WriteThenFail {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        context.set_extension_values(b"FRUIT", vec![b"pear".to_vec()]);
        Err(ActionError("after write".into()))
    }
}

#[derive(Debug)]
struct WriteSequence(usize);
impl Action for WriteSequence {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        for value in [b"pear".as_slice(), b"plum".as_slice()]
            .into_iter()
            .take(self.0)
        {
            context.set_extension_values(b"FRUIT", vec![value.to_vec()]);
        }
        Ok(())
    }
}

#[test]
fn extension_write_observations_are_borrowed_scoped_and_report_each_commit() {
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let observer = ExtensionWriteObserver(Arc::clone(&events));
    let mut actions = ActionRegistry::new();
    actions.register("write", WriteSequence(2)).unwrap();
    actions.register("writefail", WriteThenFail).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8890,phase:1,pass,write\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8891,phase:2,pass,writefail\"\n",
        &modsec::EngineConfig::default().with_actions(actions),
    ).unwrap().with_phase_observer(observer);
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    assert!(matches!(
        tx.process_request_body(),
        Err(modsec::TransactionError::Action(_))
    ));
    let captured = events.lock().unwrap();
    assert_eq!(captured.len(), 3);
    assert_eq!(captured[0].1..=captured[1].1, 1..=1);
    assert_eq!(captured[2].1, 2);
    assert_eq!(
        (
            captured[0].2,
            captured[0].3.as_slice(),
            captured[0].4[0].as_slice()
        ),
        (8890, b"FRUIT".as_slice(), b"pear".as_slice())
    );
    assert_eq!(captured[1].4[0], b"plum");
    assert_eq!(captured[2].2, 8891);
    assert_eq!(captured[0].0, captured[2].0);
    assert_eq!(captured[0].0, captured[1].0);
}

#[test]
fn extension_observation_skips_unmatched_actions_and_transactions_are_fresh() {
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let observer = ExtensionWriteObserver(Arc::clone(&events));
    let mut actions = ActionRegistry::new();
    actions.register("write", WriteSequence(1)).unwrap();
    let rules = Engine.load_with_config(
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8892,phase:1,pass,write\"\n",
        &modsec::EngineConfig::default().with_actions(actions),
    ).unwrap().with_phase_observer(observer);
    let mut first = rules.transaction(Request::new("POST"));
    first.process_request_headers().unwrap();
    let mut miss = rules.transaction(Request::new("GET"));
    miss.process_request_headers().unwrap();
    let mut last = rules.transaction(Request::new("POST"));
    last.process_request_headers().unwrap();
    let captured = events.lock().unwrap();
    assert_eq!(captured.len(), 2);
    assert_ne!(captured[0].0, captured[1].0);
    assert_eq!(captured[0].4, vec![b"pear".to_vec()]);
}

#[derive(Debug)]
struct PanickingExtensionObserver;
impl modsec::Observer for PanickingExtensionObserver {
    fn on_phase(&self, _: modsec::PhaseEvent) {}

    fn on_extension_values(&self, _: modsec::ExtensionValuesObservation<'_>) {
        panic!("observer panic must be contained");
    }
}

#[test]
fn panicking_extension_observer_does_not_change_action_or_transaction_outcome() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut actions = ActionRegistry::new();
    actions.register("write", WriteSequence(1)).unwrap();
    actions
        .register("read", ReadFruit(Arc::clone(&seen)))
        .unwrap();
    let rules = Engine
        .load_with_config(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:8893,phase:1,pass,write\"\n",
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:8894,phase:2,pass,read\"\n",
            ),
            &modsec::EngineConfig::default().with_actions(actions),
        )
        .unwrap()
        .with_phase_observer(PanickingExtensionObserver);

    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![b"pear".to_vec()]);
}
