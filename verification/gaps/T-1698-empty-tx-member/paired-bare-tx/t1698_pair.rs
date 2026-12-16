use modsec::{Engine, Request, Transaction};
use std::{env, fs};

fn readback(tx: &Transaction<'_, '_>, phase: &str) {
    // Host invalid-name errors remain explicit; they are not mapped to absence.
    for key in ["", "TX.", "fruit", "seed"] {
        match tx.tx_get(key) {
            Ok(v) => println!("readback {phase} key={key:?} present={} value={:?}",
                u8::from(v.is_some()), String::from_utf8_lossy(v.unwrap_or_default())),
            Err(e) => println!("readback {phase} key={key:?} error={e:?}"),
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 { return Err("usage: t1698_pair RULES INPUT".into()); }
    let source = fs::read_to_string(&args[1])?;
    let rules = match Engine.load(&source) {
        Ok(rules) => { println!("load=ok"); rules },
        Err(e) => { println!("load=error error={e:?}"); return Err(e.into()); }
    };
    let input = fs::read_to_string(&args[2])?;
    for (i, line) in input.lines().enumerate() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() != 3 { return Err("input must be METHOD URI VERSION".into()); }
        let (method, uri, version) = (fields[0], fields[1], fields[2]);
        println!("transaction={} method={method} uri={uri} version={version}", i+1);
        // Rust has no processURI stage: request construction is the public equivalent.
        let request = Request::with_uri(method.as_bytes(), uri.as_bytes())
            .with_protocol(version.as_bytes());
        let mut tx = rules.transaction(request);
        readback(&tx, "fresh");
        println!("requestConstruction=ok no-separate-processURI-api");
        println!("processRequestHeaders={:?}", tx.process_request_headers());
        for (order, m) in tx.messages().iter().enumerate() {
            println!("message order={} id={} msg={:?} data={:?}", order+1,
                m.rule_id, m.message.as_deref().unwrap_or_default(),
                m.logdata.as_deref().unwrap_or_default());
        }
        readback(&tx, "after-request-headers");
    }
    Ok(())
}
