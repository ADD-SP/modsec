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
    let mut actions = ActionRegistry::new();
    actions
        .register("mark", Label("ok", Arc::new(AtomicUsize::new(0))))
        .unwrap();
    let expected = [
        ("mark:pear", modsec::LoadErrorKind::Unsupported),
        ("mark:", modsec::LoadErrorKind::Syntax),
        ("mark:%{TX.foo}", modsec::LoadErrorKind::Unsupported),
    ];
    for (action, kind) in expected {
        let rule = format!("SecRuleEngine On\nSecAction \"id:8870,phase:1,pass,{action}\"\n");
        let error = Engine.load_with_actions(&rule, &actions).unwrap_err();
        assert_eq!(error.kind(), kind, "{action}: {error}");
    }

    let opted_in = ActionRegistry::new();
    let mut opted_in = opted_in;
    opted_in.register("fruit_label", FruitLabel).unwrap();
    let valid = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecAction \"id:8871,phase:1,pass,fruit_label:pear\"\n",
            &opted_in,
        )
        .unwrap();
    let mut tx = valid.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.labels(), &["pear"]);

    let bare = Engine
        .load_with_actions(
            "SecRuleEngine On\nSecAction \"id:8872,phase:1,pass,mark\"\n",
            &actions,
        )
        .unwrap();
    let mut tx = bare.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.labels(), &["ok"]);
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
