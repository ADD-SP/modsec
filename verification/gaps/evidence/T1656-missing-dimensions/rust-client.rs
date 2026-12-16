use modsec::{Engine, Header, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = env::args().collect();
    let source = fs::read_to_string(&a[1])?;
    let rules = match Engine.load(&source) {
        Ok(r) => r,
        Err(e) => {
            println!("load=rejected\nerror={e}\ntyped={e:?}");
            return Ok(());
        }
    };
    println!("load=accepted");
    for row in fs::read_to_string(&a[2])?.lines() {
        let (case, fruit) = row.split_once('\t').ok_or("bad TSV")?;
        let hs = [Header {
            name: b"X-Fruit",
            value: fruit.as_bytes(),
        }];
        let response = [Header {
            name: b"X-Harvest",
            value: fruit.as_bytes(),
        }];
        let request = Request::with_uri(b"GET", b"/label-check")
            .with_protocol(b"HTTP/1.1")
            .with_remote_addr(b"127.0.0.1")
            .with_remote_port(b"1234")
            .with_server_addr(b"127.0.0.1")
            .with_server_port(b"80")
            .with_headers(&hs)
            .with_response_headers(&response)
            .with_response_status(200)
            .with_response_protocol(b"HTTP/1.1");
        let mut tx = rules.transaction(request);
        println!("case={case}");
        let result = (|| -> Result<(), modsec::TransactionError> {
            println!("p1={:?}", tx.process_request_headers()?);
            println!("p2={:?}", tx.process_request_body()?);
            println!("p3={:?}", tx.process_response_headers()?);
            println!("p4={:?}", tx.process_response_body()?);
            println!("p5={:?}", tx.process_logging()?);
            Ok(())
        })();
        println!("transaction={result:?}");
        for m in tx.messages() {
            println!(
                "message={}:{}|{}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        for key in ["trace", "label", "seed", "count", "fruit"] {
            match tx.tx_get(key)? {
                Some(v) => println!("tx={key}:{}", String::from_utf8_lossy(v)),
                None => println!("tx={key}:<absent>"),
            }
        }
    }
    Ok(())
}
