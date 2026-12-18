use modsec::{Engine, Header, MessageObservation, Observer, Outcome, PhaseEvent, Request};
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug, Default)]
struct Delivery(Arc<Mutex<Vec<String>>>);
impl Observer for Delivery {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message(&self, event: MessageObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "D|{}|{}|{}|{}",
            event.message.rule_id,
            event.message.message.as_deref().unwrap_or(""),
            event.message.logdata.as_deref().unwrap_or(""),
            event.message.tags.join(",")
        ));
    }
}
/// Replay local ordinary response fixtures and check phase results and TX readback.
pub fn replay(source: &str, input: &str) -> String {
    let delivery = Delivery::default();
    let rules = Engine
        .load(source)
        .unwrap()
        .with_phase_observer(delivery.clone());
    let mut records = vec!["LOAD".to_owned()];
    for (index, row) in input.lines().enumerate() {
        let mut columns = row.splitn(3, '\t');
        let mode = columns.next().unwrap();
        let label = columns.next().unwrap();
        let fields = columns.next().unwrap();
        records.push(format!("T|{index}|{mode}|{label}"));
        let mut headers = vec![Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        headers.extend(
            fields
                .split('\t')
                .filter_map(|field| field.split_once(':'))
                .map(|(name, value)| Header {
                    name: name.as_bytes(),
                    value: value.as_bytes(),
                }),
        );
        let mut tx = rules.transaction(
            Request::with_uri(b"GET", b"/garden")
                .with_response_status(200)
                .with_response_protocol(b"HTTP/1.1")
                .with_response_body(b"garden pear"),
        );
        if mode == "pre" {
            tx.attach_response_headers(&headers).unwrap();
        }
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if mode == "between" {
            tx.attach_response_headers(&headers).unwrap();
        }
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        if mode == "late" {
            tx.attach_response_headers(&headers).unwrap();
        }
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        records.extend(delivery.0.lock().unwrap().drain(..));
        for m in tx.messages() {
            records.push(format!(
                "R|{}|{}|{}|{}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or(""),
                m.tags.join(",")
            ));
        }
        // Read rules expose the produced TX values in the independently compared
        // native stream. Check the public getter too, including absent predicates.
        for phase in 1..=4 {
            for key in ["count", "pear", "literal", "total"] {
                let name = format!("read-{key}-{phase}");
                let observed = tx
                    .messages()
                    .iter()
                    .find(|m| m.message.as_deref() == Some(&name))
                    .and_then(|m| m.logdata.as_deref());
                let selector = format!("TX:{key}{phase}");
                let values = tx
                    .readback(selector.as_bytes())
                    .unwrap()
                    .unwrap_or_default();
                assert_eq!(
                    values.first().map(|v| v.bytes.as_ref()),
                    observed.map(str::as_bytes),
                    "{mode}/{label}/{name}"
                );
            }
        }
    }
    records.join("\n") + "\n"
}
