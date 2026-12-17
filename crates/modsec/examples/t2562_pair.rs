use modsec::{Engine, Header, Request};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rules = match Engine.load(&std::fs::read_to_string(&args[1]).unwrap()) {
        Ok(rules) => rules,
        Err(error) => {
            println!("load-error={error}");
            return;
        }
    };
    for index in 0..2 {
        let headers = [Header {
            name: b"Content-Type",
            value: if index == 0 {
                args[3].as_bytes()
            } else {
                b"application/x-www-form-urlencoded"
            },
        }];
        let mut tx = rules.transaction(
            Request::with_uri(
                b"POST",
                if index == 0 {
                    args[2].as_bytes()
                } else {
                    b"/garden"
                },
            )
            .with_headers(&headers)
            .with_request_body(if index == 0 { args[4].as_bytes() } else { b"" }),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        for message in tx.messages() {
            println!(
                "event={}:{}",
                message.rule_id,
                message.message.as_deref().unwrap_or("")
            );
        }
    }
}
