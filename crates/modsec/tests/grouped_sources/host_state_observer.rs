use modsec::{
    Engine, HostStateChange, HostStateObservation, Observer, Outcome, Request,
    RequestBodyAttachError, RequestBodyBuffer, RequestBodySegments, ResponseAttachmentError,
    TransactionError,
};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Events(Arc<Mutex<Vec<HostStateObservation>>>);

impl Observer for Events {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_host_state(&self, event: HostStateObservation) {
        self.0.lock().unwrap().push(event);
    }
}

#[test]
fn host_commits_report_facts_in_order_and_rejections_do_not_emit() {
    let events = Events::default();
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.attach_response_status(201), Ok(()));
    assert_eq!(tx.attach_response_body(b""), Ok(()));
    assert!(matches!(
        tx.attach_response_body(b"pear"),
        Err(ResponseAttachmentError::AlreadyAttached)
    ));
    assert_eq!(tx.response_status(), Some(201));
    assert_eq!(tx.response_body(), Some(&b""[..]));
    assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.update_response_status(202), Ok(()));
    assert_eq!(tx.update_response_status(202), Ok(()));
    assert_eq!(tx.response_status(), Some(202));

    let events = events.0.lock().unwrap();
    assert_eq!(events.len(), 3);
    assert!(
        events
            .iter()
            .all(|e| e.transaction_id == tx.observer_transaction_id())
    );
    assert_eq!(
        events.iter().map(|e| e.ordinal).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(
        events[0].state,
        HostStateChange::ResponseStatus { status: 201 }
    );
    assert_eq!(
        events[1].state,
        HostStateChange::ResponseBody {
            present: true,
            byte_len: 0
        }
    );
    assert_eq!(
        events[2].state,
        HostStateChange::ResponseStatusUpdated {
            previous: Some(201),
            status: 202
        }
    );
}

#[test]
fn failed_or_wrong_phase_calls_emit_nothing_and_transactions_are_isolated() {
    let events = Events::default();
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.update_response_status(204),
        Err(ResponseAttachmentError::PhaseAlreadyProcessed)
    ));
    assert!(matches!(tx.attach_response_status(99), Ok(()))); // status attachment itself accepts host facts
    let mut another = rules.transaction(Request::new("GET"));
    another.attach_response_body(b"pear").unwrap();
    assert_ne!(
        tx.observer_transaction_id(),
        another.observer_transaction_id()
    );
    let events = events.0.lock().unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].transaction_id, tx.observer_transaction_id());
    assert_eq!(events[1].transaction_id, another.observer_transaction_id());
    assert_eq!(
        events[1].state,
        HostStateChange::ResponseBody {
            present: true,
            byte_len: 4
        }
    );
}

#[test]
fn legacy_observer_implementation_remains_valid() {
    #[derive(Debug)]
    struct Legacy;
    impl Observer for Legacy {
        fn on_phase(&self, _: modsec::PhaseEvent) {}
    }
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(Legacy);
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_body(b"pear").unwrap();
    assert_eq!(tx.response_body(), Some(&b"pear"[..]));
}

#[test]
fn request_body_constructor_input_is_summarized_without_exposing_bytes() {
    let events = Events::default();
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(events.clone());
    let body = b"pear";
    let tx = rules.transaction(Request::new("POST").with_request_body(body));
    assert_eq!(tx.request_body(), Some(&body[..]));
    let events = events.0.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].transaction_id, tx.observer_transaction_id());
    assert_eq!(
        events[0].state,
        HostStateChange::RequestBody {
            present: true,
            byte_len: body.len()
        }
    );
}

#[test]
fn deferred_request_body_attachment_reports_only_successful_commits() {
    let events = Events::default();
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(events.clone());
    let body = b"pear";
    let mut tx = rules.transaction(Request::new("POST"));

    assert!(matches!(
        tx.set_request_body(body),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::HeadersNotProcessed
        ))
    ));
    assert!(events.0.lock().unwrap().is_empty());
    tx.process_request_headers().unwrap();
    tx.set_request_body(body).unwrap();
    assert_eq!(tx.request_body(), Some(&body[..]));
    assert!(matches!(
        tx.set_request_body(b"again"),
        Err(TransactionError::RequestBodyUnavailable(
            RequestBodyAttachError::AlreadyPresent
        ))
    ));

    let observed = events.0.lock().unwrap();
    assert_eq!(observed.len(), 1);
    assert_eq!(observed[0].transaction_id, tx.observer_transaction_id());
    assert_eq!(observed[0].ordinal, 1);
    assert_eq!(
        observed[0].state,
        HostStateChange::RequestBody {
            present: true,
            byte_len: body.len()
        }
    );
}

#[test]
fn segmented_request_body_completion_reports_attachment() {
    let events = Events::default();
    let rules = Engine
        .load("SecRuleEngine On\n")
        .unwrap()
        .with_phase_observer(events.clone());
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    let mut segments = RequestBodySegments::new();
    segments.append(b"fruit=").unwrap();
    segments.append(b"pear").unwrap();
    let mut storage = RequestBodyBuffer::new();
    tx.set_request_body_segments(&segments, &mut storage)
        .unwrap();
    assert_eq!(tx.request_body(), Some(&b"fruit=pear"[..]));
    let observed = events.0.lock().unwrap();
    assert_eq!(observed.len(), 1);
    assert_eq!(
        observed[0].state,
        HostStateChange::RequestBody {
            present: true,
            byte_len: 10
        }
    );
}
