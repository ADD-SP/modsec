use modsec::{Engine, Header, Request};
use std::{env, error::Error, fs};
fn main() -> Result<(), Box<dyn Error>> {
    let root = env::args().nth(1).ok_or("root")?;
    for name in fs::read_to_string(format!("{root}/configs.txt"))?.lines() {
        let rules = match Engine.load(&fs::read_to_string(format!("{root}/{name}.conf"))?) {
            Ok(r) => { println!("LOAD\t{name}\taccepted"); r },
            Err(e) => { println!("LOAD\t{name}\trejected\t{e:?}"); continue; }
        };
        for line in fs::read_to_string(format!("{root}/cases.tsv"))?.lines() {
            let c: Vec<_> = line.split('\t').collect();
            let (case, method, uri) = (c[0], c[1], c[2]);
            let request_headers = [Header { name: b"Host", value: b"fruit.invalid" }, Header { name: b"Content-Length", value: b"0" }];
            let response_headers = [Header { name: b"Content-Type", value: b"text/plain" }, Header { name: b"Content-Length", value: b"5" }];
            let mut tx = rules.transaction(Request::with_uri(method.as_bytes(), uri.as_bytes()).with_protocol(b"HTTP/1.1").with_headers(&request_headers).with_request_body(b"").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&response_headers));
            for phase in 1..=5 {
                let result = match phase {
                    1 => tx.process_request_headers(),
                    2 => tx.process_request_body(),
                    3 => tx.process_response_headers(),
                    4 => { tx.submit_response_body(b"fruit")?; tx.process_response_body() },
                    _ => tx.process_logging(),
                };
                println!("PHASE\t{name}\t{case}\t{phase}\t{result:?}");
                if result.is_err() { break; }
            }
            for (i, m) in tx.messages().iter().enumerate() {
                println!("MSG\t{name}\t{case}\t{}\t{}\t{}", m.rule_id, m.message.as_deref().unwrap_or(""), String::from_utf8_lossy(tx.message_logdata_bytes(i).unwrap_or_default()));
            }
            println!("HOST\t{name}\t{case}\tkey={:?}\tsavedname={:?}\tsavedvalue={:?}", tx.resource_collection_key(), tx.tx_get("savedname"), tx.tx_get("savedvalue"));
        }
    }
    Ok(())
}
