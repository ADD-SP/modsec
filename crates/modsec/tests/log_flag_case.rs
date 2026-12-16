use modsec::{Engine, Outcome, Request};

#[test]
fn ascii_log_flags_are_case_insensitive_without_folding_operands() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecDefaultAction \"phase:1,pass,LoG\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:178701,phase:1,pass,LOG,msg:'Apple'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:178702,phase:1,pass,nOlOg,msg:'Pear'\"\n",
            "SecAction \"id:178703,phase:1,pass,NoLoG\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let ids: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
    assert!(ids.contains(&178701));
    assert!(!ids.contains(&178702));
    assert_eq!(tx.messages()[0].message.as_deref(), Some("Apple"));
}

#[test]
fn unknown_action_still_rejected_and_mixed_case_flag_operand_rejected() {
    for source in [
        "SecRuleEngine On\nSecAction \"id:178710,phase:1,pass,LoG:fruit\"\n",
        "SecRuleEngine On\nSecAction \"id:178711,phase:1,pass,LoGx\"\n",
    ] {
        assert!(Engine.load(source).is_err());
    }
}
