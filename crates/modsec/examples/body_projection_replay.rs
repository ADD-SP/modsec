//! Replay the inert public-API body selector fixtures in verification/body-projection.
use modsec::{Engine, Header, Request};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 6 && !(args.len() == 7 && args[6] == "--skip-request-body") {
        return Err("usage: body_projection_replay CONFIG REQUEST_MIME RESPONSE_MIME REQUEST_BODY RESPONSE_BODY".into());
    }
    let rules = match Engine.load(&fs::read_to_string(&args[1])?) {
        Ok(rules) => rules,
        Err(error) => {
            println!("load=error {error}");
            return Ok(());
        }
    };
    println!("load=ok");
    let req_headers = [Header {
        name: b"Content-Type",
        value: args[2].as_bytes(),
    }];
    let res_headers = [Header {
        name: b"Content-Type",
        value: args[3].as_bytes(),
    }];
    let mut tx =
        rules.transaction(Request::with_uri(b"POST", b"/fruit").with_headers(&req_headers));
    let p1 = tx.process_request_headers();
    report(&tx, "p1", &p1);
    tx.set_request_body(args[4].as_bytes())?;
    if args.len() == 6 {
        let p2 = tx.process_request_body();
        report(&tx, "p2", &p2);
    }
    tx.attach_response_headers(&res_headers)?;
    let p3 = tx.process_response_headers();
    report(&tx, "p3", &p3);
    let append = tx.submit_response_body(args[5].as_bytes());
    report(&tx, "append-response", &append);
    let p4 = tx.process_response_body();
    report(&tx, "p4", &p4);
    let p5 = tx.process_logging();
    report(&tx, "p5", &p5);
    Ok(())
}
fn report(tx: &modsec::Transaction<'_, '_>, stage: &str, result: &impl std::fmt::Debug) {
    println!(
        "{stage} result={result:?} messages={:?} request-readback={:?} response-readback={:?}",
        tx.messages()
            .iter()
            .map(|m| m.message.as_deref())
            .collect::<Vec<_>>(),
        tx.readback(b"REQUEST_BODY"),
        tx.readback(b"RESPONSE_BODY")
    );
}
