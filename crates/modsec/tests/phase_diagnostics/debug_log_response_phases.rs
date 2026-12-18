use modsec::{Engine, Request};
use modsec::{Observer, RuleObservation};
use std::sync::{Arc, Mutex};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn level_four_records_actual_phase_three_and_four_evaluator_results() {
    let directory = std::env::temp_dir().join(format!(
        "modsec-debug-response-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let log = directory.join("debug.log");
    let rules = Engine.load(&format!("SecDebugLogLevel 4\nSecDebugLog {}\nSecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_HEADERS:Content-Type \"@streq fruit/apple\" \"id:51911,phase:3,pass,log\"\nSecRule RESPONSE_BODY \"@streq apple\" \"id:51912,phase:4,pass,log\"\n", log.display())).unwrap();
    for (content_type, body) in [
        (Some(b"fruit/apple".as_slice()), Some(b"apple".as_slice())),
        (Some(b"fruit/pear"), Some(b"pear")),
        (None, None),
    ] {
        let headers = content_type.map(|value| {
            [modsec::Header {
                name: b"Content-Type",
                value,
            }]
        });
        let request = Request::new("GET");
        let request = if let Some(headers) = headers.as_ref() {
            request.with_response_headers(headers)
        } else {
            request
        };
        let request = if let Some(body) = body {
            request.with_response_body(body)
        } else {
            request
        };
        let mut tx = rules.transaction(request);
        tx.process_response_headers().unwrap();
        tx.process_response_body().unwrap();
        // Ordinary retained messages are independent of the diagnostic sink.
        assert_eq!(
            tx.messages().len(),
            if body == Some(b"apple".as_slice()) {
                2
            } else {
                0
            }
        );
    }
    let output = fs::read_to_string(&log).unwrap();
    assert!(output.contains("rule_evaluated:phase:3:rule:51911:matched:true"));
    assert!(output.contains("rule_evaluated:phase:3:rule:51911:matched:false"));
    assert!(output.contains("rule_evaluated:phase:4:rule:51912:matched:true"));
    assert!(output.contains("rule_evaluated:phase:4:rule:51912:matched:false"));
    // Transaction IDs are process-wide, so this test's local transactions need
    // not start at one (the companion test also allocates a transaction).
    let transactions: Vec<_> = output
        .lines()
        .filter(|line| line.contains("rule_evaluated:"))
        .filter_map(|line| line.strip_prefix("transaction:"))
        .filter_map(|line| line.split_once(' '))
        .map(|(id, _)| id.to_owned())
        .collect();
    let transactions: Vec<_> = transactions.into_iter().take(6).collect();
    for (index, matched) in [(0, "true"), (2, "false"), (4, "false")] {
        assert!(output.contains(&format!(
            "transaction:{} rule_evaluated:phase:3:rule:51911:matched:{matched}",
            transactions[index]
        )));
        assert!(output.contains(&format!(
            "transaction:{} rule_evaluated:phase:4:rule:51912:matched:{matched}",
            transactions[index]
        )));
    }
    assert_eq!(
        output.matches("rule_evaluated:phase:3:rule:51911:").count(),
        3
    );
    assert_eq!(
        output.matches("rule_evaluated:phase:4:rule:51912:").count(),
        3
    );
    fs::remove_dir_all(directory).unwrap();
}

#[derive(Debug, Clone, Default)]
struct Captured(Arc<Mutex<Vec<RuleCallback>>>);

type RuleCallback = (u64, u8, u64, bool);

impl Observer for Captured {
    fn on_phase(&self, _event: modsec::PhaseEvent) {}

    fn on_rule_context(&self, event: RuleObservation) {
        self.0.lock().unwrap().push((
            event.transaction_id,
            event.phase,
            event.rule.rule_id,
            event.rule.matched,
        ));
    }
}

#[test]
fn diagnostic_level_and_callback_channels_are_independent_for_nolog_match() {
    let directory = std::env::temp_dir().join(format!(
        "modsec-debug-control-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let debug = directory.join("debug.log");
    let source = format!(
        "SecDebugLogLevel 0\nSecDebugLog {}\nSecRuleEngine On\nSecResponseBodyAccess On\nSecRule RESPONSE_HEADERS:Content-Type \"@streq fruit/apple\" \"id:51921,phase:3,pass,nolog\"\n",
        debug.display()
    );
    let callback = Captured::default();
    let rules = Engine
        .load(&source)
        .unwrap()
        .with_phase_observer(callback.clone());

    let headers = [modsec::Header {
        name: b"Content-Type",
        value: b"fruit/apple",
    }];
    let mut fresh = rules.transaction(Request::new("GET").with_response_headers(&headers));
    fresh.process_response_headers().unwrap();
    assert!(
        fresh.messages().is_empty(),
        "nolog must not retain a message"
    );

    let captured = callback.0.lock().unwrap();
    assert_eq!(captured.len(), 1);
    assert_eq!(
        (captured[0].1, captured[0].2, captured[0].3),
        (3, 51921, true)
    );
    assert_ne!(captured[0].0, 0);
    drop(captured);
    assert!(
        !fs::read_to_string(&debug)
            .unwrap()
            .contains("rule_evaluated:")
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn typed_load_error_does_not_affect_fresh_successful_transaction() {
    let error = Engine.load("SecDebugLogLevel apple\n").unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
    let rules = Engine.load(
        "SecDebugLogLevel 0\nSecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:51931,phase:1,pass,nolog\"\n",
    ).unwrap();
    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    assert!(fresh.messages().is_empty());
}
