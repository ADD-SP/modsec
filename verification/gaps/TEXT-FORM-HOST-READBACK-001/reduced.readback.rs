use modsec::{Engine, Header, Outcome, Request};
fn main() {
    let rules = Engine.load(include_str!("/tmp/t2557/rules.conf")).unwrap();
    let body = include_bytes!("/tmp/t2557/body.txt");
    let headers = [Header { name: b"Content-Type", value: b"multipart/form-data; boundary=herbs" }];
    for n in 0..3 {
        let request = Request::new("POST").with_headers(&headers);
        let request = if n == 1 { request } else { request.with_request_body(body) };
        let mut tx = rules.transaction(request);
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        for m in tx.messages() { println!("{} {}", n, m.message.as_deref().unwrap_or("")); }
    }
}
