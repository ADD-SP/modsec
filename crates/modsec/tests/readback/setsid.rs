use modsec::{Engine, Outcome, Request};

#[test]
fn setsid_selects_sessionid_for_later_rule_macro_readback() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:932401,phase:1,pass,setsid:apple\"\nSecAction \"id:932402,phase:1,pass,log,msg:'selected',logdata:'%{SESSIONID}'\"\n",
        )
        .expect("literal setsid action should load");
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("apple"));
}
