use modsec::{Engine, Header, Outcome, Request};
fn main() {
    let rules = Engine
        .load(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../verification/gaps/NAME-ALL-MATCH-PROJECTION-001/rules.conf"
        )))
        .unwrap();
    let body = std::fs::read(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "verification/gaps/NAME-ALL-MATCH-PROJECTION-001/body.txt".into()),
    )
    .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"multipart/form-data; boundary=garden",
    }];
    for n in 0..2 {
        let mut tx = rules.transaction(
            Request::new("POST")
                .with_headers(&headers)
                .with_request_body(&body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        for message in tx.messages() {
            println!("{n} {}", message.message.as_deref().unwrap());
        }
    }
}
