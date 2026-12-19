use modsec::{Engine, Header, Outcome, Request};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let rules = Engine.load(&text).unwrap();
    let value = if args.get(2).is_some_and(|arg| arg == "bytes") {
        b"\xff%{TX.fruit}\0".as_slice()
    } else {
        b"%{TX.fruit}".as_slice()
    };
    let headers = [Header {
        name: b"X-Fruit",
        value,
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"GET", b"/fruit")
            .with_remote_addr(b"127.0.0.1")
            .with_headers(&headers),
    );
    match tx.process_request_headers() {
        Ok(Outcome::Continue) => println!("phase1=1"),
        result => println!("phase1={result:?}"),
    }
    for (index, message) in tx.messages().iter().enumerate() {
        println!(
            "{} msg={:?} data={:?}",
            message.rule_id,
            message.message.as_deref().unwrap_or(""),
            message.logdata.as_deref().unwrap_or("")
        );
        println!("bytes={:?}", tx.message_logdata_bytes(index));
    }
}
