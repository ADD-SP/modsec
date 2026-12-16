use modsec::{Engine, Outcome, Request};

#[test]
fn explicit_evaluations_then_final_logging_run_real_rules_three_times() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:168501,phase:5,pass,log,msg:'fruit',setvar:TX.count=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    for count in 1..=2 {
        assert_eq!(tx.evaluate_logging().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("count").unwrap(),
            Some(count.to_string().as_bytes())
        );
        assert_eq!(tx.messages().len(), count as usize);
    }
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.messages().len(), 3);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("count").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.messages().len(), 3);
}

#[test]
fn finalized_logging_cannot_be_reopened() {
    let rules = Engine.load("SecRuleEngine On\n").unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_logging().unwrap();
    assert!(tx.evaluate_logging().is_err());
}
