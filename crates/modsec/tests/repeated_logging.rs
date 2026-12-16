use modsec::{Engine, Outcome, Request};

const RULES: &str = concat!(
    "SecRuleEngine On\n",
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:991651,phase:5,pass,log,msg:'fruit apple',setvar:TX.counter=+1\"\n",
);

#[test]
fn finalized_logging_is_once_only_and_fresh_transactions_are_independent() {
    let rules = Engine.load(RULES).unwrap();
    for (index, method) in ["GET", "GET"].into_iter().enumerate() {
        let mut tx = rules.transaction(Request::new(method));
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"1"[..]));
        println!(
            "tx{} method={} call1=Continue messages={} counter=1",
            index + 1,
            method,
            tx.messages().len()
        );

        // Repeating the public finalization call does not replay ordinary rules,
        // append duplicate messages, or mutate transaction collections.
        assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"1"[..]));
        println!(
            "tx{} call2=Continue messages={} counter=1",
            index + 1,
            tx.messages().len()
        );
    }
}

#[test]
fn repeated_finalization_preserves_rule_miss() {
    let rules = Engine.load(RULES).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("counter").unwrap(), None);
    println!("tx3 method=POST call1=Continue messages=0 counter=None");
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("counter").unwrap(), None);
    println!("tx3 call2=Continue messages=0 counter=None");
}
