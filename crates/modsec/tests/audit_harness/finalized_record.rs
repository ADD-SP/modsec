use modsec::{AuditLogPart, Engine, Header, Request};

#[test]
fn audit_log_section_keeps_its_original_struct_literal_contract() {
    let section = modsec::AuditLogSection {
        part: AuditLogPart::H,
        request_headers: None,
        response_headers: None,
        request_body: None,
        response_body: None,
        request_method: None,
        request_uri: None,
        request_protocol: None,
        response_protocol: None,
        response_status: None,
        messages: None,
        message_logdata_bytes: None,
        producer_components: None,
    };
    assert_eq!(section.part, AuditLogPart::H);
}

#[test]
fn selected_h_exposes_occurrence_aligned_original_logdata_bytes() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7331,phase:1,pass,log,msg:'first',logdata:'%{REQUEST_HEADERS.X-Fruit}'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7332,phase:1,pass,log,msg:'omitted'\"\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7333,phase:1,pass,log,msg:'repeat',logdata:'%{REQUEST_HEADERS.X-Missing}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"p\xeache",
    }];
    let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
    assert!(tx.finalized_audit_record().is_none());
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let view = tx.finalized_audit_record().unwrap();
    let h = view
        .sections
        .iter()
        .find(|section| section.part == AuditLogPart::H)
        .unwrap();
    assert_eq!(
        h.message_logdata_bytes
            .unwrap()
            .iter()
            .map(Option::as_deref)
            .collect::<Vec<_>>(),
        [Some(b"p\xeache".as_slice()), None, Some(b"".as_slice())]
    );
}

#[test]
fn selected_h_projects_occurrence_phase_and_original_message_and_tag_bytes() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n",
        "SecRule REQUEST_METHOD \"@streq POST\" \"id:7340,phase:1,pass,log,msg:'fruit',tag:'pear',tag:'pear'\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let record = tx.finalized_audit_record().unwrap();
    let projected = tx.finalized_audit_messages().unwrap();
    assert!(projected.selected);
    assert_eq!(projected.messages.unwrap().len(), 1);
    assert_eq!(projected.contexts.unwrap()[0].phase, 1);
    assert_eq!(
        projected.text_bytes.unwrap()[0].as_deref(),
        Some(b"fruit".as_slice())
    );
    assert_eq!(
        projected.tag_bytes.unwrap()[0].as_deref(),
        Some(&[b"pear".to_vec(), b"pear".to_vec()][..])
    );
    let h = record
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::H)
        .unwrap();
    assert_eq!(h.messages.unwrap().len(), 1);
    assert_eq!(tx.message_text_bytes(0), Some(b"fruit".as_slice()));
    assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit"));
}

#[test]
fn finalized_h_message_projection_distinguishes_selection_and_aligns_repeated_phases() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7350,phase:1,pass,log,msg:'early',tag:'pear',tag:'pear'\"\n",
        "SecRule RESPONSE_HEADERS:X-Fruit \"@rx .*\" \"id:7351,phase:3,pass,log,msg:'late',tag:'plum',logdata:'%{RESPONSE_HEADERS:X-Fruit}'\"\n",
    )).unwrap();
    let headers = [Header {
        name: b"X-Fruit",
        value: b"p\x80ar",
    }];
    let mut tx = rules.transaction(Request::new("GET").with_response_headers(&headers));
    assert!(tx.finalized_audit_messages().is_none());
    tx.process_request_headers().unwrap();
    // Repeating a completed phase does not duplicate its message occurrence.
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_response_headers().unwrap();
    tx.process_logging().unwrap();

    let first = tx.finalized_audit_messages().unwrap();
    let again = tx.finalized_audit_messages().unwrap();
    assert!(first.selected);
    let messages = first.messages.unwrap();
    assert_eq!(
        messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [7350, 7351]
    );
    assert_eq!(
        first
            .contexts
            .unwrap()
            .iter()
            .map(|c| c.phase)
            .collect::<Vec<_>>(),
        [1, 3]
    );
    assert_eq!(
        first
            .text_bytes
            .unwrap()
            .iter()
            .map(Option::as_deref)
            .collect::<Vec<_>>(),
        [Some(&b"early"[..]), Some(&b"late"[..])]
    );
    assert_eq!(
        first.tag_bytes.unwrap()[0].as_deref(),
        Some(&[b"pear".to_vec(), b"pear".to_vec()][..])
    );
    assert_eq!(
        first.tag_bytes.unwrap()[1].as_deref(),
        Some(&[b"plum".to_vec()][..])
    );
    assert_eq!(
        first.logdata_bytes.unwrap(),
        &[None, Some(b"p\x80ar".to_vec())]
    );
    assert_eq!(again.messages.unwrap().len(), 2);
    assert_eq!(again.contexts.unwrap()[1].phase, 3);
    assert_eq!(messages[0].message.as_deref(), Some("early"));

    let no_h = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts B\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7352,phase:1,pass,log,msg:'retained but not selected'\"\n",
    )).unwrap();
    let mut no_h_tx = no_h.transaction(Request::new("GET"));
    no_h_tx.process_request_headers().unwrap();
    no_h_tx.process_logging().unwrap();
    let not_selected = no_h_tx.finalized_audit_messages().unwrap();
    assert!(!not_selected.selected);
    assert!(not_selected.messages.is_none());
    assert!(not_selected.contexts.is_none());

    let empty = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n")
        .unwrap();
    let mut empty_tx = empty.transaction(Request::new("GET"));
    empty_tx.process_request_headers().unwrap();
    empty_tx.process_logging().unwrap();
    let selected_empty = empty_tx.finalized_audit_messages().unwrap();
    assert!(selected_empty.selected);
    assert_eq!(selected_empty.messages.unwrap(), &[]);
    assert_eq!(selected_empty.contexts.unwrap(), &[]);
}

#[test]
fn selected_h_keeps_nonempty_utf8_logdata_bytes_in_sync_with_transaction() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n",
            "SecRule REQUEST_METHOD \"@streq POST\" \"id:7334,phase:1,pass,log,msg:'fruit',logdata:'ripe fruit'\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("POST"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let h = tx.finalized_audit_record().unwrap();
    let section = h
        .sections
        .iter()
        .find(|section| section.part == AuditLogPart::H)
        .unwrap();
    let bytes = section.message_logdata_bytes.unwrap();
    assert_eq!(tx.message_logdata_bytes(0), Some(b"ripe fruit".as_slice()));
    assert_eq!(bytes[0].as_deref(), Some(b"ripe fruit".as_slice()));
}

#[derive(Default)]
struct Facts(Vec<Vec<AuditLogPart>>);
impl modsec::AuditFactsSink for Facts {
    type Error = &'static str;
    fn write_facts(
        &mut self,
        destination: &modsec::AuditDestination,
        facts: &modsec::FinalizedAuditRecord<'_>,
    ) -> Result<(), Self::Error> {
        assert_eq!(destination.path, "fruit.log");
        self.0.push(facts.sections.iter().map(|s| s.part).collect());
        Ok(())
    }
}

#[test]
fn facts_handoff_requires_finalization_and_preserves_transaction_order() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts BF\nSecRuleEngine On\n")
        .unwrap();
    let mut sink = Facts::default();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert!(tx.dispatch_audit_facts(&mut sink).is_none());
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(tx.dispatch_audit_facts(&mut sink), Some(Ok(())));
    assert_eq!(
        sink.0[0],
        [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::F,
            AuditLogPart::Z
        ]
    );
    let mut second = rules.transaction(Request::with_uri(b"POST", b"/pear"));
    second.process_request_headers().unwrap();
    second.process_logging().unwrap();
    second.dispatch_audit_facts(&mut sink).unwrap().unwrap();
    assert_eq!(sink.0.len(), 2);
    assert!(
        Engine
            .load("SecAuditEngine On\nSecRuleEngine On\n")
            .unwrap()
            .transaction(Request::new("GET"))
            .dispatch_audit_facts(&mut sink)
            .is_none()
    );
}

#[test]
fn finalized_view_is_gated_selected_ordered_and_transaction_local() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLogParts HBF\nSecRuleEngine On\n")
        .unwrap();
    let headers = [Header {
        name: b"x-fruit",
        value: b"one",
    }];
    let request = Request::with_uri(b"PATCH", b"/fruit")
        .with_protocol(b"HTTP/1.1")
        .with_headers(&headers)
        .with_response_status(200)
        .with_response_protocol(b"HTTP/2")
        .with_response_headers(&[Header {
            name: b"x-reply",
            value: b"two",
        }]);
    let mut tx = rules.transaction(request);
    assert!(tx.finalized_audit_record().is_none());
    tx.process_request_headers().unwrap();
    assert!(tx.finalized_audit_record().is_none());
    tx.process_logging().unwrap();
    let record = tx.finalized_audit_record().unwrap();
    assert!(record.logging_processed);
    assert!(record.request_headers_processed);
    let parts: Vec<_> = record.sections.iter().map(|s| s.part).collect();
    assert_eq!(
        parts,
        [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::F,
            AuditLogPart::H,
            AuditLogPart::Z
        ]
    );
    let b = record
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::B)
        .unwrap();
    assert_eq!(b.request_headers.unwrap()[0].value, b"one");
    assert_eq!(b.request_method, Some(&b"PATCH"[..]));
    assert_eq!(b.request_uri, Some(&b"/fruit"[..]));
    assert_eq!(b.request_protocol, Some(&b"HTTP/1.1"[..]));
    assert_eq!(b.response_protocol, None);
    assert_eq!(b.response_status, None);
    let f = record
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::F)
        .unwrap();
    assert_eq!(f.response_protocol, Some(&b"HTTP/2"[..]));
    assert_eq!(f.response_status, Some(200));
    assert_eq!(f.request_method, None);
    assert!(
        record
            .sections
            .iter()
            .find(|s| s.part == AuditLogPart::C)
            .is_none()
    );
    assert_eq!(
        tx.finalized_audit_record().unwrap().sections.len(),
        record.sections.len()
    );

    let off = Engine.load("SecAuditEngine Off\n").unwrap();
    let mut ineligible = off.transaction(Request::new("GET"));
    ineligible.process_request_headers().unwrap();
    ineligible.process_logging().unwrap();
    assert!(ineligible.finalized_audit_record().is_none());

    let mut separate = rules.transaction(Request::new("POST"));
    assert!(separate.finalized_audit_record().is_none());
    separate.process_request_headers().unwrap();
    separate.process_logging().unwrap();
    assert!(
        separate
            .finalized_audit_record()
            .unwrap()
            .sections
            .iter()
            .all(|s| s.request_headers != Some(&headers))
    );
    let separate_b = separate
        .finalized_audit_record()
        .unwrap()
        .sections
        .into_iter()
        .find(|s| s.part == AuditLogPart::B)
        .unwrap();
    assert_eq!(separate_b.request_method, Some(&b"POST"[..]));
    assert_eq!(separate_b.request_uri, Some(&b""[..]));
    assert_eq!(separate_b.request_protocol, None);
    let separate_f = separate
        .finalized_audit_record()
        .unwrap()
        .sections
        .into_iter()
        .find(|s| s.part == AuditLogPart::F)
        .unwrap();
    assert_eq!(separate_f.response_protocol, None);
    assert_eq!(separate_f.response_status, None);
}

#[derive(Debug, PartialEq, Eq)]
struct SinkFailure(u32);
struct FailingFacts;
impl modsec::AuditFactsSink for FailingFacts {
    type Error = SinkFailure;
    fn write_facts(
        &mut self,
        destination: &modsec::AuditDestination,
        facts: &modsec::FinalizedAuditRecord<'_>,
    ) -> Result<(), Self::Error> {
        assert_eq!(destination.path, "fruit.log");
        assert!(!facts.sections.is_empty());
        Err(SinkFailure(73))
    }
}

#[test]
fn eligible_facts_sink_error_is_returned_unchanged() {
    let rules = Engine
        .load("SecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts B\nSecRuleEngine On")
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.dispatch_audit_facts(&mut FailingFacts),
        Some(Err(SinkFailure(73)))
    );
}

#[test]
fn selected_h_retains_late_default_and_explicit_rule_messages() {
    use modsec::Observer;
    use std::sync::Mutex;
    type CallbackRecords = std::sync::Arc<Mutex<Vec<(u64, usize, Option<String>)>>>;

    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n",
        "SecDefaultAction \"phase:1,pass,log,msg:'default pear'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7301,phase:1,pass\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:7302,phase:1,pass,log,msg:'explicit plum'\"\n",
        "SecRule REQUEST_METHOD \"@streq DELETE\" \"id:7303,phase:1,pass\"\n",
    )).unwrap();
    #[derive(Debug)]
    struct Callback(CallbackRecords);
    impl Observer for Callback {
        fn on_message(&self, event: modsec::MessageObservation<'_>) {
            self.0.lock().unwrap().push((
                event.message.rule_id,
                event.occurrence,
                event.message.message.clone(),
            ));
        }
        fn on_phase(&self, _event: modsec::PhaseEvent) {}
    }
    let callback_records = std::sync::Arc::new(Mutex::new(Vec::new()));
    let rules = rules.with_phase_observer(Callback(callback_records.clone()));

    for method in ["GET", "POST", "GET"] {
        let mut tx = rules.transaction(Request::new(method));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let messages = tx.messages();
        if method == "POST" {
            assert!(messages.is_empty());
            continue;
        }
        assert_eq!(
            messages.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [7301, 7302]
        );
        assert_eq!(messages[0].message.as_deref(), Some("default pear"));
        assert_eq!(messages[1].message.as_deref(), Some("explicit plum"));
        let h = tx
            .finalized_audit_record()
            .unwrap()
            .sections
            .into_iter()
            .find(|s| s.part == AuditLogPart::H)
            .unwrap();
        let retained = h.messages.unwrap();
        assert_eq!(
            retained.iter().map(|m| m.rule_id).collect::<Vec<_>>(),
            [7301, 7302]
        );
        assert_eq!(retained[0].message.as_deref(), Some("default pear"));
        assert_eq!(retained[1].message.as_deref(), Some("explicit plum"));
    }
    assert_eq!(
        callback_records
            .lock()
            .unwrap()
            .iter()
            .map(|e| e.0)
            .collect::<Vec<_>>(),
        [7301, 7302, 7301, 7302]
    );

    let no_h = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts B\n",
            "SecDefaultAction \"phase:1,pass,log,msg:'default pear'\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:7304,phase:1,pass\"\n",
        ))
        .unwrap();
    let mut tx = no_h.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert!(
        tx.finalized_audit_record()
            .unwrap()
            .sections
            .iter()
            .all(|s| s.part != AuditLogPart::H)
    );
    assert_eq!(tx.messages()[0].message.as_deref(), Some("default pear"));
}

#[test]
fn phase_three_selected_h_and_sink_keep_original_logdata_occurrences() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n",
        "SecRule RESPONSE_HEADERS:X-Fruit \"@rx .*\" \"id:7341,phase:3,pass,log,logdata:'fruit=%{RESPONSE_HEADERS:X-Fruit}'\"\n",
        "SecRule RESPONSE_HEADERS:X-Fruit \"@rx .*\" \"id:7342,phase:3,pass,log,msg:'omitted'\"\n",
        "SecRule RESPONSE_HEADERS:X-Missing \"@rx .*\" \"id:7343,phase:3,pass,log,logdata:'%{RESPONSE_HEADERS:X-Missing}'\"\n",
        "SecRule RESPONSE_HEADERS:X-Fruit \"@rx .*\" \"id:7344,phase:3,pass,log,logdata:'again=%{RESPONSE_HEADERS:X-Fruit}'\"\n",
    )).unwrap();
    let headers = [
        Header {
            name: b"X-Fruit",
            value: b"p\xeache",
        },
        Header {
            name: b"X-Missing",
            value: b"",
        },
    ];
    let mut tx =
        rules.transaction(Request::with_uri(b"GET", b"/fruit").with_response_headers(&headers));
    assert!(tx.finalized_audit_record().is_none());
    tx.process_request_headers().unwrap();
    tx.process_response_headers().unwrap();
    assert!(tx.finalized_audit_record().is_none());
    tx.process_logging().unwrap();
    let record = tx.finalized_audit_record().unwrap();
    let h = record
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::H)
        .unwrap();
    let expected: [Option<&[u8]>; 4] = [
        Some(b"fruit=p\xeache"),
        None,
        Some(b""),
        Some(b"again=p\xeache"),
    ];
    assert_eq!(
        h.message_logdata_bytes
            .unwrap()
            .iter()
            .map(Option::as_deref)
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        h.messages
            .unwrap()
            .iter()
            .map(|m| m.rule_id)
            .collect::<Vec<_>>(),
        [7341, 7342, 7343, 7344]
    );

    type MessageIds = Vec<u64>;
    type RawLogdata = Vec<Option<Vec<u8>>>;
    #[derive(Default)]
    struct Projected(Vec<(MessageIds, RawLogdata)>);
    impl modsec::AuditFactsSink for Projected {
        type Error = &'static str;
        fn write_facts(
            &mut self,
            destination: &modsec::AuditDestination,
            facts: &modsec::FinalizedAuditRecord<'_>,
        ) -> Result<(), Self::Error> {
            assert_eq!(destination.path, "fruit.log");
            let h = facts
                .sections
                .iter()
                .find(|s| s.part == AuditLogPart::H)
                .ok_or("no H")?;
            self.0.push((
                h.messages
                    .ok_or("no messages")?
                    .iter()
                    .map(|m| m.rule_id)
                    .collect(),
                h.message_logdata_bytes
                    .ok_or("no bytes")?
                    .iter()
                    .map(Clone::clone)
                    .collect(),
            ));
            Ok(())
        }
    }
    let mut sink = Projected::default();
    assert_eq!(tx.dispatch_audit_facts(&mut sink), Some(Ok(())));
    assert_eq!(
        sink.0,
        vec![(
            vec![7341, 7342, 7343, 7344],
            vec![
                Some(b"fruit=p\xeache".to_vec()),
                None,
                Some(vec![]),
                Some(b"again=p\xeache".to_vec())
            ]
        )]
    );
}
