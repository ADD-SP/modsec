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

#[test]
fn setsid_rejects_empty_identifier_and_keeps_transactions_isolated() {
    let error = Engine
        .load("SecRuleEngine On\nSecAction \"id:932411,phase:1,pass,setsid:\"\n")
        .expect_err("empty identifier is invalid");
    assert_eq!(error.line(), 2);

    let rules = Engine
        .load(
            "SecRuleEngine On\nSecAction \"id:932412,phase:1,pass,setsid:pear\"\nSecAction \"id:932413,phase:1,pass,log,msg:'selected',logdata:'[%{SESSIONID}]'\"\n",
        )
        .unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(first.messages()[0].logdata.as_deref(), Some("[pear]"));
    let no_selection = Engine
        .load("SecRuleEngine On\nSecAction \"id:932414,phase:1,pass,log,msg:'unset',logdata:'[%{SESSIONID}]'\"\n")
        .unwrap();
    let mut fresh = no_selection.transaction(Request::new("GET"));
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.messages()[0].logdata.as_deref(), Some("[]"));
}
