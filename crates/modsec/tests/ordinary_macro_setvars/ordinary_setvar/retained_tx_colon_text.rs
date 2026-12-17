use modsec::{Engine, Request};

#[test]
fn retained_message_and_logdata_expand_colon_tx_after_same_phase_assignment() {
    let engine = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:118001,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:118002,phase:1,pass,log,msg:'fruit=%{TX:fruit}',logdata:'fruit=%{TX:fruit}',tag:'fruit-%{TX:fruit}'\"\n",
    )).unwrap();
    let mut tx = engine.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let record = tx.messages().iter().find(|m| m.rule_id == 118002).unwrap();
    assert_eq!(record.message.as_deref(), Some("fruit=pear"));
    assert_eq!(record.logdata.as_deref(), Some("fruit=pear"));
    assert_eq!(record.tags, ["fruit-pear"]);
}

#[test]
fn missing_and_nonmatching_macros_are_empty_and_a_fresh_transaction_isolated() {
    let engine = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:118011,phase:1,pass,log,msg:'[a%{TX:missing}b]',logdata:'[a%{TX.fruit}b]'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:118012,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
    )).unwrap();
    let mut fresh = engine.transaction(Request::new("GET"));
    fresh.process_request_headers().unwrap();
    let record = fresh
        .messages()
        .iter()
        .find(|m| m.rule_id == 118011)
        .unwrap();
    assert_eq!(record.message.as_deref(), Some("[ab]"));
    assert_eq!(record.logdata.as_deref(), Some("[ab]"));

    let mut nonmatching = engine.transaction(Request::new("POST"));
    nonmatching.process_request_headers().unwrap();
    assert!(!nonmatching.messages().iter().any(|m| m.rule_id == 118011));
    let mut again = engine.transaction(Request::new("GET"));
    again.process_request_headers().unwrap();
    let record = again
        .messages()
        .iter()
        .find(|m| m.rule_id == 118011)
        .unwrap();
    assert_eq!(record.logdata.as_deref(), Some("[ab]"));
}
