use modsec::{Engine, Header, Observer, PhaseCall, PhaseCallObservation, PhaseCallResult, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct TransactionErrors(Arc<Mutex<Vec<modsec::TransactionErrorEvent>>>);
impl Observer for TransactionErrors {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_transaction_error(&self, event: modsec::TransactionErrorEvent) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn response_header_error_event_preserves_error_and_success_is_silent() {
    let mut config = modsec::EngineConfig::new();
    config
        .variables_mut()
        .register("fruit", BrokenFruit)
        .unwrap();
    let observer = TransactionErrors::default();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecRule FRUIT \"@streq apple\" \"id:990,phase:3,pass\"\n",
            &config,
        )
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut failed = rules.transaction(Request::new("GET"));
    let transaction_id = failed.observer_transaction_id();
    let error = failed.process_response_headers().unwrap_err();
    assert!(matches!(error, modsec::TransactionError::Variable(_)));
    assert_eq!(failed.transaction_errors().len(), 1);
    assert_eq!(failed.transaction_errors()[0].phase, 3);
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].phase, 3);
    assert_eq!(events[0].transaction_id, transaction_id);
    assert_eq!(
        events[0].error_kind,
        std::any::type_name::<modsec::TransactionError>()
    );
    assert!(
        events[0]
            .message
            .contains("synthetic fruit provider failure")
    );
    assert_eq!(
        events[0].source.as_deref(),
        Some("synthetic fruit provider failure")
    );
    drop(events);

    let successful_rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut successful = successful_rules.transaction(Request::new("GET"));
    assert_eq!(
        successful.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(observer.0.lock().unwrap().len(), 1);
}

#[test]
fn transaction_error_events_are_retained_in_order_and_isolated_per_transaction() {
    let mut config = modsec::EngineConfig::new();
    config
        .variables_mut()
        .register("fruit", BrokenFruit)
        .unwrap();
    let rules = Engine
        .load_with_config(
            concat!(
                "SecRuleEngine On\n",
                "SecRule FRUIT \"@streq apple\" \"id:988,phase:1,pass\"\n",
                "SecRule FRUIT \"@streq apple\" \"id:987,phase:3,pass\"\n",
                "SecRule FRUIT \"@streq apple\" \"id:986,phase:4,pass\"\n",
                "SecRule FRUIT \"@streq apple\" \"id:985,phase:5,pass\"\n",
            ),
            &config,
        )
        .unwrap();
    let observer = TransactionErrors::default();
    let rules = rules.with_phase_observer(observer.clone());
    let mut failed = rules.transaction(
        Request::new("POST")
            .with_request_body(b"apple")
            .with_response_body(b"apple"),
    );
    assert!(failed.process_request_headers().is_err());
    assert!(failed.process_request_body().is_err());
    assert!(failed.process_response_headers().is_err());
    assert!(failed.process_response_body().is_err());
    assert!(failed.process_logging().is_err());
    let retained = failed.transaction_errors();
    assert_eq!(
        retained.iter().map(|e| e.phase).collect::<Vec<_>>(),
        [2, 3, 5]
    );
    assert!(
        retained
            .iter()
            .all(|e| e.transaction_id == failed.observer_transaction_id())
    );
    let observed = observer.0.lock().unwrap();
    assert_eq!(
        observed.iter().map(|e| e.phase).collect::<Vec<_>>(),
        [2, 3, 5]
    );
    drop(observed);

    let success_rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On")
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut success = success_rules.transaction(
        Request::new("GET")
            .with_request_body(b"apple")
            .with_response_body(b"apple"),
    );
    success.process_request_headers().unwrap();
    success.process_request_body().unwrap();
    success.process_response_headers().unwrap();
    success.process_response_body().unwrap();
    success.process_logging().unwrap();
    assert!(success.transaction_errors().is_empty());
    assert_eq!(failed.transaction_errors().len(), 3);
    assert_eq!(observer.0.lock().unwrap().len(), 3);
}

#[derive(Debug)]
struct PanickingTransactionError;
impl Observer for PanickingTransactionError {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_transaction_error(&self, _: modsec::TransactionErrorEvent) {
        panic!("synthetic transaction-error observer panic");
    }
}

#[test]
fn transaction_error_observer_panic_does_not_replace_phase_error() {
    let mut config = modsec::EngineConfig::new();
    config
        .variables_mut()
        .register("fruit", BrokenFruit)
        .unwrap();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecRule FRUIT \"@streq apple\" \"id:989,phase:3,pass\"\n",
            &config,
        )
        .unwrap()
        .with_phase_observer(PanickingTransactionError);
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.process_response_headers(),
        Err(modsec::TransactionError::Variable(_))
    ));
}

#[derive(Debug, Default, Clone)]
struct RequestCalls(Arc<Mutex<Vec<modsec::RequestPhaseCallObservation>>>);
impl Observer for RequestCalls {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_request_phase_call(&self, event: modsec::RequestPhaseCallObservation) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn request_phase_calls_report_each_invocation_and_preserve_error_classification() {
    let seen = RequestCalls::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:991,phase:1,deny,status:403\"\n").unwrap().with_phase_observer(seen.clone());
    let mut denied = rules.transaction(Request::new("POST"));
    assert!(matches!(
        denied.process_request_headers().unwrap(),
        modsec::Outcome::Deny { status: 403, .. }
    ));
    assert_eq!(
        denied.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let events = seen.0.lock().unwrap();
    assert_eq!(events.len(), 3);
    assert_eq!(
        (events[0].phase, events[0].invocation, events[0].result),
        (1, 1, PhaseCallResult::Deny)
    );
    assert_eq!(
        (events[1].phase, events[1].invocation, events[1].result),
        (1, 2, PhaseCallResult::Continue)
    );
    assert_ne!(events[0].transaction_id, events[2].transaction_id);
}

#[test]
fn request_phase_call_reports_typed_errors_without_replacing_them() {
    let seen = RequestCalls::default();
    let error = Engine
        .load("SecRuleEngine On\nSecAction \"id:992,phase:1,pass,setvar:TX.value=%{UNKNOWN}\"\n")
        .expect_err("native rejects unknown assignment variables while loading");
    assert_eq!(error.line(), 2);
    assert!(seen.0.lock().unwrap().is_empty());
}

#[test]
fn request_body_calls_report_completion_and_no_match_for_borrowed_bytes() {
    let seen = RequestCalls::default();
    let rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_BODY \"@streq apple\" \"id:993,phase:2,pass,log,msg:'apple'\"\n")
        .unwrap()
        .with_phase_observer(seen.clone());
    let fruit = b"apple";
    let mut matching = rules.transaction(Request::new("POST").with_request_body(fruit));
    assert_eq!(
        matching.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        matching.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(matching.messages().len(), 1);
    let mut fresh = rules.transaction(Request::new("POST").with_request_body(b"pear"));
    assert_eq!(
        fresh.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    let events = seen.0.lock().unwrap();
    assert_eq!(events.len(), 3);
    assert_eq!(
        events
            .iter()
            .map(|e| (e.phase, e.invocation, e.result))
            .collect::<Vec<_>>(),
        [
            (2, 1, PhaseCallResult::Continue),
            (2, 2, PhaseCallResult::Continue),
            (2, 1, PhaseCallResult::Continue),
        ]
    );
    assert_ne!(events[0].transaction_id, events[2].transaction_id);
}

#[test]
fn request_body_provider_error_is_visible_and_typed_to_observer() {
    let mut config = modsec::EngineConfig::new();
    config
        .variables_mut()
        .register("fruit", BrokenFruit)
        .unwrap();
    let seen = RequestCalls::default();
    let rules = Engine
        .load_with_config(
            "SecRuleEngine On\nSecRule FRUIT \"@streq apple\" \"id:994,phase:2,pass\"\n",
            &config,
        )
        .unwrap()
        .with_phase_observer(seen.clone());
    let mut tx = rules.transaction(Request::new("POST").with_request_body(b"apple"));
    assert!(matches!(
        tx.process_request_body(),
        Err(modsec::TransactionError::Variable(_))
    ));
    assert_eq!(
        seen.0.lock().unwrap()[0].result,
        PhaseCallResult::Error(modsec::PhaseCallFailure::Variable)
    );
}

#[derive(Debug)]
struct ProviderFailure;
impl std::fmt::Display for ProviderFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("synthetic fruit provider failure")
    }
}
impl std::error::Error for ProviderFailure {}
#[derive(Debug)]
struct BrokenFruit;
impl modsec::Variable for BrokenFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        None
    }
    fn try_resolve_values_with_request(
        &self,
        selector: &[u8],
        _: &Request<'_>,
    ) -> Result<Option<Vec<modsec::CustomVariableValue>>, modsec::VariableError> {
        if selector == b"FRUIT" {
            Err(modsec::VariableError::new(ProviderFailure))
        } else {
            Ok(None)
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Panicking(Arc<Mutex<Vec<modsec::PhaseEvent>>>);
impl Observer for Panicking {
    fn on_phase(&self, event: modsec::PhaseEvent) {
        self.0.lock().unwrap().push(event);
    }
    fn on_phase_call(&self, _: PhaseCallObservation) {
        panic!("synthetic observer panic");
    }
}

#[test]
fn provider_error_is_classified_and_typed_observer_panic_is_contained() {
    let mut config = modsec::EngineConfig::new();
    config
        .variables_mut()
        .register("fruit", BrokenFruit)
        .unwrap();
    let rules = Engine.load_with_config("SecRuleEngine On\nSecResponseBodyAccess On\nSecRule FRUIT \"@streq apple\" \"id:807,phase:3,pass\"\nSecRule RESPONSE_BODY \"@streq apple\" \"id:808,phase:4,pass\"\nSecAction \"id:809,phase:5,pass\"", &config).unwrap();
    let events = Events::default();
    let rules = rules.with_phase_observer(events.clone());
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_response_body(b"apple")
            .with_response_headers(&[Header {
                name: b"Content-Type",
                value: b"apple",
            }]),
    );
    assert!(matches!(
        tx.process_response_headers(),
        Err(modsec::TransactionError::Variable(_))
    ));
    let call = events.0.lock().unwrap()[0];
    assert_eq!(call.phase, PhaseCall::ResponseHeaders);
    assert_eq!(
        call.result,
        PhaseCallResult::Error(modsec::PhaseCallFailure::Variable)
    );

    let legacy = Panicking::default();
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On")
        .unwrap()
        .with_phase_observer(legacy.clone());
    let mut tx = rules.transaction(Request::new("GET").with_response_body(b"fruit"));
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(tx.process_logging().unwrap(), modsec::Outcome::Continue);
    let delivered = legacy.0.lock().unwrap();
    assert_eq!(
        delivered
            .iter()
            .filter(|e| e.boundary == modsec::PhaseBoundary::Started)
            .count(),
        2
    );
    assert_eq!(
        delivered
            .iter()
            .filter(|e| e.boundary == modsec::PhaseBoundary::Finished)
            .count(),
        2
    );
}

#[test]
fn explicit_response_header_reprocessing_replays_rule_without_reopening_inputs() {
    let source = "SecRuleEngine On\nSecRule RESPONSE_HEADERS:X-Orchard \"@streq quince\" \"id:963103,phase:3,pass,log,msg:'quince-header',tag:'orchard-3'\"";
    let rules = Engine.load(source).unwrap();
    let events = Events::default();
    let rules = rules.with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("PATCH").with_response_headers(&[Header {
        name: b"X-Orchard",
        value: b"quince",
    }]));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [963103]
    );
    assert_eq!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [963103]
    );
    assert_eq!(
        tx.reprocess_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [963103, 963103]
    );
    let calls = events.0.lock().unwrap();
    assert_eq!(
        calls.iter().map(|call| call.invocation).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert!(
        calls
            .iter()
            .all(|call| call.phase == PhaseCall::ResponseHeaders)
    );
}

#[test]
fn explicit_reprocessing_replays_real_tx_effects_and_retains_misses() {
    let observer = Events::default();
    let rules = Engine
        .load(include_str!(
            "../../../../verification/gaps/REPEAT-PHASE-LOG-001/effect-3.conf"
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut positive = rules.transaction(Request::new("PATCH").with_response_headers(&[Header {
        name: b"X-Orchard",
        value: b"quince",
    }]));
    let mut miss = rules.transaction(Request::new("PATCH").with_response_headers(&[Header {
        name: b"X-Orchard",
        value: b"damson",
    }]));
    positive.process_request_headers().unwrap();
    miss.process_request_headers().unwrap();
    for tx in [&mut positive, &mut miss] {
        assert_eq!(
            tx.process_response_headers().unwrap(),
            modsec::Outcome::Continue
        );
    }
    let data = |tx: &modsec::Transaction<'_, '_>| {
        tx.messages()
            .iter()
            .filter(|m| m.rule_id == 964103)
            .map(|m| m.logdata.as_deref().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(data(&positive), ["count=1;label=seedquince"]);
    assert_eq!(data(&miss), ["count=0;label=seed"]);
    positive.reprocess_response_headers().unwrap();
    miss.reprocess_response_headers().unwrap();
    assert_eq!(
        data(&positive),
        ["count=1;label=seedquince", "count=2;label=seedquincequince"]
    );
    assert_eq!(data(&miss), ["count=0;label=seed", "count=0;label=seed"]);
    positive.process_logging().unwrap();
    miss.process_logging().unwrap();
    assert_eq!(
        positive.messages().last().unwrap().logdata.as_deref(),
        Some("count=2;label=seedquincequince")
    );
    assert_eq!(
        miss.messages().last().unwrap().logdata.as_deref(),
        Some("count=0;label=seed")
    );
    let calls = observer.0.lock().unwrap();
    let positive_calls = calls
        .iter()
        .filter(|call| {
            call.transaction_id == positive.observer_transaction_id()
                && call.phase == PhaseCall::ResponseHeaders
        })
        .collect::<Vec<_>>();
    let miss_calls = calls
        .iter()
        .filter(|call| {
            call.transaction_id == miss.observer_transaction_id()
                && call.phase == PhaseCall::ResponseHeaders
        })
        .collect::<Vec<_>>();
    assert_eq!(
        positive_calls
            .iter()
            .map(|call| call.invocation)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert_eq!(
        miss_calls
            .iter()
            .map(|call| call.invocation)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert_eq!(
        calls
            .iter()
            .filter(|call| call.phase == PhaseCall::Logging)
            .count(),
        2
    );
}

#[test]
fn secaction_updated_event_replays_with_phase_three_state_effects() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRuleUpdateActionById 964103 \"msg:'updated-%{TX:fruit_label}'\"\n",
            "SecAction \"id:964103,phase:3,pass,log,setvar:TX.fruit_count=+1,setvar:'TX.fruit_label=%{TX.fruit_label}quince',logdata:'count=%{TX.fruit_count};label=%{TX.fruit_label}'\"\n",
            "SecAction \"id:964200,phase:5,pass,log,msg:'later-read',logdata:'count=%{TX.fruit_count};label=%{TX.fruit_label}'\"\n",
        ))
        .unwrap();
    let events = Events::default();
    let rules = rules.with_phase_observer(events.clone());
    let mut repeated = rules.transaction(Request::new("PATCH"));
    let mut fresh = rules.transaction(Request::new("PATCH"));

    for tx in [&mut repeated, &mut fresh] {
        tx.process_request_headers().unwrap();
        tx.process_response_headers().unwrap();
    }
    assert_eq!(repeated.messages().len(), 1);
    assert_eq!(
        repeated.messages()[0].message.as_deref(),
        Some("updated-quince")
    );
    assert_eq!(
        repeated.messages()[0].logdata.as_deref(),
        Some("count=1;label=quince")
    );

    // An adjacent ordinary call remains once-only; native-style replay is opt-in.
    repeated.process_response_headers().unwrap();
    assert_eq!(repeated.messages().len(), 1);
    repeated.reprocess_response_headers().unwrap();
    assert_eq!(repeated.messages().len(), 2);
    assert_eq!(
        repeated.messages()[1].message.as_deref(),
        Some("updated-quincequince")
    );
    assert_eq!(
        repeated.messages()[1].logdata.as_deref(),
        Some("count=2;label=quincequince")
    );

    repeated.process_logging().unwrap();
    fresh.process_logging().unwrap();
    assert_eq!(
        repeated.messages().last().unwrap().logdata.as_deref(),
        Some("count=2;label=quincequince")
    );
    assert_eq!(
        fresh.messages().last().unwrap().logdata.as_deref(),
        Some("count=1;label=quince")
    );
    let calls = events.0.lock().unwrap();
    let repeated_phase_calls = calls
        .iter()
        .filter(|call| {
            call.transaction_id == repeated.observer_transaction_id()
                && call.phase == PhaseCall::ResponseHeaders
        })
        .collect::<Vec<_>>();
    assert_eq!(
        repeated_phase_calls
            .iter()
            .map(|call| call.invocation)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(
        calls
            .iter()
            .filter(
                |call| call.transaction_id == fresh.observer_transaction_id()
                    && call.phase == PhaseCall::ResponseHeaders
            )
            .map(|call| call.invocation)
            .collect::<Vec<_>>(),
        [1]
    );
}

#[derive(Clone, Debug, Default)]
struct Both {
    typed: Events,
    legacy: Arc<Mutex<Vec<modsec::PhaseEvent>>>,
}
impl Observer for Both {
    fn on_phase(&self, event: modsec::PhaseEvent) {
        self.legacy.lock().unwrap().push(event);
    }
    fn on_phase_call(&self, event: PhaseCallObservation) {
        self.typed.on_phase_call(event);
    }
}

#[derive(Debug)]
struct Fail;
impl modsec::Action for Fail {
    fn execute(&self, _: &mut modsec::ActionContext<'_>) -> Result<(), modsec::ActionError> {
        Err(modsec::ActionError("synthetic phase failure".into()))
    }
}

#[derive(Clone, Debug, Default)]
struct Events(Arc<Mutex<Vec<PhaseCallObservation>>>);
impl Observer for Events {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_phase_call(&self, event: PhaseCallObservation) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn reports_each_phase_three_invocation_without_changing_results() {
    let events = Events::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@streq apple\" \"id:801,phase:3,deny,status:403\"\n")
        .unwrap().with_phase_observer(events.clone());
    let mut a = rules.transaction(Request::new("GET").with_response_headers(&[Header {
        name: b"Content-Type",
        value: b"apple",
    }]));
    let mut b = rules.transaction(Request::new("GET").with_response_headers(&[Header {
        name: b"Content-Type",
        value: b"pear",
    }]));
    assert!(matches!(
        a.process_response_headers().unwrap(),
        modsec::Outcome::Deny { .. }
    ));
    assert_eq!(
        a.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        b.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let got = events.0.lock().unwrap().clone();
    assert_eq!(got.len(), 3);
    assert!(
        got.iter()
            .all(|event| event.phase == PhaseCall::ResponseHeaders)
    );
    assert_eq!(
        (got[0].transaction_id, got[0].invocation, got[0].result),
        (a.observer_transaction_id(), 1, PhaseCallResult::Deny)
    );
    assert_eq!(
        (got[1].transaction_id, got[1].invocation, got[1].result),
        (a.observer_transaction_id(), 2, PhaseCallResult::Continue)
    );
    assert_eq!(
        (got[2].transaction_id, got[2].invocation, got[2].result),
        (b.observer_transaction_id(), 1, PhaseCallResult::Continue)
    );
}

#[test]
fn repeated_successful_calls_are_each_reported() {
    let events = Events::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule RESPONSE_HEADERS:X \"@streq apple\" \"id:802,phase:3,deny\"\n")
        .unwrap().with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Continue
    );
    let got = events.0.lock().unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].result, PhaseCallResult::Continue);
    assert_eq!(got[1].result, PhaseCallResult::Continue);
}

#[test]
fn reports_redirect_decision_variant() {
    let events = Events::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule RESPONSE_CONTENT_TYPE \"@streq apple\" \"id:803,phase:3,redirect:/fruit/pear,status:307\"\n")
        .unwrap().with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&[Header {
        name: b"Content-Type",
        value: b"apple",
    }]));
    assert!(matches!(
        tx.process_response_headers().unwrap(),
        modsec::Outcome::Redirect { .. }
    ));
    assert_eq!(
        events.0.lock().unwrap()[0].result,
        PhaseCallResult::Redirect
    );
}

#[test]
fn phase_four_reprocessing_is_opt_in_and_reuses_borrowed_body() {
    let body = b"apple";
    let rules = Engine.load("SecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_BODY \"@streq apple\" \"id:810,phase:4,pass,setvar:tx.fruit_count=+1\"\nSecRule TX:fruit_count \"@eq 2\" \"id:811,phase:4,pass,msg:'fruit twice'\"\nSecRule TX:fruit_count \"@eq 1\" \"id:812,phase:5,pass,msg:'fruit once'\"").unwrap();
    let mut tx = rules.transaction(Request::new("GET").with_response_body(body));
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.readback(b"TX:fruit_count").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"1"
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.readback(b"TX:fruit_count").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"1"
    );
    assert_eq!(
        tx.reprocess_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.readback(b"TX:fruit_count").unwrap().unwrap()[0]
            .bytes
            .as_ref(),
        b"2"
    );
    assert_eq!(tx.response_body(), Some(&body[..]));
    assert_eq!(tx.process_logging().unwrap(), modsec::Outcome::Continue);
    assert!(tx.messages().iter().any(|m| m.rule_id == 811));
}

#[test]
fn response_body_and_logging_calls_have_independent_ordinals_and_legacy_events() {
    let events = Both::default();
    let rules = Engine.load("SecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_BODY \"@streq apple\" \"id:804,phase:4,deny,status:403\"\nSecRule RESPONSE_BODY \"@streq pear\" \"id:805,phase:5,deny,status:403\"\n")
        .unwrap().with_phase_observer(events.clone());
    let mut a = rules.transaction(Request::new("GET").with_response_body(b"apple"));
    let mut b = rules.transaction(Request::new("GET").with_response_body(b"pear"));
    assert!(matches!(
        a.process_response_body().unwrap(),
        modsec::Outcome::Deny { .. }
    ));
    assert_eq!(b.process_logging().unwrap(), modsec::Outcome::Continue);
    assert_eq!(a.process_logging().unwrap(), modsec::Outcome::Continue);
    assert_eq!(
        b.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        a.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    let got = events.typed.0.lock().unwrap().clone();
    assert_eq!(
        got.iter()
            .map(|e| (e.transaction_id, e.phase, e.invocation, e.result))
            .collect::<Vec<_>>(),
        vec![
            (
                a.observer_transaction_id(),
                PhaseCall::ResponseBody,
                1,
                PhaseCallResult::Deny
            ),
            (
                b.observer_transaction_id(),
                PhaseCall::Logging,
                1,
                PhaseCallResult::Continue
            ),
            (
                a.observer_transaction_id(),
                PhaseCall::Logging,
                1,
                PhaseCallResult::Continue
            ),
            (
                b.observer_transaction_id(),
                PhaseCall::ResponseBody,
                1,
                PhaseCallResult::Continue
            ),
            (
                a.observer_transaction_id(),
                PhaseCall::ResponseBody,
                2,
                PhaseCallResult::Continue
            ),
        ]
    );
    let legacy = events.legacy.lock().unwrap();
    assert_eq!(
        legacy
            .iter()
            .map(|e| (e.phase, e.boundary))
            .collect::<Vec<_>>(),
        vec![
            (4, modsec::PhaseBoundary::Started),
            (4, modsec::PhaseBoundary::Finished),
            (5, modsec::PhaseBoundary::Started),
            (5, modsec::PhaseBoundary::Finished),
            (5, modsec::PhaseBoundary::Started),
            (5, modsec::PhaseBoundary::Finished),
            (4, modsec::PhaseBoundary::Started),
            (4, modsec::PhaseBoundary::Finished),
            (4, modsec::PhaseBoundary::Started),
            (4, modsec::PhaseBoundary::Finished),
        ]
    );
}

#[test]
fn phase_four_and_five_report_first_error_then_previous_execution_failure() {
    for (phase, response_body) in [(4, true), (5, false)] {
        let events = Both::default();
        let mut actions = modsec::ActionRegistry::new();
        actions.register("fail", Fail).unwrap();
        let rules = Engine.load_with_actions(
            &format!("SecRuleEngine On\nSecResponseBodyAccess On\nSecAction \"id:806,phase:{phase},pass,fail\"\n"),
            &actions,
        ).unwrap().with_phase_observer(events.clone());
        let mut tx = rules.transaction(Request::new("GET").with_response_body(b"fruit"));
        let first = if response_body {
            tx.process_response_body()
        } else {
            tx.evaluate_logging()
        };
        assert!(
            matches!(first, Err(modsec::TransactionError::Action(ref e)) if e.0 == "synthetic phase failure")
        );
        let second = if response_body {
            tx.process_response_body()
        } else {
            tx.evaluate_logging()
        };
        assert!(matches!(
            second,
            Err(modsec::TransactionError::State(
                modsec::state::StateError::PreviousExecutionFailed
            ))
        ));
        let got = events.typed.0.lock().unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].invocation, 1);
        assert_eq!(
            got[0].result,
            PhaseCallResult::Error(modsec::PhaseCallFailure::Action)
        );
        assert_eq!(got[1].invocation, 2);
        assert_eq!(
            got[1].result,
            PhaseCallResult::Error(modsec::PhaseCallFailure::State)
        );
        assert_eq!(got[0].transaction_id, tx.observer_transaction_id());
        assert_eq!(got[1].transaction_id, tx.observer_transaction_id());
        drop(got);
        if !response_body {
            assert!(matches!(
                tx.process_logging(),
                Err(modsec::TransactionError::State(
                    modsec::state::StateError::PreviousExecutionFailed
                ))
            ));
            let got = events.typed.0.lock().unwrap();
            assert_eq!(got.len(), 3);
            assert_eq!(got[2].invocation, 3);
            assert_eq!(
                got[2].result,
                PhaseCallResult::Error(modsec::PhaseCallFailure::State)
            );
        }
        let legacy = events.legacy.lock().unwrap();
        let invocations = if response_body { 2 } else { 3 };
        assert_eq!(legacy.len(), invocations * 2);
        assert!(legacy.iter().enumerate().all(|(index, event)| {
            (event.phase, event.boundary)
                == (
                    phase,
                    if index % 2 == 0 {
                        modsec::PhaseBoundary::Started
                    } else {
                        modsec::PhaseBoundary::Finished
                    },
                )
        }));
        assert_eq!(legacy[1].result, Some(modsec::PhaseResult::Error));
        assert_eq!(legacy[3].result, Some(modsec::PhaseResult::Error));
        if !response_body {
            assert_eq!(legacy[5].result, Some(modsec::PhaseResult::Error));
        }
    }
}
