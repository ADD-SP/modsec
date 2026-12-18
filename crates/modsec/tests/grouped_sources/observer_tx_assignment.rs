use modsec::{
    Engine, MessageObservation, Observer, PhaseEvent, Request, RuleObservation, TxAssignment,
    TxDeletion,
};
use std::sync::{Arc, Mutex};

#[allow(clippy::type_complexity)]
type Recorded = (u64, u8, Option<u64>, String, Vec<u8>);

#[derive(Clone, Default, Debug)]
struct Recorder(Arc<Mutex<Vec<Recorded>>>);

impl Observer for Recorder {
    fn on_phase(&self, _: PhaseEvent) {}

    fn on_tx_assignment(&self, event: TxAssignment<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            event.name.to_owned(),
            event.value.to_vec(),
        ));
    }

    fn on_tx_deletion(&self, event: TxDeletion<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule_id,
            format!("!{}", event.name),
            Vec::new(),
        ));
    }
}

type RecordedMessage = (u64, u8, usize, u64, Option<String>);

#[derive(Clone, Default, Debug)]
struct Messages(Arc<Mutex<Vec<RecordedMessage>>>);
impl Observer for Messages {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.occurrence,
            event.message.rule_id,
            event.message.message.clone(),
        ));
    }
}

#[derive(Clone, Default, Debug)]
struct Order(Arc<Mutex<Vec<String>>>);
impl Observer for Order {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_rule_context(&self, event: RuleObservation) {
        self.0
            .lock()
            .unwrap()
            .push(format!("rule:{}", event.rule.rule_id));
    }
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push(format!("message:{}", event.message.rule_id));
    }
}

#[test]
fn deny_and_ordinary_message_callbacks_follow_rule_results() {
    let observer = Order::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:610,phase:1,pass,msg:'ordinary'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:611,phase:1,deny,status:403,msg:'denied'\"\n",
    )).unwrap().with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        *observer.0.lock().unwrap(),
        ["rule:610", "message:610", "rule:611"]
    );
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(
        tx.retained_messages()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [610, 611]
    );
    assert_eq!(
        tx.message_contexts()
            .iter()
            .map(|c| c.decision)
            .collect::<Vec<_>>(),
        [
            modsec::RuleMessageDecision::Ordinary,
            modsec::RuleMessageDecision::Deny
        ]
    );
    assert_eq!(
        tx.message_visibility()
            .map(|(m, v)| (m.rule_id, v.server_log, v.audit_retained))
            .collect::<Vec<_>>(),
        [(610, true, true), (611, false, true)]
    );
}

#[test]
fn observes_saved_message_records_with_transaction_phase_and_occurrence() {
    let observer = Messages::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:601,phase:1,pass,msg:'same'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:602,phase:1,pass,msg:'same'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:603,phase:1,pass,msg:'hidden',nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let messages = tx.messages();
    assert_eq!(messages.len(), 2);
    let contexts = tx.message_contexts();
    assert_eq!(contexts.len(), messages.len());
    assert_eq!(contexts[0].transaction_id, tx.observer_transaction_id());
    assert_eq!(contexts[1].transaction_id, tx.observer_transaction_id());
    assert_eq!((contexts[0].phase, contexts[0].status), (1, None));
    assert_eq!(contexts[0].origin, None);
    assert_eq!(contexts[0].decision, modsec::RuleMessageDecision::Ordinary);
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(
        (
            events[0].1,
            events[0].2,
            events[0].3,
            events[0].4.as_deref()
        ),
        (1, 0, 601, Some("same"))
    );
    assert_eq!(
        (
            events[1].1,
            events[1].2,
            events[1].3,
            events[1].4.as_deref()
        ),
        (1, 1, 602, Some("same"))
    );
    assert_eq!(events[0].0, events[1].0);
}

#[test]
fn retained_attribution_is_transaction_local_when_phases_interleave() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:604,phase:1,pass,msg:'fruit'\"\n",
        ))
        .unwrap();
    let mut apple = rules.transaction(Request::new("GET"));
    let mut pear = rules.transaction(Request::new("GET"));
    apple.process_request_headers().unwrap();
    pear.process_request_headers().unwrap();
    for tx in [&apple, &pear] {
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.message_contexts().len(), 1);
        assert_eq!(tx.messages()[0].rule_id, 604);
        assert_eq!(
            tx.message_contexts()[0].transaction_id,
            tx.observer_transaction_id()
        );
        assert_eq!(tx.message_contexts()[0].origin, None);
    }
    assert_ne!(
        apple.message_contexts()[0].transaction_id,
        pear.message_contexts()[0].transaction_id
    );
}

#[derive(Clone, Default, Debug)]
struct Deliveries(Arc<Mutex<Vec<(u64, usize, u64)>>>);
impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: modsec::LogDeliveryObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.occurrence, event.rule_id));
    }
}

#[test]
fn host_log_delivery_is_correlated_and_nolog_is_not_delivered() {
    let deliveries = Deliveries::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:620,phase:1,pass,log,msg:'ordinary'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:624,phase:1,pass,log,msg:'second warning'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:621,phase:1,deny,status:409,log,msg:'denied'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:622,phase:1,pass,nolog,msg:'hidden'\"\n",
    )).unwrap().with_phase_observer(deliveries.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 409,
            rule_id: 621
        }
    );
    assert_eq!(tx.messages().len(), 3);
    let events = deliveries.0.lock().unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!((events[0].1, events[0].2), (0, 620));
    assert_eq!((events[1].1, events[1].2), (1, 624));
    assert_eq!(events[0].0, tx.observer_transaction_id());
    assert_eq!(events[0].0, events[1].0);
    let delivered_before = events.len();
    drop(events);
    let no_log = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:622,phase:1,pass,nolog,msg:'hidden'\"\n",
        ))
        .unwrap()
        .with_phase_observer(deliveries.clone());
    let mut no_log_tx = no_log.transaction(Request::new("GET"));
    no_log_tx.process_request_headers().unwrap();
    assert!(no_log_tx.messages().is_empty());
    let mut miss_tx = no_log.transaction(Request::new("POST"));
    miss_tx.process_request_headers().unwrap();
    assert_eq!(deliveries.0.lock().unwrap().len(), delivered_before);

    let deny_nolog = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:625,phase:1,deny,status:409,nolog,msg:'intervention only'\"\n",
    )).unwrap().with_phase_observer(deliveries.clone());
    let mut denied_without_warning = deny_nolog.transaction(Request::new("POST"));
    assert_eq!(
        denied_without_warning.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 409,
            rule_id: 625
        }
    );
    assert_eq!(deliveries.0.lock().unwrap().len(), delivered_before);
}

#[test]
fn host_log_delivery_does_not_invent_delivery_without_retention() {
    let deliveries = Deliveries::default();
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:623,phase:1,log\"\n")
        .unwrap()
        .with_phase_observer(deliveries.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert!(tx.messages().is_empty());
    assert!(deliveries.0.lock().unwrap().is_empty());
}

#[derive(Clone, Default, Debug)]
struct Legacy(Arc<Mutex<Vec<PhaseEvent>>>);
impl Observer for Legacy {
    fn on_phase(&self, event: PhaseEvent) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn correlates_shared_observer_events_when_transactions_interleave_phases() {
    let observer = Messages::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:620,phase:1,pass,msg:'fruit'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:621,phase:2,pass,msg:'fruit'\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut a = rules.transaction(Request::new("GET"));
    let mut b = rules.transaction(Request::new("GET"));
    a.process_request_headers().unwrap();
    b.process_request_headers().unwrap();
    a.process_request_body().unwrap();
    b.process_request_body().unwrap();
    let events = observer.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .map(|e| (e.0, e.1, e.2, e.3))
            .collect::<Vec<_>>(),
        vec![
            (a.observer_transaction_id(), 1, 0, 620),
            (b.observer_transaction_id(), 1, 0, 620),
            (a.observer_transaction_id(), 2, 1, 621),
            (b.observer_transaction_id(), 2, 1, 621),
        ]
    );
}

#[test]
fn legacy_phase_hook_still_receives_context_events_once() {
    let observer = Legacy::default();
    let rules = Engine
        .load("SecRuleEngine On")
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(observer.0.lock().unwrap().len(), 2);
}

// A real typed phase-two failure, independent of body parser completion policy.
#[derive(Debug)]
struct PhaseTwoCause;

impl std::fmt::Display for PhaseTwoCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("phase-two provider failure")
    }
}

impl std::error::Error for PhaseTwoCause {}

#[derive(Debug)]
struct PhaseTwoFailure;

impl modsec::Operator for PhaseTwoFailure {
    fn evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, modsec::OperatorError> {
        Err(modsec::OperatorError("phase-two provider failure".into()))
    }

    fn try_evaluate(&self, _: &[u8], _: &[u8]) -> Result<bool, modsec::OperatorFailure> {
        Err(modsec::OperatorFailure::new(PhaseTwoCause))
    }
}

fn failing_phase_two_operators() -> modsec::OperatorRegistry {
    let mut operators = modsec::OperatorRegistry::new();
    operators
        .register("phaseTwoFailure", PhaseTwoFailure)
        .unwrap();
    operators
}

fn assert_phase_two_failure(result: Result<modsec::Outcome, modsec::TransactionError>) {
    use std::error::Error;
    let error = result.unwrap_err();
    assert!(matches!(
        error,
        modsec::TransactionError::OperatorFailure(_)
    ));
    assert!(
        error
            .source()
            .and_then(Error::source)
            .unwrap()
            .is::<PhaseTwoCause>()
    );
}

#[test]
fn typed_body_failure_keeps_prefix_message_without_failed_rule_message() {
    use modsec::Header;
    let observer = Messages::default();
    let rules = Engine
        .load_with_operators(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:630,phase:1,pass,msg:'prefix'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:632,phase:1,pass,msg:'also retained'\"\n",
            "SecRule REQUEST_METHOD \"@phaseTwoFailure x\" \"id:631,phase:2,pass,msg:'failed'\"\n",
        ), &failing_phase_two_operators())
        .unwrap()
        .with_phase_observer(observer.clone());
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"not multipart"),
    );
    tx.process_request_headers().unwrap();
    assert_phase_two_failure(tx.process_request_body());
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        vec![630, 632]
    );
    assert_eq!(tx.message_contexts().len(), tx.messages().len());
    for (record, context) in tx.messages().iter().zip(tx.message_contexts()) {
        assert_eq!(context.transaction_id, tx.observer_transaction_id());
        assert_eq!(context.phase, 1);
        assert_eq!(context.decision, modsec::RuleMessageDecision::Ordinary);
        assert_eq!(context.status, None);
        assert!(record.message.as_deref().is_some());
    }
    let e = observer.0.lock().unwrap();
    assert_eq!(e.len(), 2);
    assert_eq!((e[0].1, e[0].2, e[0].3), (1, 0, 630));
    assert_eq!((e[1].1, e[1].2, e[1].3), (1, 1, 632));
}

#[test]
fn malformed_multipart_completes_and_observes_phase_two_message() {
    use modsec::Header;
    let observer = Messages::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:630,phase:1,pass,msg:'prefix'\"\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:632,phase:1,pass,msg:'also retained'\"\n",
            "SecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:631,phase:2,pass,msg:'failed'\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let mut tx = rules.transaction(
        Request::new("POST")
            .with_headers(&headers)
            .with_request_body(b"not multipart"),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        vec![630, 632, 631]
    );
    assert_eq!(tx.message_contexts().len(), tx.messages().len());
    for (record, context) in tx.messages().iter().zip(tx.message_contexts()) {
        assert_eq!(context.transaction_id, tx.observer_transaction_id());
        assert_eq!(context.phase, if record.rule_id == 631 { 2 } else { 1 });
        assert_eq!(context.decision, modsec::RuleMessageDecision::Ordinary);
        assert_eq!(context.status, None);
        assert!(record.message.as_deref().is_some());
    }
    let e = observer.0.lock().unwrap();
    assert_eq!(e.len(), 3);
    assert_eq!((e[0].1, e[0].2, e[0].3), (1, 0, 630));
    assert_eq!((e[1].1, e[1].2, e[1].3), (1, 1, 632));
    assert_eq!((e[2].1, e[2].2, e[2].3), (2, 2, 631));
}

#[test]
fn retained_chain_message_is_attributed_to_completed_owner_not_child_template() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:633,phase:1,deny,status:451,msg:'chain owner'\"\n",
            "SecRule REQUEST_HEADERS:Fruit \"@streq apple\" \"id:634,phase:1,pass,chain,msg:'child template'\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"Fruit",
        value: b"apple",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Deny {
            status: 451,
            rule_id: 633
        }
    );
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 633);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("chain owner"));
    assert_eq!(tx.message_contexts().len(), 1);
    let context = &tx.message_contexts()[0];
    assert_eq!(context.transaction_id, tx.observer_transaction_id());
    assert_eq!(context.phase, 1);
    assert_eq!(context.decision, modsec::RuleMessageDecision::Deny);
    assert_eq!(context.status, Some(451));
}

#[test]
fn reports_only_effective_deletions_in_action_order_and_isolates_transactions() {
    let observer = Recorder::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:510,phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:!TX.FRUIT,setvar:!TX.fruit,setvar:TX.fruit=plum\"\n",
    )).unwrap().with_phase_observer(observer.clone());
    let mut first = rules.transaction(Request::new("GET"));
    let mut second = rules.transaction(Request::new("GET"));
    first.process_request_headers().unwrap();
    second.process_request_headers().unwrap();
    let events = observer.0.lock().unwrap();
    assert_eq!(events.iter().filter(|e| e.3.starts_with('!')).count(), 2);
    assert_ne!(events[1].0, events[4].0);
    assert_eq!(
        (events[1].3.as_str(), events[4].3.as_str()),
        ("!fruit", "!fruit")
    );
    assert_eq!(events[0].3, "fruit");
    assert_eq!(events[2].3, "fruit");
}

#[test]
fn reports_only_successful_ordinary_literal_tx_assignments_in_order() {
    let observer = Recorder::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:501,phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.fruit=plum\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:502,phase:1,deny,status:403,setvar:TX.no=leak\"\n",
    )).unwrap().with_phase_observer(observer.clone());

    let mut post = rules.transaction(Request::new("POST"));
    assert!(post.process_request_headers().is_ok());
    let mut get = rules.transaction(Request::new("GET"));
    assert!(get.process_request_headers().is_ok());
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 5);
    assert_ne!(events[0].0, events[3].0);
    assert_eq!(
        (events[0].2, events[0].3.as_str(), events[0].4.as_slice()),
        (Some(501), "fruit", b"pear".as_slice())
    );
    assert_eq!(
        (events[1].2, events[1].3.as_str(), events[1].4.as_slice()),
        (Some(501), "fruit", b"plum".as_slice())
    );
    assert_eq!(
        (events[2].3.as_str(), events[2].4.as_slice()),
        ("no", b"leak".as_slice())
    );
    assert_eq!(
        (events[3].3.as_str(), events[3].4.as_slice()),
        ("fruit", b"pear".as_slice())
    );
    assert_eq!(
        (events[4].3.as_str(), events[4].4.as_slice()),
        ("fruit", b"plum".as_slice())
    );
}

#[derive(Clone, Default, Debug)]
struct QueryChainEvents(Arc<Mutex<Vec<String>>>);

impl Observer for QueryChainEvents {
    fn on_phase(&self, _: PhaseEvent) {}

    fn on_chain_tx_assignment(&self, event: modsec::ChainTxAssignment<'_>) {
        self.0.lock().unwrap().push(format!(
            "chain:{}:{}:{}:{}:{}",
            event.phase,
            event.rule_id.unwrap(),
            event.member_position,
            event.name,
            String::from_utf8_lossy(event.value)
        ));
    }

    fn on_tx_assignment(&self, event: TxAssignment<'_>) {
        self.0.lock().unwrap().push(format!(
            "ordinary:{}:{}:{}:{}",
            event.phase,
            event.rule_id.unwrap(),
            event.name,
            String::from_utf8_lossy(event.value)
        ));
    }

    fn on_rule_context(&self, event: RuleObservation) {
        self.0.lock().unwrap().push(format!(
            "rule:{}:{}",
            event.rule.rule_id, event.rule.matched
        ));
    }
}

#[test]
fn query_candidate_chain_member_assignment_is_observed_at_write_point() {
    let observer = QueryChainEvents::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:640,phase:1,pass,nolog,chain\"\n",
            "SecRule ARGS:fruit \"@rx ^(apple|pear)$\" \"id:645,setvar:TX.picked=plum,setvar:TX.color=green\"\n",
            "SecRule TX.picked \"@streq plum\" \"id:641,phase:1,pass,nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=apple&fruit=pear"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(tx.tx_get("picked"), Ok(Some(b"plum".as_slice())));
    assert_eq!(
        *observer.0.lock().unwrap(),
        [
            "chain:1:645:1:picked:plum",
            "chain:1:645:1:color:green",
            "rule:640:true",
            "rule:641:true",
        ]
    );

    // A first-member miss and a matching chain without an observer do not
    // synthesize events or change the ordinary transaction result.
    let before = observer
        .0
        .lock()
        .unwrap()
        .iter()
        .filter(|event| event.starts_with("chain:"))
        .count();
    let mut miss = rules.transaction(Request::with_uri(b"POST", b"/?fruit=apple"));
    assert_eq!(
        miss.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        observer
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|event| event.starts_with("chain:"))
            .count(),
        before
    );
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/?fruit=pear"));
    assert_eq!(
        fresh.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(fresh.tx_get("picked"), Ok(Some(b"plum".as_slice())));
    let events = observer.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("ordinary:"))
            .count(),
        0
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("chain:"))
            .count(),
        before + 2
    );
    assert!(events.ends_with(&[
        "chain:1:645:1:picked:plum".to_owned(),
        "chain:1:645:1:color:green".to_owned(),
        "rule:640:true".to_owned(),
        "rule:641:true".to_owned(),
    ]));
    let without_observer = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:642,phase:1,pass,nolog,chain\"\n",
            "SecRule ARGS:fruit \"@streq apple\" \"id:646,setvar:TX.picked=plum\"\n",
        ))
        .unwrap();
    let mut unobserved = without_observer.transaction(Request::with_uri(b"GET", b"/?fruit=apple"));
    assert_eq!(
        unobserved.process_request_headers().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(unobserved.tx_get("picked"), Ok(Some(b"plum".as_slice())));
}

#[test]
fn query_candidate_chain_write_remains_observed_before_later_typed_error() {
    let observer = QueryChainEvents::default();
    let rules = Engine
        .load_with_operators(
            concat!(
                "SecRuleEngine On\n",
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:643,phase:1,pass,nolog,chain\"\n",
                "SecRule ARGS:fruit \"@streq apple\" \"id:647,setvar:TX.picked=plum\"\n",
                "SecRule REQUEST_METHOD \"@phaseTwoFailure x\" \"id:644,phase:2,pass,nolog\"\n",
            ),
            &failing_phase_two_operators(),
        )
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("picked"), Ok(Some(b"plum".as_slice())));
    // The provider failure aborts phase two, not multipart inspection.
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let mut error_tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=apple")
            .with_headers(&headers)
            .with_request_body(b"not multipart"),
    );
    error_tx.process_request_headers().unwrap();
    assert_phase_two_failure(error_tx.process_request_body());
    assert_eq!(error_tx.tx_get("picked"), Ok(Some(b"plum".as_slice())));
    let events = observer.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("chain:"))
            .count(),
        2
    );
    assert!(events.contains(&"chain:1:647:1:picked:plum".to_owned()));
}

#[test]
fn query_candidate_chain_write_remains_observed_after_malformed_multipart() {
    let observer = QueryChainEvents::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:643,phase:1,pass,nolog,chain\"\n",
            "SecRule ARGS:fruit \"@streq apple\" \"id:647,setvar:TX.picked=plum\"\n",
            "SecRule MULTIPART_STRICT_ERROR \"@streq 0\" \"id:644,phase:2,pass,nolog\"\n",
        ))
        .unwrap()
        .with_phase_observer(observer.clone());
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/?fruit=apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("picked"), Ok(Some(b"plum".as_slice())));
    // Native completes this malformed body and preserves the earlier chain write.
    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=b",
    }];
    let mut error_tx = rules.transaction(
        Request::with_uri(b"GET", b"/?fruit=apple")
            .with_headers(&headers)
            .with_request_body(b"not multipart"),
    );
    error_tx.process_request_headers().unwrap();
    assert_eq!(
        error_tx.process_request_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(error_tx.tx_get("picked"), Ok(Some(b"plum".as_slice())));
    let events = observer.0.lock().unwrap();
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("chain:"))
            .count(),
        2
    );
    assert!(events.contains(&"chain:1:647:1:picked:plum".to_owned()));
}
