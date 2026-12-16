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
    assert!(matches!(
        tx.evaluate_logging(),
        Err(modsec::TransactionError::State(
            modsec::state::StateError::ConnectionPhaseOutOfOrder
        ))
    ));
}

#[test]
fn explicit_misses_and_fresh_transactions_keep_state_separate() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:168502,phase:5,pass,log,msg:'fruit',setvar:TX.count=+1\"\n",
        ))
        .unwrap();

    let mut miss = rules.transaction(Request::new("POST"));
    for _ in 0..2 {
        assert_eq!(miss.evaluate_logging().unwrap(), Outcome::Continue);
        assert!(miss.messages().is_empty());
        assert_eq!(miss.tx_get("count").unwrap(), None);
    }
    miss.process_logging().unwrap();
    assert!(miss.messages().is_empty());
    assert_eq!(miss.tx_get("count").unwrap(), None);

    let mut fresh = rules.transaction(Request::new("GET"));
    fresh.evaluate_logging().unwrap();
    assert_eq!(fresh.tx_get("count").unwrap(), Some(&b"1"[..]));
    assert_eq!(fresh.messages().len(), 1);
}
