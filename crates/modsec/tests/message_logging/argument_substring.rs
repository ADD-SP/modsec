use modsec::{Engine, MatchReason, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

type Delivery = (u64, usize, Option<String>);

#[derive(Debug, Default, Clone)]
struct Trace(Arc<Mutex<Vec<Delivery>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery_with_match_reason<'a>(
        &self,
        event: modsec::LogDeliveryObservation<'a>,
        _: modsec::MessageByteMetadata<'a>,
        reason: Option<&'a MatchReason>,
    ) {
        let reference = match reason {
            Some(MatchReason::ArgumentSubstring(facts)) => Some(facts.reference()),
            _ => None,
        };
        self.0
            .lock()
            .unwrap()
            .push((event.transaction_id, event.occurrence, reference));
    }
}

#[test]
fn query_substring_provenance_reaches_retention_and_host_delivery() {
    let trace = Trace::default();
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@contains pear\" \"id:246701,phase:1,pass,log,t:none,msg:'fruit label'\"\n")
        .unwrap().with_phase_observer(trace.clone());
    for (uri, expected, subject) in [
        ("/basket?fruit=pear", "o0,4v18,4", "pear"),
        ("/basket?fruit=ripepearpear", "o4,4v18,12", "ripepearpear"),
        (
            "/basket?fruit=plum&fruit=ripepearpear",
            "o4,4v29,12",
            "ripepearpear",
        ),
        (
            "/basket?fruit=ripepearpear&fruit=plum",
            "o4,4v18,12",
            "ripepearpear",
        ),
    ] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        let Some(MatchReason::ArgumentSubstring(facts)) = tx.message_match_reason(0) else {
            panic!("missing provenance for {uri}");
        };
        println!(
            "URI={uri} REF={} SUBJECT={subject} MESSAGES={}",
            facts.reference(),
            tx.messages().len()
        );
        assert_eq!(facts.reference(), expected);
        assert_eq!(facts.subject, subject.as_bytes());
        assert_eq!(facts.matched_name, b"ARGS_GET:fruit");
        let callbacks = trace.0.lock().unwrap();
        let last = callbacks.last().unwrap();
        assert_eq!(
            last.0,
            tx.message_contexts().first().unwrap().transaction_id
        );
        assert_eq!(last.1, 0);
        assert_eq!(last.2.as_deref(), Some(expected));
        drop(callbacks);
        // Idempotent phase processing does not duplicate provenance/delivery.
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.message_match_reason(1), None);
    }
    assert_eq!(trace.0.lock().unwrap().len(), 4);
    let mut fresh = rules.transaction(Request::with_uri(b"GET", b"/basket?fruit=plum"));
    fresh.process_request_headers().unwrap();
    assert!(fresh.messages().is_empty());
    assert_eq!(fresh.message_match_reason(0), None);
}

#[test]
fn unsupported_provenance_never_fabricates_offsets_or_changes_matches() {
    for (uri, target, actions) in [
        ("/basket?fruit=pear&fruit=pear", "ARGS_GET:fruit", ""),
        ("/basket?fruit=pe%61r", "ARGS_GET:fruit", ""),
        ("/basket?fruit=pear", "ARGS_GET:fruit", ",t:trim"),
        ("/basket?fruit=pear", "ARGS_GET:fruit", ",multiMatch"),
        ("/basket?pear=fruit", "ARGS_GET_NAMES", ""),
    ] {
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains pear\" \"id:246702,phase:1,pass,log{actions}\"\n")).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        tx.process_request_headers().unwrap();
        assert!(!tx.messages().is_empty(), "{uri} {actions}");
        for index in 0..tx.messages().len() {
            assert_eq!(tx.message_match_reason(index), None);
        }
    }
    let rules = Engine.load("SecRuleEngine On\nSecRule ARGS_GET:fruit \"@contains pear\" \"id:246703,phase:1,pass,log\"\n").unwrap();
    let arguments = [modsec::Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/basket?fruit=pear")
            .with_argument_sources(Some(&arguments), None),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.message_match_reason(0), None);
}

#[test]
fn query_provenance_boundaries_and_parser_failure() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule ARGS \"@contains pear\" \"id:246701,phase:1,pass,log,t:none,msg:'fruit label'\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"PATCH", b"/?a=&fruit=pearpear&b="));
    tx.process_request_headers().unwrap();
    let Some(MatchReason::ArgumentSubstring(facts)) = tx.message_match_reason(0) else {
        panic!("missing bare ARGS facts");
    };
    assert_eq!(facts.reference(), "o0,4v17,8");
    for uri in [b"/".as_slice(), b"/?", b"/?fruit="] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().is_empty());
    }
    let huge = format!("/?fruit={}", "a".repeat(1_048_577));
    let mut tx = rules.transaction(Request::with_uri(b"GET", huge.as_bytes()));
    assert!(tx.process_request_headers().is_err());
    assert!(tx.messages().is_empty());
    assert_eq!(tx.message_match_reason(0), None);
}
