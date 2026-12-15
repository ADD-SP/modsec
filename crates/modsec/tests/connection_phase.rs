use modsec::{Engine, Outcome, Request, TransactionError};

#[test]
fn connection_secaction_sets_transaction_local_tx_before_request_headers() {
    let rules = Engine
        .load(
            "SecRuleEngine On\n\
             SecAction \"id:980001,phase:0,pass,log,setvar:TX.fruit=pear\"\n\
             SecRule TX:fruit \"@streq pear\" \"id:980002,phase:1,pass\"\n",
        )
        .unwrap();
    let mut first = rules.transaction(Request::new("GET"));
    assert_eq!(first.tx_get("fruit").unwrap(), None);
    assert_eq!(first.process_connection().unwrap(), Outcome::Continue);
    assert_eq!(first.tx_get("fruit").unwrap(), Some(&b"pear"[..]));
    assert_eq!(first.process_connection().unwrap(), Outcome::Continue);
    assert_eq!(first.process_request_headers().unwrap(), Outcome::Continue);

    let mut fresh = rules.transaction(Request::new("GET"));
    assert_eq!(fresh.tx_get("fruit").unwrap(), None);
    assert_eq!(fresh.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(fresh.tx_get("fruit").unwrap(), None);
}

#[test]
fn phase_zero_is_only_admitted_for_secaction_and_connection_is_ordered() {
    assert!(Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:980003,phase:0,pass\"\n")
        .is_err());
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:980004,phase:0,pass\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    assert!(matches!(
        tx.process_connection(),
        Err(TransactionError::State(_))
    ));
}

#[test]
fn omitted_secaction_phase_remains_request_headers() {
    let rules = Engine
        .load("SecRuleEngine On\nSecAction \"id:980005,pass,setvar:TX.fruit=pear\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_connection().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), None);
    tx.process_request_headers().unwrap();
    assert_eq!(tx.tx_get("fruit").unwrap(), Some(&b"pear"[..]));
}
