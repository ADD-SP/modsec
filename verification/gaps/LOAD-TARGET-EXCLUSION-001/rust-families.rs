use modsec::{Engine, Header, Request};
fn main() {
    let headers = [
        Header { name: b"apple", value: b"apple" },
        Header { name: b"X-Apple", value: b"red" },
        Header { name: b"X-Pear", value: b"green" },
        Header { name: b"Cookie", value: b"apple=red; pear=green" },
        Header { name: b"Content-Type", value: b"application/x-www-form-urlencoded" },
    ];
    let response = [
        Header { name: b"X-Apple", value: b"red" },
        Header { name: b"X-Pear", value: b"green" },
    ];
    for path in std::env::args().skip(1) {
        println!("CASE {path}");
        let text = std::fs::read_to_string(&path).unwrap();
        match Engine.load(&text) {
            Err(error) => println!("load=error kind={:?} error={error}", error.kind()),
            Ok(rules) => {
                println!("load=ok");
                for fresh in 0..2 {
                    let request = Request::with_uri(b"POST", b"/fruit?apple=red&pear=green")
                        .with_headers(&headers)
                        .with_request_body(b"apple=red&pear=green")
                        .with_response_headers(&response)
                        .with_response_status(200)
                        .with_response_protocol(b"HTTP/1.1");
                    let mut tx = rules.transaction(request);
                    println!("fresh={fresh} headers={:?} body={:?} response={:?} response_body={:?}",
                        tx.process_request_headers(), tx.process_request_body(),
                        tx.process_response_headers(), tx.process_response_body());
                    println!("messages={:?}", tx.messages().iter().map(|message| message.rule_id).collect::<Vec<_>>());
                    println!("readback={:?}", tx.readback(b"TX:hit"));
                    for message in tx.messages() { println!("message={message:?}"); }
                }
            }
        }
    }
}
