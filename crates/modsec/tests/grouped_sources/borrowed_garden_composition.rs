//! Pure Rust composition over ordinary, caller-owned garden text.
use modsec::{
    Action, ActionContext, ActionError, CustomTransformation, CustomVariableValueRef, Engine,
    EngineConfig, ExtensionContext, Header, Observer, Operator, OperatorError, Outcome,
    PhaseBoundary, PhaseEvent, Request, TransformationError, Variable, VariableError,
};
use std::{
    borrow::Cow,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Debug)]
struct Garden;
impl Variable for Garden {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_borrowed_values_with_context<'a>(
        &self,
        selector: &[u8],
        request: &'a Request<'_>,
        _: &ExtensionContext,
    ) -> Result<Option<Vec<CustomVariableValueRef<'a>>>, VariableError> {
        Ok((selector == b"GARDEN").then(|| {
            request
                .headers()
                .iter()
                .filter(|h| h.name == b"x-garden")
                .map(|h| CustomVariableValueRef {
                    key: None,
                    value: Cow::Borrowed(h.value),
                })
                .collect()
        }))
    }
}
#[derive(Debug)]
struct Prefix;
impl CustomTransformation for Prefix {
    fn transform(&self, value: &[u8]) -> Result<Vec<u8>, TransformationError> {
        if value.is_empty() {
            return Err(TransformationError("empty garden field".into()));
        }
        Ok([b"garden:".as_slice(), value].concat())
    }
}
#[derive(Debug)]
struct Equal;
impl Operator for Equal {
    fn evaluate(&self, value: &[u8], parameter: &[u8]) -> Result<bool, OperatorError> {
        Ok(value == parameter)
    }
}
#[derive(Debug)]
struct Mark(Arc<AtomicUsize>);
impl Action for Mark {
    fn execute(&self, context: &mut ActionContext<'_>) -> Result<(), ActionError> {
        self.0.fetch_add(1, Ordering::Relaxed);
        context.add_label("garden matched");
        Ok(())
    }
}
#[derive(Debug, Default, Clone)]
struct Phases(Arc<Mutex<Vec<(u8, PhaseBoundary)>>>);
impl Observer for Phases {
    fn on_phase(&self, event: PhaseEvent) {
        self.0.lock().unwrap().push((event.phase, event.boundary));
    }
}
fn configured(flower: &str, count: &Arc<AtomicUsize>) -> (modsec::RuleSet, Phases) {
    let mut config = EngineConfig::new();
    config.variables_mut().register("GARDEN", Garden).unwrap();
    config
        .transformations_mut()
        .register("gardenprefix", Prefix)
        .unwrap();
    config
        .operators_mut()
        .register("gardenequal", Equal)
        .unwrap();
    config
        .actions_mut()
        .register("gardenmark", Mark(Arc::clone(count)))
        .unwrap();
    let events = Phases::default();
    let source = format!(
        "SecRuleEngine On\nSecResponseBodyAccess On\nSecRule GARDEN \"@gardenequal garden:{flower}\" \"id:98701,phase:1,pass,nolog,t:gardenprefix,gardenmark,setvar:tx.flower={flower}\"\nSecRule TX:flower \"@streq {flower}\" \"id:98702,phase:4,pass,nolog,gardenmark\"\n"
    );
    (
        Engine
            .load_with_config(&source, &config)
            .unwrap()
            .with_phase_observer(events.clone()),
        events,
    )
}

#[test]
fn borrowed_multivalue_pipeline_survives_replacement_and_thread_transfer() {
    let count = Arc::new(AtomicUsize::new(0));
    let (old, events) = configured("rose", &count);
    let mut current = Arc::new(old);
    let method = String::from("GET");
    let uri = String::from("/garden");
    let name = String::from("x-garden");
    let first = String::from("fern");
    let second = String::from("rose");
    let request_body = String::from("water");
    let response_body = String::from("bloom");
    let response_name = String::from("x-season");
    let response_value = String::from("spring");
    let headers = [
        Header {
            name: name.as_bytes(),
            value: first.as_bytes(),
        },
        Header {
            name: name.as_bytes(),
            value: second.as_bytes(),
        },
    ];
    let response_headers = [Header {
        name: response_name.as_bytes(),
        value: response_value.as_bytes(),
    }];
    let request = Request::with_uri(method.as_bytes(), uri.as_bytes())
        .with_headers(&headers)
        .with_request_body(request_body.as_bytes())
        .with_response_headers(&response_headers)
        .with_response_body(response_body.as_bytes());
    let retained = Arc::clone(&current);
    let mut old_tx = retained.transaction(request);
    assert_eq!(old_tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(old_tx.labels(), ["garden matched"]);
    assert_eq!(old_tx.tx_get("flower").unwrap(), Some(b"rose".as_slice()));
    // The first value missed: matching the second proves multi-value traversal
    // through BOTH the custom transformation and operator.
    let (replacement, new_events) = configured("lily", &count);
    current = Arc::new(replacement);
    let mut fresh = current.transaction(request);
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert!(fresh.labels().is_empty());
    assert_eq!(fresh.tx_get("flower").unwrap(), None);
    let request_body = &request_body;
    let response_body = &response_body;
    let headers = &headers;
    let response_headers = &response_headers;
    let lily = String::from("lily");
    let lily_headers = [Header {
        name: name.as_bytes(),
        value: lily.as_bytes(),
    }];
    std::thread::scope(|scope| {
        let shared = &current;
        let lily_headers = &lily_headers;
        let new_worker = scope.spawn(move || {
            let mut tx = shared.transaction(Request::new("GET").with_headers(lily_headers));
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.tx_get("flower").unwrap(), Some(b"lily".as_slice()));
            assert_eq!(tx.labels(), ["garden matched"]);
        });
        scope
            .spawn(move || {
                assert!(std::ptr::eq(
                    old_tx.request_headers().as_ptr(),
                    headers.as_ptr()
                ));
                assert!(std::ptr::eq(
                    old_tx.request_body().unwrap().as_ptr(),
                    request_body.as_ptr()
                ));
                assert!(std::ptr::eq(
                    old_tx.response_headers().unwrap().as_ptr(),
                    response_headers.as_ptr()
                ));
                assert!(std::ptr::eq(
                    old_tx.response_body().unwrap().as_ptr(),
                    response_body.as_ptr()
                ));
                assert_eq!(old_tx.process_request_body().unwrap(), Outcome::Continue);
                assert_eq!(
                    old_tx.process_response_headers().unwrap(),
                    Outcome::Continue
                );
                assert_eq!(old_tx.process_response_body().unwrap(), Outcome::Continue);
                assert_eq!(old_tx.process_logging().unwrap(), Outcome::Continue);
                assert_eq!(old_tx.labels(), ["garden matched", "garden matched"]);
                assert_eq!(old_tx.tx_get("flower").unwrap(), Some(b"rose".as_slice()));
            })
            .join()
            .unwrap();
        new_worker.join().unwrap();
    });
    assert_eq!(fresh.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_response_body().unwrap(), Outcome::Continue);
    assert_eq!(fresh.process_logging().unwrap(), Outcome::Continue);
    assert!(fresh.labels().is_empty());
    assert_eq!(count.load(Ordering::Relaxed), 3);
    let expected: Vec<_> = (1..=5)
        .flat_map(|phase| {
            [
                (phase, PhaseBoundary::Started),
                (phase, PhaseBoundary::Finished),
            ]
        })
        .collect();
    assert_eq!(*events.0.lock().unwrap(), expected);
    assert_eq!(
        new_events.0.lock().unwrap().first(),
        Some(&(1, PhaseBoundary::Started))
    );
}

#[test]
fn empty_collection_and_typed_transform_error_do_not_leak_to_next_transaction() {
    let count = Arc::new(AtomicUsize::new(0));
    let (rules, _) = configured("rose", &count);
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.process_request_headers().unwrap(), Outcome::Continue);
    assert!(absent.labels().is_empty());
    let empty = String::new();
    let headers = [Header {
        name: b"x-garden",
        value: empty.as_bytes(),
    }];
    let mut failed = rules.transaction(Request::new("GET").with_headers(&headers));
    assert!(matches!(
        failed.process_request_headers(),
        Err(modsec::TransactionError::Transformation(_))
    ));
    assert!(failed.labels().is_empty());
    assert_eq!(failed.tx_get("flower").unwrap(), None);
    assert_eq!(count.load(Ordering::Relaxed), 0);
    let flower = String::from("rose");
    let headers = [Header {
        name: b"x-garden",
        value: flower.as_bytes(),
    }];
    let mut next = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(next.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(next.labels(), ["garden matched"]);
    assert_eq!(count.load(Ordering::Relaxed), 1);
}
