use modsec::{AuditLogPart, Engine, Header, Outcome, Request};

#[test]
fn ctl_audit_log_parts_changes_only_matching_transaction_projection() {
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts BFH\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9991,phase:1,ctl:auditLogParts=-B,pass\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:9992,phase:1,ctl:auditLogParts=+B,pass\"\n").unwrap();
    for (method, expected_b) in [("GET", false), ("POST", true), ("PUT", true)] {
        let headers = [Header {
            name: b"Host",
            value: b"fruit.test",
        }];
        let mut tx = rules.transaction(Request::new(method).with_headers(&headers));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let parts = tx
            .audit_sections()
            .unwrap()
            .iter()
            .map(|s| s.part)
            .collect::<Vec<_>>();
        assert_eq!(parts.contains(&AuditLogPart::B), expected_b, "{method}");
        assert!(parts.contains(&AuditLogPart::F));
    }
    for value in ["B", "+A", "-Z", "+BB", "+C", "", "+b"] {
        assert!(Engine.load(&format!("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9993,phase:1,ctl:auditLogParts={value},pass\"\n")).is_err(), "{value}");
    }
}

#[test]
fn ctl_audit_log_parts_applies_two_matching_modifiers_in_order() {
    for (actions, baseline_has_b, expected_b) in [
        ("ctl:auditLogParts=-B,ctl:auditLogParts=+B", false, true),
        ("ctl:auditLogParts=+B,ctl:auditLogParts=-B", true, false),
    ] {
        let configured = if baseline_has_b { "ABFZ" } else { "AFZ" };
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts {configured}\nSecRule REQUEST_METHOD \"@streq POST\" \"id:9994,phase:1,{actions},pass\"\n"
            ))
            .unwrap();
        let headers = [Header {
            name: b"Host",
            value: b"fruit.test",
        }];
        let mut tx = rules.transaction(Request::new("POST").with_headers(&headers));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let sections = tx.audit_sections().unwrap();
        assert_eq!(
            sections.iter().any(|s| s.part == AuditLogPart::B),
            expected_b
        );
        assert_eq!(sections.first().unwrap().part, AuditLogPart::A);
        assert_eq!(sections.last().unwrap().part, AuditLogPart::Z);
    }
}

#[test]
fn audit_parts_select_ordered_host_visible_facts_only_when_audit_enabled() {
    let rules = Engine.load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts BFH\nSecAction \"id:991,phase:1,auditlog,msg:'red apple',pass\"\n").unwrap();
    let req_headers = [Header {
        name: b"Host",
        value: b"fruit.test",
    }];
    let rsp_headers = [Header {
        name: b"X-Fruit",
        value: b"pear",
    }];
    for _ in 0..2 {
        let req = Request::new("GET")
            .with_headers(&req_headers)
            .with_response_headers(&rsp_headers);
        let mut tx = rules.transaction(req);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        tx.process_logging().unwrap();
        let sections = tx.audit_sections().unwrap();
        assert_eq!(
            sections.iter().map(|s| s.part).collect::<Vec<_>>(),
            [
                AuditLogPart::A,
                AuditLogPart::B,
                AuditLogPart::F,
                AuditLogPart::H,
                AuditLogPart::Z
            ]
        );
        assert_eq!(sections[1].request_headers.unwrap()[0].value, b"fruit.test");
        assert_eq!(sections[2].response_headers.unwrap()[0].value, b"pear");
        assert_eq!(
            sections[3].messages.unwrap()[0].message.as_deref(),
            Some("red apple")
        );
    }
    let disabled = Engine.load("SecRuleEngine On\nSecAuditEngine Off\nSecAuditLogParts BF\nSecAction \"id:992,phase:1,auditlog,pass\"\n").unwrap();
    let mut tx = disabled.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert!(tx.audit_sections().is_none());
}

#[test]
fn audit_parts_reject_unknown_and_empty_values_and_distinguish_default_from_recommended() {
    for value in ["", "ABQZ", "ab"] {
        assert!(
            Engine.load(&format!("SecAuditLogParts {value}\n")).is_err(),
            "{value:?}"
        );
    }
    // K is a recognized part although this engine has no K payload to expose.
    let with_k = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts ABFKHZ\nSecAction \"id:995,phase:1,pass\"\n")
        .unwrap();
    let mut tx = with_k.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let sections = tx.audit_sections().unwrap();
    assert_eq!(
        sections
            .iter()
            .map(|section| section.part)
            .collect::<Vec<_>>(),
        [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::F,
            AuditLogPart::H,
            AuditLogPart::K,
            AuditLogPart::Z,
        ]
    );
    let k = sections
        .iter()
        .find(|section| section.part == AuditLogPart::K)
        .unwrap();
    assert!(k.request_headers.is_none());
    assert!(k.response_headers.is_none());
    assert_eq!(k.messages, None);

    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAction \"id:993,phase:1,pass\"\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.audit_sections()
            .unwrap()
            .iter()
            .map(|s| s.part)
            .collect::<Vec<_>>(),
        [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::C,
            AuditLogPart::F,
            AuditLogPart::H,
            AuditLogPart::Z
        ]
    );

    // The recommended config is an explicit selection, not the implicit default.
    let recommended = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts ABIJDEFHZ\nSecAction \"id:994,phase:1,pass\"\n")
        .unwrap();
    let mut tx = recommended.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    assert_eq!(
        tx.audit_sections()
            .unwrap()
            .iter()
            .map(|s| s.part)
            .collect::<Vec<_>>(),
        [
            AuditLogPart::A,
            AuditLogPart::B,
            AuditLogPart::D,
            AuditLogPart::E,
            AuditLogPart::F,
            AuditLogPart::H,
            AuditLogPart::I,
            AuditLogPart::J,
            AuditLogPart::Z
        ]
    );
}

#[test]
fn repeated_audit_parts_replace_selection_and_missing_facts_stay_empty() {
    // Directives are last-one-wins (not an accumulating union), as with the
    // other scalar configuration settings. Keep only H from the second line.
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts BF\nSecAuditLogParts H\n")
        .unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::new("GET"));
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let sections = tx.audit_sections().unwrap();
        assert_eq!(
            sections
                .iter()
                .map(|section| section.part)
                .collect::<Vec<_>>(),
            [AuditLogPart::A, AuditLogPart::H, AuditLogPart::Z]
        );
        assert_eq!(sections[1].messages, Some(&[][..]));
        assert!(sections[1].request_headers.is_none());
        assert!(sections[1].response_headers.is_none());
    }

    // Missing response headers do not synthesize an F payload, while an
    // explicitly selected B section is a valid empty borrowed header list.
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts BF\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let sections = tx.audit_sections().unwrap();
    assert_eq!(sections[1].part, AuditLogPart::B);
    assert_eq!(sections[1].request_headers, Some(&[][..]));
    assert_eq!(sections[2].part, AuditLogPart::F);
    assert_eq!(sections[2].response_headers, None);
}

#[test]
fn selected_body_sections_borrow_attached_bodies_without_exposing_unselected_facts() {
    for (parts, expected_request, expected_response) in [
        ("C", Some(b"apple pear".as_slice()), None),
        ("E", None, Some(b"mango plum".as_slice())),
        (
            "CE",
            Some(b"apple pear".as_slice()),
            Some(b"mango plum".as_slice()),
        ),
        ("B", None, None),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts {parts}\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_request_body(b"apple pear")
                .with_response_body(b"mango plum"),
        );
        tx.process_request_headers().unwrap();
        tx.process_logging().unwrap();
        let sections = tx.audit_sections().unwrap();
        let c = sections.iter().find(|s| s.part == AuditLogPart::C);
        let e = sections.iter().find(|s| s.part == AuditLogPart::E);
        assert_eq!(c.and_then(|s| s.request_body), expected_request, "{parts}");
        assert_eq!(
            e.and_then(|s| s.response_body),
            expected_response,
            "{parts}"
        );
        assert!(
            sections
                .iter()
                .filter(|s| s.part != AuditLogPart::C)
                .all(|s| s.request_body.is_none())
        );
        assert!(
            sections
                .iter()
                .filter(|s| s.part != AuditLogPart::E)
                .all(|s| s.response_body.is_none())
        );
    }

    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts CE\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_request_body(b"")
            .with_response_body(b""),
    );
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let sections = tx.audit_sections().unwrap();
    assert_eq!(
        sections
            .iter()
            .find(|s| s.part == AuditLogPart::C)
            .unwrap()
            .request_body,
        Some(&[][..])
    );
    assert_eq!(
        sections
            .iter()
            .find(|s| s.part == AuditLogPart::E)
            .unwrap()
            .response_body,
        Some(&[][..])
    );

    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts CE\n")
        .unwrap();
    let mut tx = rules.transaction(Request::new("GET"));
    tx.process_request_headers().unwrap();
    tx.process_logging().unwrap();
    let sections = tx.audit_sections().unwrap();
    assert_eq!(
        sections
            .iter()
            .find(|s| s.part == AuditLogPart::C)
            .unwrap()
            .request_body,
        None
    );
    assert_eq!(
        sections
            .iter()
            .find(|s| s.part == AuditLogPart::E)
            .unwrap()
            .response_body,
        None
    );
}

#[test]
fn body_sections_follow_native_access_and_processed_prefix_behavior() {
    // Native audit serialization appends the host body independently of body
    // inspection access. A disabled access setting therefore does not erase
    // an attached body from selected audit sections.
    for (parts, expected_request, expected_response) in [
        ("C", Some(b"request fruit".as_slice()), None),
        ("E", None, Some(b"response fruit".as_slice())),
        (
            "CE",
            Some(b"request fruit".as_slice()),
            Some(b"response fruit".as_slice()),
        ),
        ("B", None, None),
    ] {
        let rules = Engine
            .load(&format!(
                "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts {parts}\nSecRequestBodyAccess Off\nSecResponseBodyAccess Off\n"
            ))
            .unwrap();
        let mut tx = rules.transaction(
            Request::new("GET")
                .with_request_body(b"request fruit")
                .with_response_body(b"response fruit"),
        );
        tx.process_request_headers().unwrap();
        tx.process_request_body().unwrap();
        tx.process_response_body().unwrap();
        tx.process_logging().unwrap();
        let sections = tx.audit_sections().unwrap();
        assert_eq!(
            sections
                .iter()
                .find(|s| s.part == AuditLogPart::C)
                .and_then(|s| s.request_body),
            expected_request,
            "request access off, parts={parts}"
        );
        assert_eq!(
            sections
                .iter()
                .find(|s| s.part == AuditLogPart::E)
                .and_then(|s| s.response_body),
            expected_response,
            "response access off, parts={parts}"
        );
    }

    // Processing limits inspection to a prefix, but this Rust projection is
    // the borrowed host-attached body, not the inspected parser input.
    let rules = Engine
        .load("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts CE\nSecRequestBodyLimit 5\nSecRequestBodyLimitAction ProcessPartial\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 5\nSecResponseBodyLimitAction ProcessPartial\n")
        .unwrap();
    let mut tx = rules.transaction(
        Request::new("GET")
            .with_headers(&[Header {
                name: b"Content-Type",
                value: b"text/plain",
            }])
            .with_response_headers(&[Header {
                name: b"Content-Type",
                value: b"text/plain",
            }])
            .with_request_body(b"apple pear")
            .with_response_body(b"mango plum"),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap();
    tx.process_response_body().unwrap();
    assert_eq!(
        tx.request_body_decision().unwrap().inspected_body(),
        b"apple"
    );
    tx.process_logging().unwrap();
    let sections = tx.audit_sections().unwrap();
    assert_eq!(
        sections
            .iter()
            .find(|s| s.part == AuditLogPart::C)
            .unwrap()
            .request_body,
        Some(&b"apple pear"[..])
    );
    assert_eq!(
        sections
            .iter()
            .find(|s| s.part == AuditLogPart::E)
            .unwrap()
            .response_body,
        Some(&b"mango plum"[..])
    );
}
