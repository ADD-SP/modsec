use modsec::{Engine, Header, Request, Transaction};
use std::{error::Error, fs};
fn snapshot(tx: &Transaction<'_, '_>, phase: &str, keys: &str) -> Result<(), Box<dyn Error>> {
    println!("SNAPSHOT\t{phase}");
    for m in tx.messages() {
        println!(
            "MESSAGE\t{}\t{}\t{}",
            m.rule_id,
            m.message.as_deref().unwrap_or(""),
            m.logdata.as_deref().unwrap_or("")
        );
    }
    for key in keys.lines() {
        println!(
            "TX\t{key}\t{}",
            tx.tx_get(key)?
                .map(String::from_utf8_lossy)
                .map(|v| v.into_owned())
                .unwrap_or("<absent>".into())
        );
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("usage: replay RULES INPUTS KEYS".into());
    }
    let text = fs::read_to_string(&args[1])?;
    let inputs = fs::read_to_string(&args[2])?;
    let keys = fs::read_to_string(&args[3])?;
    let rules = match Engine.load(&text) {
        Ok(r) => {
            println!("LOAD\tOK");
            r
        }
        Err(e) => {
            println!("LOAD\tERROR\t{e:?}");
            return Err(e.into());
        }
    };
    for row in inputs.lines() {
        let f: Vec<_> = row.split('\t').collect();
        if f.len() != 4 {
            return Err("bad input row".into());
        }
        println!("INPUT\t{row}");
        let headers = [Header {
            name: b"Content-Type",
            value: b"application/x-www-form-urlencoded",
        }];
        let request = Request::with_uri(f[1].as_bytes(), f[2].as_bytes())
            .with_protocol(b"HTTP/1.1")
            .with_headers(&headers)
            .with_request_body(f[3].as_bytes())
            .with_response_status(200)
            .with_response_protocol(b"HTTP/1.1");
        let mut tx = rules.transaction(request);
        println!("RETURN\tconnection\t{:?}", tx.process_connection()?);
        println!(
            "RETURN\trequest-headers\t{:?}",
            tx.process_request_headers()?
        );
        snapshot(&tx, "request-headers", &keys)?;
        println!("RETURN\trequest-body\t{:?}", tx.process_request_body()?);
        snapshot(&tx, "request-body", &keys)?;
        println!(
            "RETURN\tresponse-headers\t{:?}",
            tx.process_response_headers()?
        );
        println!("RETURN\tresponse-body\t{:?}", tx.process_response_body()?);
        println!("RETURN\tlogging\t{:?}", tx.process_logging()?);
        snapshot(&tx, "logging", &keys)?;
    }
    Ok(())
}
