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

#[test]
fn late_header_messages_refresh_relevant_only_audit_view_without_sink_delivery() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAuditEngine RelevantOnly\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:991655,phase:1,chain,pass,log,msg:'fruit pear'\"\n",
            "SecRule TX.calls \"@ge 1\" \"t:none\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:991656,phase:5,pass,nolog,setvar:TX.calls=+1\"\n",
            "SecRule TX.calls \"@ge 2\" \"id:991657,phase:5,pass,log,msg:'fruit quince %{TX.calls}'\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.process_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.audit_decision(), Some(false));
    assert!(tx.finalized_audit_record().is_none());

    // Late phase 1 retains a real message and refreshes selection, but does
    // not emit an audit record to a physical sink.
    tx.re_evaluate_request_headers_after_logging().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].rule_id, 991655);
    assert_eq!(tx.audit_decision(), Some(true));
    let record = tx.finalized_audit_record().unwrap();
    let h_section = record
        .sections
        .iter()
        .find(|section| section.part == modsec::AuditLogPart::H)
        .unwrap();
    assert_eq!(h_section.messages.unwrap().len(), 1);

    // A subsequent logging pass still runs ordinary rules and updates state.
    assert_eq!(tx.re_evaluate_logging().unwrap(), Outcome::Continue);
    assert_eq!(tx.tx_get("calls").unwrap(), Some(&b"2"[..]));
    assert_eq!(tx.messages().len(), 2);
    assert_eq!(tx.audit_decision(), Some(true));
    assert!(tx.finalized_audit_record().is_some());
}

#[test]
fn late_header_message_appears_in_an_already_selected_finalized_record() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAuditEngine RelevantOnly\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:991658,phase:5,pass,log,msg:'fruit apple',setvar:TX.calls=+1\"\n",
            "SecRule REQUEST_HEADERS:X-Fruit \"@streq pear\" \"id:991659,phase:1,chain,pass,log,msg:'fruit pear'\"\n",
            "SecRule TX.calls \"@ge 1\" \"t:none\"\n",
        ))
        .unwrap();
    let headers = [modsec::Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(true));
    assert_eq!(tx.messages().len(), 1);

    tx.re_evaluate_request_headers_after_logging().unwrap();
    assert_eq!(tx.audit_decision(), Some(true));
    let record = tx.finalized_audit_record().unwrap();
    assert!(record.logging_processed);
    // The selected live facts view contains the retained H-section messages;
    // inspecting it is not audit sink dispatch.
    let h_section = record
        .sections
        .iter()
        .find(|section| section.part == modsec::AuditLogPart::H)
        .unwrap();
    let messages = h_section.messages.unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].rule_id, 991658);
    assert_eq!(messages[1].rule_id, 991659);
}
