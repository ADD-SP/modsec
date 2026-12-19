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
    let body_outcome = tx.process_request_body().unwrap();
    eprintln!("body outcome: {body_outcome:?}");
    eprintln!("capture TX:0: {:?}", tx.tx_get("0").unwrap());
    eprintln!("first rule TX:sqli_hit: {:?}", tx.tx_get("sqli_hit").unwrap());
    assert_eq!(body_outcome, Outcome::Deny { status: 403, rule_id: 1202 });
}
