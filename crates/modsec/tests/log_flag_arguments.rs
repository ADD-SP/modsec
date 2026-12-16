use modsec::{Engine, Outcome, Request};

#[test]
fn ordinary_log_flags_reject_arguments_without_publishing_configuration() {
    let engine = Engine::default();
    let good = engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:978100,phase:1,pass,log,msg:'fruit ok'\"\n")
        .unwrap();
    for source in [
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:978101,phase:1,pass,log:feijoa\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:978101,phase:1,pass,nolog:feijoa\"\n",
        "SecAction \"id:978101,phase:1,pass,log:feijoa\"\n",
        "SecDefaultAction \"phase:1,pass,log:feijoa\"\n",
        "SecRuleUpdateActionById 978100 \"log:feijoa\"\n",
    ] {
        let error = engine.load(source).unwrap_err();
        assert!(error.to_string().contains("takes no argument"), "{error}");
        // The previously loaded immutable ruleset remains available.
        let _previous = &good;
    }
}

#[test]
fn valid_bare_flags_and_value_taking_neighbors_load_and_execute() {
    let rules = Engine::default()
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD @streq GET \"id:978102,phase:1,pass,log,msg:'fruit label',logdata:'fruit=pear'\"\nSecRule REQUEST_METHOD @streq POST \"id:978103,phase:1,pass,nolog\"\n")
        .unwrap();
    let mut logged = rules.transaction(Request::new("GET"));
    assert_eq!(logged.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(logged.messages()[0].message.as_deref(), Some("fruit label"));
    assert_eq!(logged.messages()[0].logdata.as_deref(), Some("fruit=pear"));
    let mut quiet = rules.transaction(Request::new("POST"));
    assert_eq!(quiet.process_request_headers().unwrap(), Outcome::Continue);
    assert!(quiet.messages().is_empty());
}
