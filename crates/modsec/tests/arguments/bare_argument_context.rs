//! Original v3.0.17 public-client snapshots, not inferred candidate order.
use modsec::{Engine, Header, LogDeliveryObservation, Observer, Outcome, Request};
use std::sync::{Arc, Mutex};

type Rows = Vec<(String, String, String)>;

#[derive(Debug)]
struct Logs(Arc<Mutex<Rows>>);
impl Observer for Logs {
    fn on_phase(&self, _: modsec::PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push((
            event.message.message.clone().unwrap_or_default(),
            event.message.logdata.clone().unwrap_or_default(),
            event
                .message
                .tags
                .iter()
                .map(|tag| format!("{tag};"))
                .collect(),
        ));
    }
}

#[test]
fn bare_argument_context_uses_physical_family_and_source_group() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/evidence/T2804-argument-context");
    // Native-only snapshots: full callback and retained rows, including TX witnesses.
    let snapshot =
        include_str!("../../../../verification/evidence/T2804-argument-context/regression.tsv");
    assert_snapshots(
        &root,
        snapshot,
        &[
            "get_lower",
            "post_lower",
            "get1",
            "get2",
            "get3",
            "get5",
            "get_capture",
            "get_upper",
            "get_message",
            "get_noactions",
            "get_onehit",
            "post1",
            "post2",
            "post3",
            "post5",
            "post_capture",
            "post_upper",
            "post_message",
            "post_noactions",
            "post_onehit",
        ],
        500,
    );
}

#[test]
fn bare_combined_argument_context_and_tx_replay_share_source_groups() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/evidence/T2826-combined-args");
    let snapshot =
        include_str!("../../../../verification/evidence/T2826-combined-args/regression.tsv");
    assert_snapshots(
        &root,
        snapshot,
        &[
            "phase1",
            "phase2",
            "phase3",
            "phase5",
            "lower",
            "capture",
            "upper_capture",
            "capture_noactions",
            "upper",
            "message",
            "noactions",
            "onehit",
            "contains",
        ],
        182,
    );
}

fn assert_snapshots(root: &std::path::Path, snapshot: &str, variants: &[&str], count: usize) {
    let fixtures: Vec<_> = snapshot
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .collect();
    assert_eq!(fixtures.len(), count);
    for &variant in variants {
        let source =
            std::fs::read_to_string(root.join("inputs").join(format!("{variant}.conf"))).unwrap();
        let observed = Arc::new(Mutex::new(Vec::new()));
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(Logs(observed.clone()));
        for fixture in fixtures.iter().filter(|fields| fields[0] == variant) {
            assert_eq!(fixture.len(), 10);
            observed.lock().unwrap().clear();
            let body = std::fs::read(root.join(fixture[1])).unwrap();
            let headers = [Header {
                name: b"Content-Type",
                value: fixture[3].as_bytes(),
            }];
            let mut tx = rules.transaction(
                Request::with_uri(b"POST", fixture[2].as_bytes())
                    .with_headers(&headers)
                    .with_request_body(&body),
            );
            assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
            assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
            let mut expected = Vec::new();
            for fields in fixture[4..].as_chunks::<3>().0 {
                if !fields[0].is_empty() {
                    expected.push((
                        fields[0].to_owned(),
                        fields[1].to_owned(),
                        fields[2].to_owned(),
                    ));
                }
            }
            let retained: Rows = tx
                .messages()
                .iter()
                .map(|message| {
                    (
                        message.message.clone().unwrap_or_default(),
                        message.logdata.clone().unwrap_or_default(),
                        message.tags.iter().map(|tag| format!("{tag};")).collect(),
                    )
                })
                .collect();
            assert_eq!(retained, expected, "{variant}: {}", fixture[1]);
            assert_eq!(
                *observed.lock().unwrap(),
                expected,
                "callback {variant}: {}",
                fixture[1]
            );
        }
    }
}

#[test]
fn invalid_bare_form_regex_is_rejected_and_fresh_rules_still_load() {
    for family in ["ARGS", "ARGS_POST"] {
        assert!(
            Engine
                .load(&format!(
                    "SecRule {family} \"@rx [\" \"id:278290,phase:2,pass,log\"\n"
                ))
                .is_err()
        );
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecRule {family} \"@rx .+\" \"id:278291,phase:2,pass,log\"\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/empty"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert!(tx.messages().is_empty());
    }
}

#[test]
fn bare_combined_args_projected_tx_reaches_native_detectors() {
    // All subjects are inert local data. Negated detectors provide a visible
    // witness that each subsequent TX subject was evaluated by the native path.
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecRequestBodyAccess On\n",
            "SecRule ARGS \"@rx ^(.*)$\" \"id:278292,phase:2,pass,nolog,capture,setvar:'tx.projected=%{MATCHED_VAR}'\"\n",
            "SecRule TX:projected \"!@detectSQLi\" \"id:278293,phase:2,pass,log,msg:'projected-sqli',logdata:'%{MATCHED_VAR}'\"\n",
            "SecRule TX:1 \"!@detectXSS\" \"id:278294,phase:2,pass,log,msg:'capture-xss',logdata:'%{MATCHED_VAR}'\"\n",
            "SecRule TX:projected \"!@detectXSS\" \"id:278295,phase:2,pass,log,msg:'projected-xss'\"\n",
            "SecRule TX:1 \"!@detectSQLi\" \"id:278296,phase:2,pass,log,msg:'capture-sqli'\"\n",
        ))
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    for tail in ["berry".to_owned(), String::new(), "b".repeat(4096)] {
        // c repeats around d: source grouping ends at d, not physical-last c.
        let body = format!("c=plum&d={tail}&c=melon");
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/local?a=apple&b=pear&a=peach")
                .with_headers(&headers)
                .with_request_body(body.as_bytes()),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[0].message.as_deref(), Some("projected-sqli"));
        assert_eq!(messages[1].message.as_deref(), Some("capture-xss"));
        assert_eq!(messages[0].logdata.as_deref(), Some(tail.as_str()));
        assert_eq!(messages[1].logdata.as_deref(), Some(tail.as_str()));
        assert_eq!(messages[2].message.as_deref(), Some("projected-xss"));
        assert_eq!(messages[3].message.as_deref(), Some("capture-sqli"));
    }
}
