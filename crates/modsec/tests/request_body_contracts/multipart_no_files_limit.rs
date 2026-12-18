use modsec::{Engine, Header, Outcome, Request};

#[test]
fn original_multipart_no_files_limit() {
    let source = include_str!("../../../../verification/T2991/original.rules");
    let body = include_bytes!("../../../../verification/T2991/original.body");
    let rules = Engine.load(source).unwrap();
    assert_eq!(rules.request_body_policy().declared_no_files_limit, Some(80));
    let headers = [Header { name: b"Content-Type", value: b"multipart/form-data; boundary=0000" }];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers).with_request_body(body));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let result = tx.process_request_body().unwrap();
    println!("phase2={result:?} messages={:?}", tx.messages());
    assert_eq!(result, Outcome::Deny { status: 400, rule_id: 200002 });
}
