use modsec::{Engine, Request};

#[test]
fn message_observes_same_rule_tx_actions_and_prior_rules() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:459001,phase:1,pass,nolog,setvar:TX.fruit=apple\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:459002,phase:1,pass,msg:'before=%{TX.fruit};missing=%{TX.absent}',setvar:TX.fruit=pear\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:459003,phase:1,pass,setvar:TX.fruit=plum,msg:'setvar-first=%{TX.fruit}'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:459004,phase:1,pass,msg:'after=%{TX.fruit}'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("before=pear;missing=")
    );
    assert_eq!(
        tx.messages()[1].message.as_deref(),
        Some("setvar-first=plum")
    );
    assert_eq!(tx.messages()[2].message.as_deref(), Some("after=plum"));
}

#[test]
fn immutable_rule_set_expands_message_per_transaction() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:459005,phase:1,pass,nolog,setvar:TX.fruit=%{REQUEST_METHOD}\"\nSecRule REQUEST_METHOD \"@rx .+\" \"id:459004,phase:1,pass,msg:'fruit=%{TX.fruit}'\"\n")
        .unwrap();
    for fruit in ["GET", "POST"] {
        let mut tx = rules.transaction(Request::new(fruit));
        tx.process_request_headers().unwrap();
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some(format!("fruit={fruit}").as_str())
        );
    }
}

#[test]
fn escaped_quote_after_macro_does_not_truncate_unquoted_message() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@unconditionalMatch\" \"phase:1,id:10007,log,pass,msg:prefix%{REQUEST_METHOD}\\\"suffix\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(
        tx.messages()[0].message.as_deref(),
        Some("prefixGET\\\"suffix")
    );
}
