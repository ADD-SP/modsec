use modsec::{Engine, LogDeliveryObservation, Observer, PhaseEvent, Request};
#[derive(Debug)]
struct Logs;
impl Observer for Logs {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery(&self, e: LogDeliveryObservation<'_>) {
        println!("callback\t{}\t{}", e.message.message.as_deref().unwrap_or(""), e.message.logdata.as_deref().unwrap_or(""));
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1]).unwrap();
    let rules = match Engine.load(&source) {
        Ok(rules) => rules.with_phase_observer(Logs),
        Err(_) => { println!("rejected"); return; }
    };
    println!("accepted");
    let mut tx = rules.transaction(Request::with_uri(b"GET", args[2].as_bytes()));
    let h = tx.process_request_headers().unwrap();
    let b = tx.process_request_body().unwrap();
    println!("phases\t{h:?}\t{b:?}");
    for m in tx.messages() {
        println!("retained\t{}\t{}", m.message.as_deref().unwrap_or(""), m.logdata.as_deref().unwrap_or(""));
    }
    for key in [b"TX:name".as_slice(), b"TX:hits", b"TX:path"] {
        println!("readback\t{}\t{:?}", String::from_utf8_lossy(key), tx.readback(key).unwrap());
    }
}
