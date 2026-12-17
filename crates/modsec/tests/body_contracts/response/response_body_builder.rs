use modsec::{Engine, Request, ResponseBodyBuilder};

#[test]
fn assemble_split_response_body_and_attach_once() {
    let rules = Engine
        .load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule RESPONSE_BODY \"@contains apple\" \"id:98202,phase:4,deny,status:409\"")
        .unwrap();
    let mut body = ResponseBodyBuilder::new();
    body.push(b"app");
    body.push(b"");
    body.push(b"le");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_status(200).unwrap();
    tx.attach_response_headers(&[modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }])
    .unwrap();
    tx.attach_response_body(body.as_slice()).unwrap();
    assert_eq!(tx.response_body(), Some(&b"apple"[..]));
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Deny {
            status: 409,
            rule_id: 98202
        }
    );
    assert!(tx.attach_response_body(b"again").is_err());
    assert!(tx.attach_response_body(b"late").is_err());
}

#[test]
fn empty_builder_remains_a_present_body() {
    let body = ResponseBodyBuilder::new();
    assert!(body.is_empty());
    let rules = Engine.load("SecRuleEngine On").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.attach_response_body(body.as_slice()).unwrap();
    assert_eq!(tx.response_body(), Some(&[][..]));
    let mut absent = rules.transaction(Request::new("GET"));
    assert_eq!(absent.response_body(), None);
    assert_eq!(
        absent.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
}

#[test]
fn configured_limit_applies_after_builder_attachment() {
    let rules = Engine.load("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 3\nSecResponseBodyLimitAction ProcessPartial\nSecRule RESPONSE_BODY \"@contains d\" \"id:98203,phase:4,deny,status:418\"").unwrap();
    let mut body = ResponseBodyBuilder::new();
    body.push(b"abc");
    body.push(b"d");
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&[modsec::Header {
        name: b"Content-Type",
        value: b"text/plain",
    }]));
    tx.attach_response_body(body.as_slice()).unwrap();
    assert_eq!(
        tx.process_response_body().unwrap(),
        modsec::Outcome::Continue
    );
}
