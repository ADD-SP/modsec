use modsec::{Engine, Outcome, Request};

const RULES: &str = concat!(
    "SecRuleEngine On\n",
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:991651,phase:5,pass,log,msg:'fruit apple',setvar:TX.counter=+1\"\n",
);

#[test]
fn finalized_logging_is_once_only_and_fresh_transactions_are_independent() {
    let rules = Engine.load(RULES).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"1"[..]));

        // Repeating the public finalization call does not replay ordinary rules,
        // append duplicate messages, or mutate transaction collections.
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"1"[..]));
    }
}

#[test]
fn repeated_finalization_preserves_rule_miss() {
    let rules = Engine.load(RULES).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("counter").unwrap(), None);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("counter").unwrap(), None);
}
