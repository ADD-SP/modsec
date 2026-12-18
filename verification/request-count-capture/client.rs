use modsec::{Engine, MessageByteMetadata, MessageObservation, Observer, PhaseEvent, Request};
#[derive(Debug)]
struct Logs;
impl Observer for Logs {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_message_with_metadata(&self, e: MessageObservation<'_>, _: MessageByteMetadata<'_>) {
        println!(
            "CALL|{}|{}|{}",
            e.message.rule_id,
            e.message.message.as_deref().unwrap_or(""),
            e.message.logdata.as_deref().unwrap_or("")
        );
    }
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[1]).unwrap();
    let rules = match Engine.load(&text) {
        Ok(r) => r.with_phase_observer(Logs),
        Err(e) => {
            println!("LOAD|ERR|{e}");
            return;
        }
    };
    println!("LOAD|OK");
    let mut seen = std::collections::HashSet::new();
    for (i, uri) in a[2..].iter().enumerate() {
        println!("TX|{i}|{uri}");
        let form = std::env::var_os("FORM").is_some();
        let headers = [modsec::Header { name: b"Content-Type", value: b"application/x-www-form-urlencoded" }];
        let body = uri.split_once('?').map_or("", |(_, b)| b);
        let request = if form {
            Request::with_uri(b"POST", b"/f").with_headers(&headers).with_request_body(body.as_bytes())
        } else { Request::with_uri(b"GET", uri.as_bytes()) };
        let mut t = rules.transaction(request);
        let token = t.observer_transaction_id();
        assert!(seen.insert(token));
        println!("P1|{:?}", t.process_request_headers());
        println!("P2|{:?}", t.process_request_body());
        for (m, c) in t.messages().iter().zip(t.message_contexts()) {
            assert_eq!(c.transaction_id, token);
            println!(
                "KEEP|{}|{}|{}|{}",
                c.phase,
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        for (m, c) in t.messages().iter().zip(t.message_contexts()) {
            let sev = match m.message_severity() {
                modsec::Severity::Numeric(n) => n,
                _ => -99,
            };
            println!(
                "META|{}|{}|{}|{}",
                c.phase,
                m.rule_id,
                sev,
                m.tags.iter().map(|s| format!("{s},")).collect::<String>()
            );
        }
        for k in ["0", "1", "2", "count", "last", "walk", "snap"] {
            println!(
                "TXREAD|{k}|{}",
                String::from_utf8_lossy(t.tx_get(k).unwrap().unwrap_or(b""))
            );
        }
        println!("IDENTITY|OWNED");
    }
}
