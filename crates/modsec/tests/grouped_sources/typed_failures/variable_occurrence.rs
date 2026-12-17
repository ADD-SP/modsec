use modsec::{
    CustomVariableValueRef, Engine, EngineConfig, ExtensionContext, ExtensionFailureKind,
    ExtensionFailureObservation, Observer, Outcome, PhaseEvent, Request, TransactionError,
    Variable, VariableError,
};
use std::borrow::Cow;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Debug)]
struct FruitFailure;
impl std::fmt::Display for FruitFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("fruit unavailable")
    }
}
impl std::error::Error for FruitFailure {}

#[derive(Debug)]
struct Fruit(Arc<AtomicUsize>);
impl Variable for Fruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_borrowed_values_with_context<'a>(
        &self,
        selector: &[u8],
        request: &'a Request<'_>,
        _: &ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValueRef<'a>>>, VariableError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        if request.method() == b"peach"
            || (request.method() == b"plum" && selector.ends_with(b":plum"))
        {
            return Err(VariableError::new(FruitFailure));
        }
        if request.method() == b"apricot" {
            return Ok(Some(vec![]));
        }
        if request.method() == b"apple" {
            return Ok(None);
        }
        Ok(Some(vec![CustomVariableValueRef {
            key: None,
            value: Cow::Borrowed(b"pear"),
        }]))
    }
}
type FailureOccurrence = (u64, u8, u64, Vec<u8>);

#[derive(Debug, Default, Clone)]
struct Seen(Arc<Mutex<Vec<FailureOccurrence>>>);
impl Observer for Seen {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_extension_failure(&self, e: ExtensionFailureObservation<'_>) {
        assert_eq!(e.kind, ExtensionFailureKind::Variable);
        let TransactionError::Variable(error) = e.error else {
            panic!("wrong category")
        };
        assert!(
            std::error::Error::source(error)
                .unwrap()
                .is::<FruitFailure>()
        );
        self.0
            .lock()
            .unwrap()
            .push((e.transaction_id, e.phase, e.rule_id, e.selector.to_vec()));
    }
}

#[test]
fn actual_occurrence_failure_success_miss_and_fresh_lifecycle() {
    for target in ["FRUIT:plum", "&FRUIT:plum"] {
        let calls = Arc::new(AtomicUsize::new(0));
        let mut config = EngineConfig::new();
        config
            .variables_mut()
            .register("fruit", Fruit(calls.clone()))
            .unwrap();
        let seen = Seen::default();
        let operator = if target.starts_with('&') {
            "@eq 1"
        } else {
            "@streq pear"
        };
        let rules = Engine.load_with_config(&format!(
            "SecRuleEngine On\nSecRule FRUIT:pear \"@streq pear\" \"id:7001,phase:1,pass\"\nSecRule {target} \"{operator}\" \"id:7002,phase:1,pass\""
        ), &config).unwrap().with_phase_observer(seen.clone());
        let method = String::from("plum"); // Borrowed local input, not static.
        let mut tx = rules.transaction(Request::new(&method));
        let error = tx.process_request_headers().unwrap_err();
        let TransactionError::Variable(error) = error else {
            panic!("wrong category")
        };
        assert!(
            std::error::Error::source(&error)
                .unwrap()
                .is::<FruitFailure>()
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2); // No diagnostic rerun.
        let first = seen.0.lock().unwrap().clone();
        assert_eq!(first.len(), 1);
        assert_eq!(
            (first[0].1, first[0].2, first[0].3.as_slice()),
            (1, 7002, b"FRUIT:plum".as_slice())
        );
        assert!(tx.process_request_headers().is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(seen.0.lock().unwrap().len(), 1);
        for method in ["pear", "apple", "apricot"] {
            let mut fresh = rules.transaction(Request::new(method));
            assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
        }
        assert_eq!(seen.0.lock().unwrap().len(), 1);
        let mut fresh = rules.transaction(Request::new("plum"));
        assert!(fresh.process_request_headers().is_err());
        let events = seen.0.lock().unwrap();
        assert_eq!(events.len(), 2);
        assert_ne!(events[0].0, events[1].0);
        drop(events);
        let mut changed = rules.transaction(Request::new("peach"));
        assert!(changed.process_request_headers().is_err());
        let events = seen.0.lock().unwrap();
        assert_eq!(events.len(), 3);
        assert_eq!(
            (events[2].1, events[2].2, events[2].3.as_slice()),
            (1, 7001, b"FRUIT:pear".as_slice())
        );
    }
}

#[derive(Debug)]
struct Panics;
impl Observer for Panics {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_extension_failure(&self, _: ExtensionFailureObservation<'_>) {
        panic!("fruit diagnostic callback");
    }
}

#[test]
fn diagnostic_callback_panic_preserves_original_typed_error() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut config = EngineConfig::new();
    config
        .variables_mut()
        .register("fruit", Fruit(calls.clone()))
        .unwrap();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecRule FRUIT:plum \"@streq pear\" \"id:7101,phase:1,pass\"",
            &config,
        )
        .unwrap()
        .with_phase_observer(Panics);
    let mut tx = rules.transaction(Request::new("plum"));
    let TransactionError::Variable(error) = tx.process_request_headers().unwrap_err() else {
        panic!("wrong category")
    };
    assert!(
        std::error::Error::source(&error)
            .unwrap()
            .is::<FruitFailure>()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
