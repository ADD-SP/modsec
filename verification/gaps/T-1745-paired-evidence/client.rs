use modsec::{ConfigSource, Engine, LogDeliveryObservation, Observer, PhaseEvent, Request};
use std::{env, fs, sync::{Arc, Mutex}};
#[derive(Debug, Clone, Default)]
struct Host(Arc<Mutex<Vec<(u64, Option<String>, Option<String>)>>>);
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        let row = (e.rule_id, e.message.message.clone(), e.message.logdata.clone());
        println!("HOST id={} msg={:?} data={:?}", row.0, row.1.as_deref().unwrap_or(""), row.2.as_deref().unwrap_or(""));
        self.0.lock().unwrap().push(row);
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let mode = &args[1]; let route = &args[2];
    println!("RUST modsec={} revision={} route={route}", env!("CARGO_PKG_VERSION"), env!("MEASURE_REVISION"));
    let texts: Vec<_> = args[3..].iter().map(fs::read_to_string).collect::<Result<_, _>>()?;
    let units: Vec<_> = args[3..].iter().zip(&texts).map(|(path, text)| {
        let origin = if mode == "shared" { "repeated-fruit.conf" } else { path };
        println!("INPUT path={path:?} origin={origin:?} bytes={}", text.len());
        ConfigSource::new(origin, text)
    }).collect();
    let loaded = match route.as_str() {
        "composed" => Engine.load_method_sources_composed(&units),
        "legacy" => Engine.load_method_sources(&units),
        "stream" => Engine.load_sources(&units),
        _ => return Err("unknown route".into()),
    };
    let rules = match loaded { Ok(rules) => { println!("LOAD accept"); rules }, Err(e) => { println!("LOAD reject display={e} debug={e:?}"); return Ok(()); } };
    for entry in rules.enrolled_rules() {
        if let Some(id) = entry.declared_id {
            println!("RULE id={id} label={:?} origin={:?}", rules.rule_label(id), rules.rule_origin(id));
        }
    }
    let host = Host::default(); let rules = rules.with_phase_observer(host.clone());
    for (i, method) in ["MANGO", "LYCHEE", "GUAVA", "MANGO"].iter().enumerate() {
        host.0.lock().unwrap().clear();
        println!("TX {i} method={method} uri=/fruit?fruit=%20MANGO%20 version=1.1");
        let request = Request::with_uri(method.as_bytes(), b"/fruit?fruit=%20MANGO%20").with_protocol(b"1.1")
            .with_remote_addr(b"127.0.0.1").with_remote_port(b"12345").with_server_addr(b"127.0.0.1").with_server_port(b"80");
        let mut tx = rules.transaction(request);
        println!("CONNECTION {:?}", tx.process_connection()?);
        println!("HEADERS {:?}", tx.process_request_headers()?);
        let seen = host.0.lock().unwrap();
        println!("COUNTS host={} retained={}", seen.len(), tx.messages().len());
        assert_eq!(seen.len(), tx.messages().len());
        for (n, (m, c)) in tx.messages().iter().zip(tx.message_contexts()).enumerate() {
            assert_eq!(seen[n], (m.rule_id, m.message.clone(), m.logdata.clone()));
            let origin = c.origin.as_ref().ok_or("missing message origin")?;
            println!("RETAINED id={} origin={:?} line={} msg={:?} data={:?}", m.rule_id, origin.path, origin.line, m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
            println!("CONTEXT occurrence={n} phase={} decision={:?} status={:?}", c.phase, c.decision, c.status);
        }
    }
    Ok(())
}
