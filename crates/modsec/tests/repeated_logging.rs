use modsec::{Engine, Outcome, Request, TransactionError};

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
    assert_eq!(tx.re_evaluate_logging().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());
    assert_eq!(tx.tx_get("counter").unwrap(), None);
}

#[test]
fn retained_message_exposes_independent_server_and_audit_policy() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:991652,phase:1,pass,log,noauditlog,msg:'apple'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    let (message, visibility) = tx.message_visibility().next().unwrap();
    assert_eq!(message.rule_id, 991652);
    assert_eq!(visibility.server_log, true);
    assert_eq!(visibility.audit_retained, false);
    assert_eq!(tx.messages().len(), 1);
}

#[test]
fn explicit_logging_re_evaluation_replays_phase_rules_without_reopening_finalization() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecAuditEngine Off\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:991652,phase:5,pass,log,msg:'fruit plum',setvar:TX.counter=+1\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    assert!(matches!(
        tx.re_evaluate_logging(),
        Err(TransactionError::State(_))
    ));
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"1"[..]));
    assert!(tx.finalized_audit_record().is_none());

    assert_eq!(tx.re_evaluate_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.messages()[0].rule_id, 991652);
    assert_eq!(tx.messages()[1].rule_id, 991652);
    assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"2"[..]));
    assert!(tx.finalized_audit_record().is_none());

    // Readback does not itself execute another phase or change accumulated state.
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"2"[..]));
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.tx_get("counter").unwrap(), Some(&b"2"[..]));
}

#[test]
fn repeated_logging_refreshes_relevant_only_audit_selection_on_late_match() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAuditEngine RelevantOnly\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:991653,phase:5,pass,nolog,setvar:TX.calls=+1\"\n",
            "SecRule TX.calls \"@ge 2\" \"id:991654,phase:5,pass,log,msg:'fruit quince %{TX.calls}'\"\n",
        ))
        .unwrap();

    let mut tx = rules.transaction(Request::new("GET"));
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("calls").unwrap(), Some(&b"1"[..]));
    assert!(tx.messages().is_empty());
    assert_eq!(tx.audit_decision(), Some(false));
    assert!(tx.finalized_audit_record().is_none());

    assert_eq!(tx.re_evaluate_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("calls").unwrap(), Some(&b"2"[..]));
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit quince 2"));
    assert_eq!(tx.audit_decision(), Some(true));
    let record = tx.finalized_audit_record().unwrap();
    assert!(
        record
            .sections
            .iter()
            .any(|section| section.part == modsec::AuditLogPart::H)
    );

    // The legacy finalizer remains idempotent, and the opt-in call appends a
    // second real phase-five result without losing the prior selection.
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.re_evaluate_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("calls").unwrap(), Some(&b"3"[..]));
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.audit_decision(), Some(true));
}
