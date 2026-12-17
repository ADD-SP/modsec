use modsec::{Engine, Outcome, Request};

const SOURCE: &str = concat!(
    "SecRuleEngine On\n",
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:889101,phase:1,pass,log,msg:'apple-before'\n",
    "SecRule TX:fruit \"@streq mango\" \"id:889102,phase:2,pass,log,msg:'banana-readback',logdata:'%{TX.fruit}'\n",
    "SecRule REQUEST_URI \"@streq /mango\" \"id:889103,phase:1,pass,log,msg:'mango-terminal',setvar:tx.fruit=mango,chain\n",
);

#[test]
fn terminal_chain_starter_runs_actions_but_not_chain_message_and_keeps_tx_isolated() {
    let rules = Engine.load(SOURCE).unwrap();
    let mut matching = rules.transaction(Request::with_uri(b"GET", b"/mango"));
    assert_eq!(
        matching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert!(!matching.messages().iter().any(|m| m.rule_id == (889103)));
    assert_eq!(matching.process_request_body().unwrap(), Outcome::Continue);
    assert!(
        matching
            .messages()
            .iter()
            .any(|m| { m.rule_id == (889102) && m.logdata.as_deref() == Some("mango") })
    );

    let mut nonmatching = rules.transaction(Request::with_uri(b"GET", b"/pear"));
    assert_eq!(
        nonmatching.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(
        nonmatching.process_request_body().unwrap(),
        Outcome::Continue
    );
    assert!(!nonmatching.messages().iter().any(|m| m.rule_id == (889102)));

    let mut repeated = rules.transaction(Request::with_uri(b"GET", b"/mango"));
    assert_eq!(
        repeated.process_request_headers().unwrap(),
        Outcome::Continue
    );
    assert_eq!(repeated.process_request_body().unwrap(), Outcome::Continue);
    assert!(repeated.messages().iter().any(|m| m.rule_id == (889102)));
}

#[test]
fn terminal_chain_eof_does_not_relax_intervening_or_missing_id_errors() {
    let middle = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:889110,phase:1,pass,chain\"\n",
        "SecRule REQUEST_URI \"@streq /mango\" \"id:889111,phase:1,pass\"\n",
    );
    assert!(Engine.load(middle).is_err());
    let no_id = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"phase:1,pass,chain\"\n",
    );
    assert!(Engine.load(no_id).is_err());
}

#[test]
fn terminal_chain_completed_control_still_requires_and_matches_child() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_URI \"@streq /mango\" \"id:889120,phase:1,pass,log,msg:'completed',chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"nolog\"\n",
    );
    let rules = Engine.load(source).unwrap();
    let mut matching = rules.transaction(Request::with_uri(b"GET", b"/mango"));
    matching.process_request_headers().unwrap();
    assert!(matching.messages().iter().any(|m| m.rule_id == (889120)));
    let mut nonmatching = rules.transaction(Request::with_uri(b"POST", b"/mango"));
    nonmatching.process_request_headers().unwrap();
    assert!(!nonmatching.messages().iter().any(|m| m.rule_id == (889120)));
}
