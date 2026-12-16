use modsec::{
    Engine, LogDeliveryObservation, Observer, PhaseEvent, Request, RuleObservation, Transaction,
};
use std::{
    collections::BTreeSet,
    error::Error,
    fs,
    sync::{Arc, Mutex},
};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn optional(bytes: Option<&[u8]>) -> String {
    bytes.map(hex).unwrap_or_else(|| "-".into())
}
#[derive(Debug, Clone, Default)]
struct Trace(Arc<Mutex<Vec<String>>>);
impl Observer for Trace {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_rule_context(&self, e: RuleObservation) {
        self.0.lock().unwrap().push(format!(
            "RULE\t{}\t{}\t{}",
            e.phase, e.rule.rule_id, e.rule.matched
        ));
    }
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        self.0.lock().unwrap().push(format!(
            "HOST\t{}\t{}\t{}\t{}\t{}",
            e.phase,
            e.occurrence,
            e.rule_id,
            optional(e.message.message.as_deref().map(str::as_bytes)),
            optional(e.message.logdata.as_deref().map(str::as_bytes))
        ));
    }
}
fn snapshot(
    tx: &Transaction<'_, '_>,
    stage: &str,
    keys: &BTreeSet<String>,
) -> Result<(), Box<dyn Error>> {
    println!("SNAP\t{stage}");
    for key in keys {
        // key is a caller-owned String, borrowed by the public API, never leaked to 'static.
        println!(
            "TXVAL\t{}\t{}",
            hex(key.as_bytes()),
            optional(tx.tx_get(key)?)
        );
    }
    assert_eq!(tx.messages().len(), tx.message_contexts().len());
    for (i, (m, c)) in tx.messages().iter().zip(tx.message_contexts()).enumerate() {
        println!(
            "MESSAGE\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            i,
            c.phase,
            m.rule_id,
            optional(m.message.as_deref().map(str::as_bytes)),
            optional(m.logdata.as_deref().map(str::as_bytes)),
            optional(tx.message_text_bytes(i)),
            optional(tx.message_logdata_bytes(i))
        );
    }
    println!("ENDSNAP"); // Explicit snapshot terminator preserves zero-message cases.
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args()
        .nth(1)
        .ok_or("usage: t1762_observe FIXTURE_ROOT")?;
    let inputs = fs::read_to_string(format!("{root}/inputs.txt"))?;
    let mut paths = fs::read_dir(format!("{root}/rules"))?
        .map(|p| p.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.retain(|p| p.extension().is_some_and(|e| e == "conf"));
    paths.sort();
    assert_eq!(paths.len(), 18);
    let mut keys: BTreeSet<String> = [
        "fruit",
        "hit",
        "later",
        "observed",
        "unexpected",
        "readback",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    for path in &paths {
        let source = fs::read_to_string(path)?;
        for tail in source.split("setvar:TX.").skip(1) {
            keys.insert(
                tail.chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect(),
            );
        }
    }
    assert_eq!(inputs.lines().count(), 8);
    for path in paths {
        let label = path
            .file_stem()
            .ok_or("no stem")?
            .to_str()
            .ok_or("non UTF8")?;
        let trace = Trace::default();
        let rules = Engine
            .load(&fs::read_to_string(&path)?)?
            .with_phase_observer(trace.clone());
        println!("CONFIG\t{label}\tACCEPT");
        for (index, uri) in inputs.lines().enumerate() {
            trace.0.lock().unwrap().clear();
            println!("CASE\t{label}\t{}\t{}", index + 1, hex(uri.as_bytes()));
            let request = Request::with_uri(b"GET", uri.as_bytes())
                .with_protocol(b"1.1")
                .with_remote_addr(b"127.0.0.1")
                .with_remote_port(b"12345")
                .with_server_addr(b"127.0.0.1")
                .with_server_port(b"8080");
            let mut tx = rules.transaction(request);
            snapshot(&tx, "fresh", &keys)?;
            println!("RESULT\tconnection\t{:?}", tx.process_connection());
            // URI metadata is attached by Request: Rust has no processURI phase entry point.
            println!("RESULT\theaders\t{:?}", tx.process_request_headers());
            snapshot(&tx, "headers", &keys)?;
            println!("RESULT\tbody\t{:?}", tx.process_request_body());
            snapshot(&tx, "body", &keys)?;
            for event in trace.0.lock().unwrap().iter() {
                println!("{event}");
            }
            println!("ENDCASE");
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matched_var_host_selectors_are_not_available() {
        let rules = Engine.load("SecRuleEngine On\n").unwrap();
        let tx = rules.transaction(Request::new("GET"));
        for selector in [b"MATCHED_VAR".as_slice(), b"MATCHED_VAR_NAME"] {
            assert!(matches!(
                tx.readback(selector),
                Err(modsec::TransactionReadError::UnsupportedSelector(_))
            ));
        }
    }
    #[test]
    fn absence_and_empty_are_distinct() {
        assert_ne!(optional(None), optional(Some(b"")));
        let rules = Engine.load("SecRuleEngine On\n").unwrap();
        let mut tx = rules.transaction(Request::new("GET"));
        let key = String::from("fruit");
        assert_eq!(tx.tx_get(&key).unwrap(), None);
        tx.tx_set(&key, b"").unwrap();
        assert_eq!(tx.tx_get(&key).unwrap(), Some(b"".as_slice()));
    }
}
