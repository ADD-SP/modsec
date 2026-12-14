use modsec::{Engine, Outcome, Request};

#[test]
fn terminal_actions_run_only_when_all_chain_members_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq POST\"\n",
            "SecRule TX:READY \"@streq yes\" \"id:7001,phase:1,deny,status:451,msg:chain\"\n"
        ))
        .unwrap();

    let mut full = rules.transaction(Request::new("POST"));
    full.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        full.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 451,
            rule_id: 7001
        }
    );
    assert_eq!(full.messages().len(), 1);
    assert_eq!(full.messages()[0].message.as_deref(), Some("chain"));

    let mut starter_only = rules.transaction(Request::new("POST"));
    assert_eq!(
        starter_only.process_request_headers().unwrap(),
        Outcome::Continue
    );
    let mut neither = rules.transaction(Request::new("GET"));
    neither.tx_set("READY", b"yes").unwrap();
    assert_eq!(
        neither.process_request_headers().unwrap(),
        Outcome::Continue
    );
}

#[test]
fn interrupted_or_unterminated_chains_are_rejected() {
    for source in [
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\"\nSecAction \"id:7002,phase:1,pass\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\"\n",
    ] {
        assert!(Engine.load(source).is_err());
    }
}
