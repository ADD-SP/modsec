use modsec::{Engine, Header, Request};
use std::{env, fs};
fn view(tx: &modsec::Transaction<'_, '_>, id: &str, stage: &str) {
    println!("VIEW\t{id}\t{stage}\t{}", tx.messages().len());
    for m in tx.messages() {
        println!(
            "MESSAGES\t{id}\t{stage}\t{}\t{}\t{}\t{:?}",
            m.rule_id,
            m.message.as_deref().unwrap_or(""),
            m.logdata.as_deref().unwrap_or(""),
            m.audit_logging
        );
    }
    for m in tx.retained_messages() {
        println!(
            "RETAINED\t{id}\t{stage}\t{}\t{}\t{}",
            m.rule_id,
            m.message.as_deref().unwrap_or(""),
            m.logdata.as_deref().unwrap_or("")
        );
    }
    for (m, v) in tx.message_visibility() {
        println!(
            "VISIBILITY\t{id}\t{stage}\t{}\t{}\t{}",
            m.rule_id, v.server_log, v.audit_retained
        );
    }
    for key in ["p1", "p5"] {
        println!(
            "TX\t{id}\t{stage}\t{key}\t{}",
            tx.tx_get(key)
                .unwrap()
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or("-".into())
        );
    }
    if let Some(r) = tx.finalized_audit_record() {
        for s in r.sections {
            if let Some(ms) = s.messages {
                for m in ms {
                    println!("HOST-H\t{id}\t{stage}\t{}", m.rule_id);
                }
            }
        }
    }
    println!(
        "SELECTED\t{id}\t{stage}\t{:?}\t{}",
        tx.audit_decision(),
        tx.finalized_audit_record().is_some()
    );
}
fn main() {
    let a: Vec<_> = env::args().collect();
    let (dir, mode, input) = (&a[1], &a[2], &a[3]);
    let rules = Engine
        .load(&fs::read_to_string(format!("{dir}/{mode}.conf")).unwrap())
        .unwrap();
    println!("LOAD\taccepted");
    for line in fs::read_to_string(format!("{dir}/{input}"))
        .unwrap()
        .lines()
    {
        let f: Vec<_> = line.split('\t').collect();
        let (id, method, uri, fruit) = (f[0], f[1], f[2], f[3]);
        let h = [
            Header {
                name: b"Host",
                value: b"fruit.invalid",
            },
            Header {
                name: b"X-Harvest",
                value: fruit.as_bytes(),
            },
        ];
        let req = Request::with_uri(method.as_bytes(), uri.as_bytes())
            .with_headers(&h)
            .with_protocol(b"HTTP/1.1")
            .with_unique_id(id.as_bytes())
            .with_remote_addr(b"198.51.100.61")
            .with_remote_port(b"7257")
            .with_server_addr(b"198.51.100.62")
            .with_server_port(b"8097");
        let mut tx = rules.transaction(req);
        println!(
            "PHASE\t{id}\tp1\t{:?}\t{:?}",
            tx.process_connection(),
            tx.process_request_headers()
        );
        view(&tx, id, "p1");
        let rb = tx.process_request_body();
        let response = [Header {
            name: b"Content-Type",
            value: b"text/plain",
        }];
        tx.attach_response_headers(&response).unwrap();
        tx.attach_response_status(202).unwrap();
        tx.attach_response_protocol(b"HTTP/1.1").unwrap();
        println!(
            "PHASE\t{id}\tlater\t{rb:?}\t{:?}\t{:?}",
            tx.process_response_headers(),
            tx.process_response_body()
        );
        for call in 1..=3 {
            let stage = format!("p5-{call}");
            let r = if call == 1 {
                tx.process_logging()
            } else {
                tx.re_evaluate_logging()
            };
            println!("PHASE\t{id}\t{stage}\t{r:?}");
            view(&tx, id, &stage);
        }
    }
}
