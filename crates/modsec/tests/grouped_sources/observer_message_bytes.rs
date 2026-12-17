use modsec::{
    Engine, LogDeliveryObservation, MessageByteMetadata, MessageObservation, Observer, PhaseEvent,
    Request,
};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Message,
    Log,
}
type Row = (
    u64,
    u8,
    usize,
    Kind,
    Option<Vec<u8>>,
    Option<Vec<u8>>,
    Option<Vec<Vec<u8>>>,
    Option<Vec<u8>>,
    Option<Vec<u8>>,
);
#[derive(Clone, Debug, Default)]
struct Seen(Arc<Mutex<Vec<Row>>>);
impl Observer for Seen {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message_with_metadata(&self, e: MessageObservation<'_>, m: MessageByteMetadata<'_>) {
        self.0.lock().unwrap().push((
            e.transaction_id,
            e.phase,
            e.occurrence,
            Kind::Message,
            m.message_bytes().map(<[u8]>::to_vec),
            m.logdata_bytes().map(<[u8]>::to_vec),
            m.tag_bytes().map(|v| v.to_vec()),
            m.rendered_message_field(),
            m.rendered_data_field(),
        ));
    }
    fn on_log_delivery_with_metadata(
        &self,
        e: LogDeliveryObservation<'_>,
        m: MessageByteMetadata<'_>,
    ) {
        self.0.lock().unwrap().push((
            e.transaction_id,
            e.phase,
            e.occurrence,
            Kind::Log,
            m.message_bytes().map(<[u8]>::to_vec),
            m.logdata_bytes().map(<[u8]>::to_vec),
            m.tag_bytes().map(|v| v.to_vec()),
            m.rendered_message_field(),
            m.rendered_data_field(),
        ));
    }
}

#[test]
fn callbacks_deliver_retained_bytes_for_phase_one_and_response_rules() {
    let seen = Seen::default();
    let rules=Engine.load(concat!("SecRuleEngine On\n",
        "SecAction \"id:73001,phase:1,pass,log,msg:'%{TX.fruit}',logdata:'%{TX.fruit}',tag:'%{TX.empty}',tag:'%{TX.fruit}',tag:'%{TX.fruit}'\"\n",
        "SecAction \"id:73002,phase:3,pass,log,msg:'response-%{TX.fruit}',logdata:'%{TX.empty}',tag:'fruit'\"\n"))
        .unwrap().with_phase_observer(seen.clone());
    let mut a = rules.transaction(Request::new("GET").with_response_body(b"pear"));
    let aid = a.observer_transaction_id();
    a.tx_set("TX.fruit", &[0xf0, 0x28, 0x8c, 0x28]).unwrap();
    a.tx_set("TX.empty", b"").unwrap();
    a.process_request_headers().unwrap();
    a.process_response_headers().unwrap();
    a.process_response_body().unwrap();
    let records = a.messages();
    assert_eq!(records.len(), 2);
    let got = seen.0.lock().unwrap();
    let a_records: Vec<_> = got.iter().filter(|e| e.0 == aid).collect();
    assert_eq!(a_records.len(), 4); // each occurrence reaches message and log delivery
    assert_eq!(
        a_records
            .iter()
            .map(|e| (e.1, e.2, e.3))
            .collect::<Vec<_>>(),
        vec![
            (1, 0, Kind::Message),
            (1, 0, Kind::Log),
            (3, 1, Kind::Message),
            (3, 1, Kind::Log)
        ]
    );
    assert!(a_records.iter().any(|e| e.1 == 1
        && e.4.as_deref() == Some(&[0xf0, 0x28, 0x8c, 0x28][..])
        && e.5.as_deref() == Some(&[0xf0, 0x28, 0x8c, 0x28][..])
        && e.7.as_deref() == Some(br#"[msg "\xf0(\x8c("]"#.as_slice())
        && e.8.as_deref() == Some(br#"[data "\xf0(\x8c("]"#.as_slice())
        && e.6.as_deref()
            == Some(
                &[
                    b"".to_vec(),
                    vec![0xf0, 0x28, 0x8c, 0x28],
                    vec![0xf0, 0x28, 0x8c, 0x28]
                ][..]
            )));
    let mut expected_response = b"response-".to_vec();
    expected_response.extend_from_slice(&[0xf0, 0x28, 0x8c, 0x28]);
    assert!(a_records.iter().any(|e| e.1 == 3
        && e.4.as_deref() == Some(expected_response.as_slice())
        && e.5.as_deref() == Some(&[][..])
        && e.8.as_deref() == Some(b"[data \"\"]".as_slice())
        && e.6.as_deref() == Some(&[b"fruit".to_vec()][..])));
    assert_eq!(
        got.iter().map(|e| (e.0, e.1, e.2, e.3)).collect::<Vec<_>>(),
        vec![
            (aid, 1, 0, Kind::Message),
            (aid, 1, 0, Kind::Log),
            (aid, 3, 1, Kind::Message),
            (aid, 3, 1, Kind::Log),
        ]
    );
    drop(got);
    let mut b = rules.transaction(Request::new("GET"));
    let bid = b.observer_transaction_id();
    b.process_request_headers().unwrap();
    assert_ne!(aid, bid);
    assert!(b.messages().iter().all(|m| m.message.is_some()));

    let empty_observer = Seen::default();
    let no_message_rules = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:73003,phase:1,pass,log,msg:'not emitted'\"\n")
        .unwrap()
        .with_phase_observer(empty_observer.clone());
    let mut no_message = no_message_rules.transaction(Request::new("GET"));
    no_message.process_request_headers().unwrap();
    assert!(no_message.messages().is_empty());
    assert!(empty_observer.0.lock().unwrap().is_empty());
}

// Downstream-style literals compile with the pre-metadata public field set.
#[test]
fn legacy_observation_struct_literals_remain_constructible() {
    let message = modsec::RuleMessage {
        rule_id: 1,
        message: None,
        logdata: None,
        tags: vec![],
        version: None,
        revision: None,
        severity: None,
        accuracy: None,
        maturity: None,
        audit_logging: None,
    };
    let _message_observation = MessageObservation {
        transaction_id: 1,
        phase: 1,
        occurrence: 0,
        decision: modsec::RuleMessageDecision::Ordinary,
        status: None,
        message: &message,
    };
    let _log_observation = LogDeliveryObservation {
        transaction_id: 1,
        phase: 1,
        rule_id: message.rule_id,
        occurrence: 0,
        decision: modsec::RuleMessageDecision::Ordinary,
        status: None,
        message: &message,
    };
}
