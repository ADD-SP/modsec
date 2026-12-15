use modsec::{Engine, Request, ResponseBodyBuilder};

#[test]
fn assemble_split_response_body_and_attach_once() {
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule TX:ANOMALY_SCORE \"@gt 0\" \"id:98201,phase:4,deny,status:409\"\nSecRule RESPONSE_BODY \"@contains apple\" \"id:98202,phase:4,deny,status:409\"")
        .unwrap();
    let mut body = ResponseBodyBuilder::new();
    body.push(b"app");
    body.push(b"");
    body.push(b"le");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_status(200).unwrap();
    tx.attach_response_body(body.as_slice()).unwrap();
    assert_eq!(tx.response_body(), Some(&b"apple"[..]));
    assert!(tx.process_response_body().is_ok());
    assert!(tx.attach_response_body(b"again").is_err());
}

#[test]
fn empty_builder_remains_a_present_body() {
    let body = ResponseBodyBuilder::new();
    assert!(body.is_empty());
    let rules = Engine.load("SecRuleEngine On").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_body(body.as_slice()).unwrap();
    assert_eq!(tx.response_body(), Some(&[][..]));
}
