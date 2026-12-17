use modsec::Engine;

#[test]
fn reads_ordered_effective_component_signatures() {
    let rules = Engine
        .load(concat!(
            "SecComponentSignature \"first/1\"\n",
            "SecRuleEngine On\n",
            "SecComponentSignature \"OWASP_CRS/4.31.0\"\n",
        ))
        .unwrap();
    assert_eq!(
        rules.component_signatures(),
        &["first/1\"".to_owned(), "OWASP_CRS/4.31.0\"".to_owned()]
    );
}

#[test]
fn selected_audit_h_exposes_ordered_components_without_inventing_values() {
    use modsec::{AuditLogPart, Request};
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\n",
            "SecAuditLogParts H\n",
            "SecComponentSignature \"Apple/1\"\n",
            "SecComponentSignature \"Pear/2\"\n",
            "SecComponentSignature \"Apple/1\"\n",
        ))
        .unwrap();
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
    assert!(tx.finalized_audit_record().is_none());
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let view = tx.finalized_audit_record().unwrap();
    let h = view
        .sections
        .iter()
        .find(|s| s.part == AuditLogPart::H)
        .unwrap();
    assert_eq!(
        h.producer_components.unwrap(),
        ["Apple/1\"", "Pear/2\"", "Apple/1\""]
    );
    assert!(h.messages.is_some());
    assert!(
        view.sections
            .iter()
            .find(|s| s.part == AuditLogPart::B)
            .is_none()
    );
    let mut other = rules.transaction(Request::with_uri(b"GET", b"/other"));
    other.process_request_headers().unwrap();
    other.process_logging().unwrap();
    assert_eq!(
        other
            .finalized_audit_record()
            .unwrap()
            .sections
            .iter()
            .find(|s| s.part == AuditLogPart::H)
            .unwrap()
            .producer_components
            .unwrap()
            .len(),
        3
    );
    let no_h = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts B\n")
        .unwrap();
    let mut absent = no_h.transaction(Request::with_uri(b"GET", b"/absent"));
    absent.process_request_headers().unwrap();
    absent.process_logging().unwrap();
    assert!(
        absent
            .finalized_audit_record()
            .unwrap()
            .sections
            .iter()
            .all(|s| s.producer_components.is_none())
    );
}

#[test]
fn selected_h_with_zero_declarations_is_present_empty_but_unselected_is_absent() {
    use modsec::{AuditFactsSink, AuditLogPart, Request};

    #[derive(Default)]
    struct Facts(Vec<Option<Vec<String>>>);
    impl AuditFactsSink for Facts {
        type Error = &'static str;

        fn write_facts(
            &mut self,
            _: &modsec::AuditDestination,
            record: &modsec::FinalizedAuditRecord<'_>,
        ) -> Result<(), Self::Error> {
            self.0.push(
                record
                    .sections
                    .iter()
                    .find(|section| section.part == AuditLogPart::H)
                    .and_then(|section| section.producer_components)
                    .map(<[String]>::to_vec),
            );
            Ok(())
        }
    }

    let selected = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts H\n")
        .unwrap();
    let mut tx = selected.transaction(Request::with_uri(b"GET", b"/empty"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let record = tx.finalized_audit_record().unwrap();
    let h = record
        .sections
        .iter()
        .find(|section| section.part == AuditLogPart::H)
        .unwrap();
    assert_eq!(h.producer_components, Some(&[][..]));
    let mut selected_facts = Facts::default();
    tx.dispatch_audit_facts(&mut selected_facts)
        .unwrap()
        .unwrap();
    assert_eq!(selected_facts.0, [Some(vec![])]);

    let unselected = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLog fruit.log\nSecAuditLogParts B\n")
        .unwrap();
    let mut tx = unselected.transaction(Request::with_uri(b"GET", b"/unselected"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let record = tx.finalized_audit_record().unwrap();
    assert!(
        record
            .sections
            .iter()
            .all(|section| section.producer_components.is_none())
    );
    let mut unselected_facts = Facts::default();
    tx.dispatch_audit_facts(&mut unselected_facts)
        .unwrap()
        .unwrap();
    assert_eq!(unselected_facts.0, [None]);
}

#[test]
fn component_signature_keyword_is_ascii_case_insensitive() {
    let rules = Engine
        .load("sEcCoMpOnEnTsIgNaTuRe \"ordinary#literal/1\"   # trailing note\n")
        .unwrap();
    assert_eq!(rules.component_signatures(), &["ordinary#literal/1\""]);
}

#[test]
fn effective_component_values_include_native_closing_quote_byte() {
    let fixtures = [
        (
            "SecComponentSignature \"Apple\nPear/1\"\n",
            b"Apple\nPear/1\"".as_slice(),
        ),
        (
            "SecComponentSignature \"Apple\r\nPear/1\"\r\n",
            b"Apple\r\nPear/1\"".as_slice(),
        ),
        (
            "SecComponentSignature \"Apple/Pear/1\"\n",
            b"Apple/Pear/1\"".as_slice(),
        ),
    ];
    for (source, expected) in fixtures {
        let actual = Engine.load(source).unwrap().component_signatures()[0]
            .as_bytes()
            .to_vec();
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual, expected);
    }
}

#[test]
fn raw_lf_and_crlf_are_retained_and_unknown_directive_is_not_swallowed() {
    for (source, expected) in [
        (
            "SecComponentSignature \"Apple\nPear/1\"\n",
            "Apple\nPear/1\"",
        ),
        (
            "SecComponentSignature \"Apple\r\nPear/1\"\n",
            "Apple\r\nPear/1\"",
        ),
    ] {
        assert_eq!(
            Engine.load(source).unwrap().component_signatures(),
            &[expected]
        );
        let path = std::env::temp_dir().join(format!(
            "modsec-signature-{}-{}",
            std::process::id(),
            source.len()
        ));
        std::fs::write(&path, source).unwrap();
        assert_eq!(
            Engine.load_file(&path).unwrap().component_signatures(),
            &[expected]
        );
        std::fs::remove_file(path).unwrap();
    }
    let following = "SecComponentSignature \"Apple\nPear/1\"\nSecUnknownDirective On\n";
    let error = Engine.load(following).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("invalid or unsupported directive syntax")
    );
}

#[test]
fn rejects_malformed_or_empty_component_signatures() {
    for directive in [
        "SecComponentSignature",
        "SecComponentSignature unquoted",
        "SecComponentSignature \"unterminated",
        "SecComponentSignature \"value\" trailing",
        "SecComponentSignature \"\"",
    ] {
        let source = format!("SecRuleEngine On\n{directive}\n");
        assert!(Engine.load(&source).is_err(), "accepted {directive:?}");
    }
}

#[test]
fn component_signature_continuation_is_allowed_only_inside_the_quoted_value() {
    let rejected = [
        "SecComponentSignature \\\n  \"LocalCheck/1.0\"\n",
        "SecComponentSignature\\\n  \"LocalCheck/1.0\"\n",
    ];
    for input in rejected {
        assert!(Engine.load(input).is_err(), "accepted {input:?}");
        let path = std::env::temp_dir().join(format!(
            "modsec-signature-continuation-{}-{}.conf",
            std::process::id(),
            input.len()
        ));
        std::fs::write(&path, input).unwrap();
        assert!(Engine.load_file(&path).is_err(), "accepted file {input:?}");
        std::fs::remove_file(path).unwrap();
    }
    let inside = "SecComponentSignature \"Local\\\n  Check/1.0\"\n";
    assert_eq!(
        Engine.load(inside).unwrap().component_signatures(),
        &["LocalCheck/1.0\"".to_owned()]
    );
    let path = std::env::temp_dir().join(format!(
        "modsec-signature-inside-{}.conf",
        std::process::id()
    ));
    std::fs::write(&path, inside).unwrap();
    assert_eq!(
        Engine.load_file(&path).unwrap().component_signatures(),
        &["LocalCheck/1.0\""]
    );
    std::fs::remove_file(path).unwrap();

    let continued_rule = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \\\n",
        "  \"@streq POST\" \"id:76123,phase:1,pass,nolog\"\n",
    );
    assert!(Engine.load(continued_rule).is_ok());
}
