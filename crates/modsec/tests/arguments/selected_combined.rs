//! Ordinary selected ARGS traversal snapshots from pristine v3.0.17 public APIs.
use modsec::{Engine, Header, LogDeliveryObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
struct Logs(Arc<Mutex<Vec<String>>>);
impl Observer for Logs {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, event: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push(row("callback", event.message));
    }
}

fn row(kind: &str, message: &modsec::RuleMessage) -> String {
    format!(
        "{kind}\t{}\t{}\t{}",
        message.message.as_deref().unwrap_or(""),
        message.logdata.as_deref().unwrap_or(""),
        message
            .tags
            .iter()
            .map(|tag| format!("{tag};"))
            .collect::<String>()
    )
}

#[test]
fn selected_combined_candidates_preserve_reverse_tx_effects_and_captures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/evidence/T2881-selected");
    let fixtures = std::fs::read_to_string(root.join("regression.tsv")).unwrap();
    let mut count = 0;
    for line in fixtures.lines() {
        let fields: Vec<_> = line.splitn(6, '\t').collect();
        assert_eq!(fields.len(), 6);
        let [label, rule, uri, bodyfile, content_type, expected] = fields.as_slice() else {
            unreachable!()
        };
        let logs = Logs::default();
        let source = std::fs::read_to_string(root.join("inputs").join(rule)).unwrap();
        let rules = Engine
            .load(&source)
            .unwrap()
            .with_phase_observer(logs.clone());
        let body = std::fs::read(root.join("inputs").join(bodyfile)).unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: content_type.as_bytes(),
        }];
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", uri.as_bytes())
                .with_headers(&headers)
                .with_request_body(&body),
        );
        assert_eq!(
            tx.process_request_headers().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(
            tx.process_response_headers().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(
            tx.process_response_body().unwrap(),
            Outcome::Continue,
            "{label}"
        );
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue, "{label}");
        let mut actual = logs.0.lock().unwrap().clone();
        actual.extend(tx.messages().iter().map(|message| row("retained", message)));
        assert_eq!(actual.join("\n"), expected.replace("\\n", "\n"), "{label}");
        // Host reads independently agree with the final TX witness in the log.
        if let Some(later) = tx
            .messages()
            .iter()
            .find(|m| m.message.as_deref() == Some("later"))
        {
            let path = later.logdata.as_deref().unwrap().split('|').nth(2).unwrap();
            let read = tx.readback(b"TX:path").unwrap().unwrap_or_default();
            assert_eq!(
                read.first().map_or(&[][..], |v| v.bytes.as_ref()),
                path.as_bytes(),
                "{label}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 108, "all original snapshots must execute");
}

#[test]
fn selected_combined_invalid_regex_then_fresh_transaction() {
    assert!(
        Engine
            .load("SecRule ARGS:json.apple \"@rx [\" \"id:288120,phase:2,pass\"\n")
            .is_err()
    );
    let rules = Engine.load("SecRule ARGS:json.apple \"@rx (.+)\" \"id:288121,phase:1,pass,capture,setvar:tx.path=%{TX.1}\"\n").unwrap();
    let mut tx = rules.transaction(Request::with_uri(
        b"GET",
        b"/grove?json.apple=pear&json.apple=lime",
    ));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.readback(b"TX:path").unwrap().unwrap()[0].bytes.as_ref(),
        b"pear"
    );
    let mut empty = rules.transaction(Request::with_uri(b"GET", b"/grove"));
    assert_eq!(empty.process_request_headers().unwrap(), Outcome::Continue);
    assert!(empty.readback(b"TX:path").unwrap().is_none());
    assert!(empty.readback(b"TX:1").unwrap().is_none());
}
