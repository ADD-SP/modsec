use modsec::{ConfigSource, Engine, Request};
use std::{fs, path::Path};
fn fixture(name: &str) -> String {
    let path =
        Path::new("verification/argument-text-units/native-ordered-evidence/fixtures").join(name);
    fs::read_to_string(path).expect("fixture exists")
}
fn main() {
    let on = fixture("on.conf");
    let before = fixture("before.conf");
    let default = fixture("default.conf");
    let after = fixture("after.conf");
    let units = [
        ConfigSource::new("on.conf", &on),
        ConfigSource::new("before.conf", &before),
        ConfigSource::new("default.conf", &default),
        ConfigSource::new("after.conf", &after),
    ];
    match Engine.load_method_sources(&units) {
        Err(e) => println!("load=error:{e}"),
        Ok(set) => {
            println!("load=ok");
            for (method, uri) in [
                (b"PEAR".as_slice(), b"/fruit?fruit=PEAR".as_slice()),
                (b"PLUM".as_slice(), b"/fruit?fruit=PLUM".as_slice()),
                (b"PEAR".as_slice(), b"/fruit?fruit=PEAR".as_slice()),
            ] {
                let mut tx = set.transaction(Request::with_uri(method, uri));
                let outcome = tx.process_request_headers().unwrap();
                let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
                println!(
                    "method={} uri={} outcome={outcome:?} rule_ids={ids:?}",
                    String::from_utf8_lossy(method),
                    String::from_utf8_lossy(uri)
                );
            }
        }
    }
}
