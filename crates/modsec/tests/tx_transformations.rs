use modsec::{Engine, Outcome, Request};

#[test]
fn tx_scalar_transforms_match_without_mutating_state_and_preserve_subject_provenance() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98001,phase:1,pass,setvar:TX.fruit=Apple\"\n",
        "SecRule TX:fruit \"@streq apple\" \"id:98002,phase:1,pass,t:lowercase,setvar:TX.seen=%{MATCHED_VAR}\"\n",
        "SecRule TX:seen \"@streq apple\" \"id:98003,phase:1,deny,status:418\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 418,
            rule_id: 98003
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));
    assert_eq!(tx.tx_get("seen").unwrap(), Some(b"apple".as_slice()));
}

#[test]
fn tx_chain_member_transforms_and_none_policy_are_local() {
    let lower = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98100,phase:1,pass,setvar:TX.fruit=Apple\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98101,phase:1,deny,status:419,chain\"\n",
        "SecRule TX:fruit \"@streq apple\" \"t:lowercase\"\n",
        "SecRule TX:captured \"@streq apple\" \"id:98102,phase:1,deny,status:419\"\n",
    )).unwrap();
    let mut tx = lower.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 419,
            rule_id: 98101
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));

    let none = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98110,phase:1,pass,setvar:TX.fruit=Apple\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:98111,phase:1,deny,status:420,chain\"\n",
        "SecRule TX:fruit \"@streq Apple\" \"t:none\"\n",
        "SecRule TX:captured \"@streq Apple\" \"id:98112,phase:1,deny,status:420\"\n",
    )).unwrap();
    let mut tx = none.transaction(Request::new("GET"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 420,
            rule_id: 98111
        }
    );
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(b"Apple".as_slice()));
}
