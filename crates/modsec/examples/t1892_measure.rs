use modsec::{Engine, Request};
use std::{error::Error, fs};
fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::args().nth(1).ok_or("fixture root required")?;
    for name in fs::read_to_string(format!("{root}/cases.txt"))?.lines() {
        println!("CASE\t{name}");
        let source = fs::read_to_string(format!("{root}/{name}.conf"))?;
        let rules = match Engine.load(&source) {
            Ok(r) => {
                println!("LOAD\tOK");
                r
            }
            Err(e) => {
                println!("LOAD\tERROR\t{e:?}");
                continue;
            }
        };
        for i in 0..2 {
            println!("TX\t{i}");
            let request = Request::with_uri(b"GET", b"/fruit").with_protocol(b"HTTP/1.1");
            let mut tx = rules.transaction(request);
            println!("RETURN\tconnection\t{:?}", tx.process_connection()?);
            println!("RETURN\theaders\t{:?}", tx.process_request_headers()?);
            println!("RETURN\tbody\t{:?}", tx.process_request_body()?);
            for m in tx.messages() {
                println!(
                    "MSG\t{}\t{}",
                    m.message.as_deref().unwrap_or(""),
                    m.logdata.as_deref().unwrap_or("")
                );
            }
            println!(
                "TXGET\t{}",
                tx.tx_get("fruit")?
                    .map(|v| String::from_utf8_lossy(v).into_owned())
                    .unwrap_or("<absent>".into())
            );
        }
    }
    Ok(())
}
