use modsec::{Engine, Header, Outcome, Request};

fn run(name: &[u8], value: &[u8]) -> Outcome {
    let engine = Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:x-fruit-stand \"@streq apple\" \"id:14650,phase:1,pass,nolog,setvar:TX.seen=%{MATCHED_VAR_NAME}\"\nSecRule TX:seen \"@streq REQUEST_HEADERS:X-Fruit-Stand\" \"id:14651,phase:1,deny,status:451\"\n").unwrap();
    let headers = [Header { name, value }];
    let mut tx = engine.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap()
}

#[test]
fn keyed_header_name_uses_retained_header_spelling() {
    assert_eq!(
        run(b"X-Fruit-Stand", b"apple"),
        Outcome::Deny {
            status: 451,
            rule_id: 14651
        }
    );
    assert_eq!(run(b"x-fruit-stand", b"apple"), Outcome::Continue);
    assert_eq!(run(b"X-Fruit-Stand", b"pear"), Outcome::Continue);
}
