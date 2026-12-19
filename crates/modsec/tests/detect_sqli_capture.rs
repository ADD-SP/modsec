use modsec::{Engine, Outcome, Request};

#[test]
fn libinjection_fingerprint_capture_reaches_later_tx_rule() {
    let rules = Engine.load(
        "SecRuleEngine On\n\
         SecRule ARGS \"@detectSQLi\" \"id:1201,phase:2,capture,pass,t:trim,setvar:tx.sqli_hit=1\"\n\
         SecRule TX:sqli_hit \"@eq 1\" \"id:1202,phase:2,deny,status:403\"\n",
    ).unwrap();
    let request = Request::new("POST")
        .with_request_body(b"param1=ascii(substring(version() from 1 for 1))&param2=value2");
    let mut tx = rules.transaction(request);
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(
        tx.process_request_body().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1202
        }
    );
}
