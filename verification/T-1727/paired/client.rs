use modsec::{Engine, Header, Request, Transaction};
use std::{error::Error, fs};
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(s: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    (0..s.len())
        .step_by(2)
        .map(|n| Ok(u8::from_str_radix(&s[n..n + 2], 16)?))
        .collect()
}
fn snapshot(tx: &Transaction<'_, '_>, stage: &str) -> Result<(), Box<dyn Error>> {
    let value = tx.readback(b"RESPONSE_CONTENT_TYPE")?;
    let scalar = value.as_ref().and_then(|v| v.first());
    println!(
        "snapshot={stage} scalar_present={} scalar={}",
        u8::from(scalar.is_some()),
        scalar.map(|v| hex(v.bytes.as_ref())).unwrap_or_default()
    );
    println!("host_headers_count={:?}", tx.response_headers_count());
    if let Some(headers) = tx.response_headers() {
        for h in headers {
            println!("host_header={} value={}", hex(h.name), hex(h.value));
        }
    }
    for key in ["p1", "p2", "p3", "p5"] {
        let v = tx.tx_get(key)?;
        println!(
            "tx={key} present={} value={}",
            u8::from(v.is_some()),
            v.map(hex).unwrap_or_default()
        );
    }
    for (i, m) in tx.messages().iter().enumerate() {
        println!(
            "message={} msg={} data={}",
            m.rule_id,
            hex(m.message.as_deref().unwrap_or_default().as_bytes()),
            hex(m.logdata.as_deref().unwrap_or_default().as_bytes())
        );
        println!(
            "message_bytes={} msg={} data={}",
            m.rule_id,
            hex(tx.message_text_bytes(i).unwrap_or_default()),
            hex(tx.message_logdata_bytes(i).unwrap_or_default())
        );
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    let source = fs::read_to_string(&args[1])?;
    let rules = Engine.load(&source)?;
    println!("load=accepted");
    for line in fs::read_to_string(&args[2])?.lines() {
        let f: Vec<_> = line.split('\t').collect();
        let mut owned = Vec::new();
        if f[2] != "-" {
            for h in f[2].split(',') {
                let (n, v) = h.split_once(':').ok_or("bad fixture")?;
                owned.push((unhex(n)?, unhex(v)?));
            }
        }
        let headers: Vec<_> = owned
            .iter()
            .map(|(n, v)| Header { name: n, value: v })
            .collect();
        let request = Request::with_uri(b"GET", b"/palette")
            .with_protocol(b"HTTP/1.1")
            .with_request_line(b"GET /palette HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80");
        let mut tx = rules.transaction(request);
        println!("case={}", f[0]);
        println!(
            "request_method={} uri={} protocol={} request_line={} remote_addr={} remote_port={} server_addr={} server_port={}",
            hex(tx.method()),
            hex(tx.uri()),
            hex(tx.protocol().unwrap_or_default()),
            hex(tx.request_line().unwrap_or_default()),
            hex(tx.remote_addr().unwrap_or_default()),
            hex(tx.remote_port().unwrap_or_default()),
            hex(tx.server_addr().unwrap_or_default()),
            hex(tx.server_port().unwrap_or_default())
        );
        snapshot(&tx, "initial")?;
        for (phase, timing) in [
            (1, "before1"),
            (2, "between1_2"),
            (3, "after2"),
            (5, "never"),
        ] {
            if f[1] == timing {
                println!("attachment={:?}", tx.attach_response_headers(&headers));
                snapshot(&tx, "after-attachment")?;
            }
            if phase == 3 {
                println!("response_status={:?}", tx.attach_response_status(200));
                println!(
                    "response_protocol={:?}",
                    tx.attach_response_protocol(b"HTTP/1.1")
                );
            }
            let result = match phase {
                1 => tx.process_request_headers(),
                2 => tx.process_request_body(),
                3 => tx.process_response_headers(),
                5 => tx.process_logging(),
                _ => unreachable!(),
            };
            println!("p{phase}={result:?}");
            snapshot(&tx, &format!("after{phase}"))?;
        }
    }
    Ok(())
}
