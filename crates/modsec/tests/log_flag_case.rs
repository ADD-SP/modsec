use modsec::{Engine, Outcome, Request};

#[test]
fn ascii_log_flags_are_case_insensitive_without_folding_operands() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,LoG\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:178701,phase:1,pass,LOG,msg:'Apple'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:178702,phase:1,pass,nOlOg,msg:'Pear'\"\n",
            "SecAction \"id:178703,phase:1,pass,NoLoG\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
    assert!(ids.contains(&178701));
    assert!(!ids.contains(&178702));
    assert_eq!(tx.messages()[0].message.as_deref(), Some("Apple"));
}

#[test]
fn inherited_default_flags_and_mixed_case_order_are_effective() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecDefaultAction \"phase:1,pass,NoLoG\"\n",
        "SecRule REQUEST_METHOD @streq GET \"id:178720,phase:1,msg:'default quiet'\"\n",
        "SecRule REQUEST_METHOD @streq POST \"id:178721,phase:1,pass,LoG,NoLoG,msg:'last quiet'\"\n",
        "SecRule REQUEST_METHOD @streq PUT \"id:178722,phase:1,pass,NoLoG,LoG,msg:'last loud'\"\n",
    )).unwrap();
    let mut get = rules.transaction(Request::new("GET"));
    get.process_request_headers().unwrap();
    assert!(get.messages().is_empty());
    let mut post = rules.transaction(Request::new("POST"));
    post.process_request_headers().unwrap();
    assert!(post.messages().is_empty());
    let mut put = rules.transaction(Request::new("PUT"));
    put.process_request_headers().unwrap();
    assert_eq!(put.messages().len(), 1);
    assert_eq!(put.messages()[0].message.as_deref(), Some("last loud"));
}

#[test]
fn update_action_by_id_accepts_ascii_mixed_case_nolog_without_changing_metadata() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD @streq GET \"id:178730,phase:1,pass,log,msg:'original'\"\n",
            "SecRuleUpdateActionById 178730 \"NoLoG\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("original"));
}

#[test]
fn unknown_action_still_rejected_and_mixed_case_flag_operand_rejected() {
    for source in [
        "SecRuleEngine On\nSecAction \"id:178710,phase:1,pass,LoG:fruit\"\n",
        "SecRuleEngine On\nSecAction \"id:178711,phase:1,pass,LoGx\"\n",
    ] {
        assert!(Engine.load(source).is_err());
    }
}

#[derive(Debug, Clone, Default)]
struct LogEvents(std::sync::Arc<std::sync::Mutex<Vec<LogEvent>>>);
type LogEvent = (u64, u8, &'static str);
impl modsec::Observer for LogEvents {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_message(&self, event: modsec::MessageObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.phase, "retained"));
    }
    fn on_log_delivery(&self, event: modsec::LogDeliveryObservation<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.phase, "delivery"));
    }
}

#[test]
fn fresh_put_patch_put_transactions_retain_and_deliver_only_hits() {
    let events = LogEvents::default();
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD @streq PUT \"id:178740,phase:1,pass,LoG,msg:'lychee',logdata:'crate=apple'\"\n",
    )).unwrap().with_phase_observer(events.clone());
    let mut outcomes = Vec::new();
    for method in ["PUT", "PATCH", "PUT"] {
        let mut tx = rules.transaction(Request::new(method));
        let id = tx.observer_transaction_id();
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let expected = method == "PUT";
        assert_eq!(tx.messages().len(), usize::from(expected));
        if expected {
            assert_eq!(tx.messages()[0].message.as_deref(), Some("lychee"));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some("crate=apple"));
            assert!(events.0.lock().unwrap().contains(&(id, 1, "retained")));
            assert!(events.0.lock().unwrap().contains(&(id, 1, "delivery")));
        } else {
            assert!(!events.0.lock().unwrap().iter().any(|e| e.0 == id));
        }
        outcomes.push(expected);
    }
    assert_eq!(outcomes, [true, false, true]);
}
