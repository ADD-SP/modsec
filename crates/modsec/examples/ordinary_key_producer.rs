//! Ordinary public producer/readback differential, with no opaque consumers.
use modsec::{Engine, Request};
fn main() {
    for mode in ["log", "nolog"] {
        let text = include_str!("../../../verification/ordinary-key-spelling/producer/rules.txt")
            .replace("MODE", mode);
        let rules = Engine.load(&text).unwrap();
        for uri in [
            "/garden?PoT=seedling",
            "/garden?pot=seedling",
            "/garden?PoT=leaf",
        ] {
            let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
            println!("CASE {mode} {uri}");
            println!("outcome={:?}", tx.process_request_headers().unwrap());
            println!(
                "stored={:?}",
                tx.tx_get("label").unwrap().map(String::from_utf8_lossy)
            );
            for m in tx.messages() {
                println!(
                    "{} data={}",
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                );
            }
        }
    }
}
