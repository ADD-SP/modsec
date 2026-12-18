use modsec::{AuditDestination, AuditLogType, AuditSink, Engine, Request};

#[derive(Default)]
struct MemorySink {
    records: Vec<(AuditDestination, Vec<u8>)>,
}
impl AuditSink for MemorySink {
    type Error = &'static str;
    fn write_record(
        &mut self,
        destination: &AuditDestination,
        record: &[u8],
    ) -> Result<(), Self::Error> {
        self.records.push((destination.clone(), record.to_vec()));
        Ok(())
    }
}

#[test]
fn serial_route_and_quoted_destination_dispatch_only_for_eligible_records() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\n",
            "SecAuditLogType Serial\nSecAuditLog \"synthetic audit destination\"\n",
            "SecAction \"id:9001,phase:1,log,msg:'synthetic',pass\"\n"
        ))
        .unwrap();
    let selected = rules.audit_destination().unwrap();
    assert_eq!(selected.log_type, AuditLogType::Serial);
    assert_eq!(selected.path, "synthetic audit destination");
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let mut sink = MemorySink::default();
    assert_eq!(
        tx.dispatch_audit_record(b"synthetic-record", &mut sink),
        Some(Ok(()))
    );
    assert_eq!(
        sink.records,
        vec![(selected.clone(), b"synthetic-record".to_vec())]
    );
}

#[test]
fn invalid_and_missing_destination_are_explicit_and_isolated() {
    assert!(Engine.load("SecAuditLogType Unsupported\n").is_err());
    assert!(Engine.load("SecAuditLog \"unterminated\n").is_err());
    let a = Engine.load("SecAuditLog /synthetic/a\n").unwrap();
    let b = Engine.load("SecAuditLog /synthetic/b\n").unwrap();
    let c = Engine.load("SecAuditLogType Serial\n").unwrap();
    assert_eq!(a.audit_destination().unwrap().path, "/synthetic/a");
    assert_eq!(b.audit_destination().unwrap().path, "/synthetic/b");
    assert!(c.audit_destination().is_none());
}

#[test]
fn audit_format_native_is_effective_and_other_values_do_not_degrade() {
    use modsec::AuditLogFormat;

    for (directive, value) in [
        ("SecAuditLogFormat", "Native"),
        ("SecAuditLogFormat", "native"),
        ("sECAuditlogFORMat", "nAtIvE"),
        ("secauditlogformat", "Native"),
    ] {
        let configured = Engine
            .load(&format!(
                "{directive} {value}\nSecAuditLogType Serial\nSecAuditLog /synthetic/fruit\n"
            ))
            .unwrap();
        assert_eq!(configured.audit_log_format(), AuditLogFormat::Native);
        assert_eq!(
            configured.audit_destination().unwrap().format,
            AuditLogFormat::Native
        );
    }
    for directive in [
        "secauditlogformat",
        "sEcAuDiTlOgFoRmAt",
        "SECAUDITLOGFORMAT",
    ] {
        let configured = Engine.load(&format!("{directive} Native\n"));
        assert!(configured.is_ok(), "directive spelling: {directive}");
        assert_eq!(
            configured.unwrap().audit_log_format(),
            AuditLogFormat::Native
        );
    }
    let implicit = Engine.load("SecAuditEngine Off\n").unwrap();
    assert_eq!(implicit.audit_log_format(), AuditLogFormat::Native);
    let no_destination = Engine.load("SecAuditLogFormat Native\n").unwrap();
    assert!(no_destination.audit_destination().is_none());
    assert_eq!(no_destination.audit_log_format(), AuditLogFormat::Native);

    for value in ["", "Mystery", "Native extra", "Native\"", "Na tive"] {
        let result = Engine.load(&format!("SecAuditLogFormat {value}\n"));
        assert!(result.is_err(), "unexpected acceptance: {value:?}");
    }
    for format in ["HTTP", "XML"] {
        let error = Engine
            .load(&format!("SecAuditLogFormat {format}\n"))
            .unwrap_err();
        assert_eq!(error.kind(), modsec::LoadErrorKind::Unsupported);
    }
    let json = Engine.load("SecAuditLogFormat jSoN\n").unwrap();
    assert_eq!(json.audit_log_format(), AuditLogFormat::Json);
    assert_eq!(json.audit_destination(), None);
    for config in [
        "SecAuditLogFormat Mystery\n",
        "SecAuditLogFormat Native extra\n",
        "SecAuditLogFormat \n",
    ] {
        let error = Engine.load(config).unwrap_err();
        assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax, "{config:?}");
    }
    assert!(
        Engine
            .load("SecAuditLogFormat Native\nSecAuditLogFormat Mystery\n")
            .is_err()
    );
    assert_eq!(
        Engine
            .load("SecAuditLogFormat native\nSecAuditLogFormat Native\n")
            .unwrap()
            .audit_log_format(),
        AuditLogFormat::Native
    );
    let disabled = Engine
        .load("SecAuditEngine Off\nSecAuditLogFormat Native\n")
        .unwrap();
    assert_eq!(disabled.audit_log_format(), AuditLogFormat::Native);
}

#[test]
fn serial_dispatch_uses_native_policy_not_a_mandatory_rule_match() {
    let on = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\n",
            "SecAuditLogType Serial\nSecAuditLog /synthetic/on\n",
        ))
        .unwrap();
    let mut tx = on.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let mut sink = MemorySink::default();
    assert_eq!(tx.audit_decision(), Some(true));
    assert_eq!(
        tx.dispatch_audit_record(b"synthetic-empty-transaction", &mut sink),
        Some(Ok(()))
    );

    let relevant = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine RelevantOnly\n",
            "SecAuditLogRelevantStatus \"^202$\"\n",
            "SecAuditLogType Serial\nSecAuditLog /synthetic/relevant\n",
        ))
        .unwrap();
    let mut unmatched = relevant.transaction(Request::new("GET").with_response_status(200));
    unmatched.process_request_headers().unwrap();
    unmatched.process_logging().unwrap();
    assert_eq!(unmatched.audit_decision(), Some(false));
    assert_eq!(
        unmatched.dispatch_audit_record(b"not-eligible", &mut sink),
        None
    );

    let mut status_match = relevant.transaction(Request::new("GET").with_response_status(200));
    status_match.process_response_headers().unwrap();
    status_match.update_response_status(202).unwrap();
    status_match.process_logging().unwrap();
    assert_eq!(
        status_match.dispatch_audit_record(b"synthetic-status-record", &mut sink),
        Some(Ok(()))
    );
    assert_eq!(sink.records.len(), 2);
}

#[test]
fn storage_directory_native_load_matrix_and_metadata_are_isolated() {
    // Public native load receipts: verification/audit-storage-residuals/native-load.txt.
    for (operand, expected) in [
        ("garden", "garden"),
        ("\"garden path\"", "garden path"),
        ("garden path", "garden path"),
        (
            "./Garden_01-(pear):*\\branch",
            "./Garden_01-(pear):*\\branch",
        ),
        ("garden # pear", "garden"),
        ("\" \"", " "),
        ("\" garden \"", " garden "),
    ] {
        for keyword in ["SecAuditLogStorageDir", "secauditlogstoragedir"] {
            let rules = Engine.load(&format!("{keyword} {operand}\n")).unwrap();
            assert_eq!(rules.audit_storage_dir(), Some(expected));
            assert!(rules.audit_destination().is_none());
        }
    }
    for operand in [
        "",
        "\"\"",
        "garden?",
        "garden+pear",
        "'garden'",
        "\"garden",
        "garden\"",
        "\"garden\" pear",
        "garden\tpear",
        "\"garden#pear\"",
    ] {
        assert!(
            Engine
                .load(&format!("SecAuditLogStorageDir {operand}\n"))
                .is_err(),
            "{operand:?}"
        );
    }
    let rules = Engine
        .load(concat!(
            "SecAuditLogStorageDir garden\n",
            "SecAuditLogStorageDir pear\nSecAuditLog fruit\n",
            "SecAuditLogType Concurrent\n"
        ))
        .unwrap();
    assert_eq!(rules.audit_storage_dir(), Some("pear"));
    assert_eq!(rules.audit_destination().unwrap().path, "fruit");
    assert!(Engine.load("").unwrap().audit_storage_dir().is_none());
}

#[test]
fn storage_directory_does_not_authorize_or_change_host_dispatch() {
    let rules = Engine
        .load(concat!(
            "SecAuditEngine On\nSecAuditLogType Concurrent\n",
            "SecAuditLogStorageDir synthetic garden\nSecAuditLog fruit\n"
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    let mut sink = MemorySink::default();
    assert_eq!(tx.dispatch_audit_record(b"pear", &mut sink), None);
    tx.process_logging().unwrap();
    assert_eq!(tx.dispatch_audit_record(b"pear", &mut sink), Some(Ok(())));
    assert_eq!(sink.records.len(), 1);
    assert_eq!(sink.records[0].0, *rules.audit_destination().unwrap());
    assert_eq!(sink.records[0].1, b"pear");
}
