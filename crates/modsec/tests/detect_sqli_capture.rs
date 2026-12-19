use modsec::{Engine, Header, Outcome, Request};

#[test]
fn minimal_public_ruleset_keeps_request_state_transaction_local() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecRule REQUEST_METHOD \"@streq POST\" \"id:1001,phase:1,deny,status:403\"\n",
        )
        .unwrap();

    let mut first_get = rules.transaction(Request::with_uri(b"GET", b"/example"));
    assert_eq!(
        first_get.process_request_headers().unwrap(),
        Outcome::Continue
    );

    let mut post = rules.transaction(Request::with_uri(b"POST", b"/example"));
    assert_eq!(
        post.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1001,
        }
    );

    let mut last_get = rules.transaction(Request::with_uri(b"GET", b"/example"));
    assert_eq!(
        last_get.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn libinjection_fingerprint_capture_reaches_later_tx_rule() {
    let rules = Engine.load(
        "SecRuleEngine On\n\
         SecRule ARGS \"@detectSQLi\" \"id:1201,phase:2,capture,pass,t:trim,setvar:tx.sqli_hit=1\"\n\
         SecRule TX:0 \"@streq f(f(f\" \"id:1202,phase:2,deny,status:403\"\n",
    ).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let request = Request::new("POST")
        .with_headers(&headers)
        .with_request_body(b"param1=ascii(substring(version() from 1 for 1))&param2=value2");
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let body_outcome = tx.process_request_body().unwrap();
    assert_eq!(tx.tx_get("0").unwrap(), Some(b"f(f(f".as_slice()));
    assert_eq!(tx.tx_get("sqli_hit").unwrap(), Some(b"1".as_slice()));
    assert_eq!(
        body_outcome,
        Outcome::Deny {
            status: 403,
            rule_id: 1202
        }
    );
}
