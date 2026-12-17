//! Escaped delimiters in outer action arguments must not truncate metadata.
use modsec::{Engine, MessageByteMetadata, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Deliveries(Arc<Mutex<Vec<Delivery>>>);

type Delivery = (u64, u8, usize, u64, Option<Vec<u8>>, Option<Vec<u8>>);

impl Observer for Deliveries {
    fn on_phase(&self, _: PhaseEvent) {}

    fn on_log_delivery_with_metadata(
        &self,
        event: modsec::LogDeliveryObservation<'_>,
        metadata: MessageByteMetadata<'_>,
    ) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.occurrence,
            event.rule_id,
            metadata.message_bytes().map(<[u8]>::to_vec),
            metadata.logdata_bytes().map(<[u8]>::to_vec),
        ));
    }
}

#[test]
fn escaped_final_inner_quote_is_retained_in_logdata_and_controls() {
    let deliveries = Deliveries::default();
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@streq GET" "id:78102,phase:1,pass,log,msg:'apple \"pear\"',logdata:'plum \"peach\"'"#,
            "\n",
            r#"SecRule REQUEST_METHOD "@streq GET" "id:78104,phase:1,pass,log"#,
            "\n",
            r#"SecRule REQUEST_METHOD "@streq HEAD" "id:78101,phase:1,pass,log,msg:'apple',logdata:'pear'"#,
            "\n",
            r#"SecRule REQUEST_METHOD "@streq POST" "id:78103,phase:1,pass,nolog,msg:'cherry',logdata:'melon'"#,
        ))
        .unwrap()
        .with_phase_observer(deliveries.clone());

    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 78102);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some(r#"apple \"pear\""#)
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some(r#"plum \"peach\""#)
    );
    assert_eq!(tx.messages()[1].rule_id, 78104);
    assert_eq!(tx.messages()[1].message, None);
    assert_eq!(tx.messages()[1].logdata, None);
    let first_id = tx.observer_transaction_id();
    let first_deliveries = deliveries.0.lock().unwrap().clone();
    assert_eq!(first_deliveries.len(), 2);
    assert_eq!(
        first_deliveries[0],
        (
            first_id,
            1,
            0,
            78102,
            Some(br#"apple \"pear\""#.to_vec()),
            Some(br#"plum \"peach\""#.to_vec()),
        )
    );
    assert_eq!(first_deliveries[1], (first_id, 1, 1, 78104, None, None));

    let mut reused = rules.transaction(Request::new("GET"));
    assert_eq!(reused.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        reused.messages()[0].logdata.as_deref(),
        Some(r#"plum \"peach\""#)
    );
    assert_eq!(reused.messages().len(), 2);

    let mut control = rules.transaction(Request::new("HEAD"));
    assert_eq!(
        control.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(control.messages()[0].logdata.as_deref(), Some("pear"));

    let mut nolog = rules.transaction(Request::new("POST"));
    assert_eq!(nolog.process_request_headers().unwrap(), Outcome::Continue);
    assert!(nolog.messages().is_empty());
    assert_eq!(deliveries.0.lock().unwrap().len(), 5);
}

#[test]
fn unquoted_macro_message_and_escaped_logdata_load_and_expand() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule REQUEST_METHOD "@streq HEAD" "id:895202,phase:1,pass,log,msg:harvest%{REQUEST_METHOD}\"basket,logdata:crate%{REQUEST_METHOD}\"label""#,
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("HEAD"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some(r#"harvestHEAD\"basket"#)
    );
    assert_eq!(
        tx.messages()[0].logdata.as_deref(),
        Some(r#"crateHEAD\"label"#)
    );
}
