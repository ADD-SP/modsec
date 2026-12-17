use modsec::{Engine, Request};

#[test]
fn runtime_empty_messages_and_logging_controls_are_preserved() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:993211,phase:1,pass,nolog,setvar:TX.fruit=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:993212,phase:1,pass,log,msg:'%{TX.absent}'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:993213,phase:1,pass,nolog,msg:'quiet fruit'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 993212);
    assert_eq!(tx.messages()[0].message.as_deref(), Some(""));
}

#[test]
fn repeated_message_metadata_uses_the_last_update() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:993214,phase:1,pass,msg:'first fruit',msg:'second fruit'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("second fruit"));
}
