//! Local public-API replay client; never sends traffic or opens fixture resources.
use modsec::{Engine, Header, Request};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        return Err("expected rules path and synthetic header value".into());
    }
    let source = std::fs::read_to_string(&args[1])?;
    let rules = match Engine.load(&source) {
        Ok(rules) => rules,
        Err(error) => {
            println!("load=error:{error:?}");
            return Ok(());
        }
    };
    println!("load=ok");
    let headers = [
        Header {
            name: b"X-Label",
            value: args[2].as_bytes(),
        },
        Header {
            name: b"Cookie",
            value: args[2].as_bytes(),
        },
    ];
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit").with_headers(&headers));
    for phase in ["headers", "body"] {
        let result = if phase == "headers" {
            tx.process_request_headers()
        } else {
            tx.process_request_body()
        };
        println!("{phase}={result:?}");
        if result.is_err() {
            return Ok(());
        }
    }
    for message in tx.messages() {
        println!("message={}", message.logdata.as_deref().unwrap_or_default());
    }
    Ok(())
}
