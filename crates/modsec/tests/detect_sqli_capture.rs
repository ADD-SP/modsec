use modsec::{Engine, Header, Outcome, Request};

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

#[test]
fn detect_xss_capture_reaches_later_tx_rule() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
         SecRule ARGS \"@detectXSS\" \"id:1108,phase:2,capture,pass,t:trim,setvar:tx.xss_hit=1\"\n\
         SecRule TX:0 \"@streq <script>alert(1)</script>\" \"id:2108,phase:2,deny,status:403\"\n",
        )
        .unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/x-www-form-urlencoded",
    }];
    let request = Request::new("POST")
        .with_headers(&headers)
        .with_request_body(b"param1=<script>alert(1)</script>&param2=value2");
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let body_outcome = tx.process_request_body().unwrap();
    assert_eq!(
        tx.tx_get("0").unwrap(),
        Some(b"<script>alert(1)</script>".as_slice())
    );
    assert_eq!(tx.tx_get("xss_hit").unwrap(), Some(b"1".as_slice()));
    assert_eq!(
        body_outcome,
        Outcome::Deny {
            status: 403,
            rule_id: 2108
        }
    );
}
