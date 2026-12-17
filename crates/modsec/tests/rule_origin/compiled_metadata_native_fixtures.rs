use modsec::{Engine, Request, RuleLabelLookup, RuleSeverityOrigin, Severity};

fn source(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/compiled-rule-metadata/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("checked-in native comparison fixture")
}
fn label<'a>(rules: &'a modsec::RuleSet, id: u64) -> modsec::RuleLabel<'a> {
    match rules.rule_label(id) {
        RuleLabelLookup::Rule(label) => label,
        other => panic!("expected fixture rule {id}: {other:?}"),
    }
}

#[test]
fn native_accepted_plain_configurations_preserve_shared_metadata_and_records() {
    let engine = Engine;
    for (name, id, message, data, severity, tags) in [
        (
            "explicit.conf",
            184601,
            Some("apple"),
            Some("pear"),
            Some(3),
            vec!["plum"],
        ),
        (
            "absent.conf",
            184602,
            Some("apple"),
            Some("pear"),
            None,
            vec![],
        ),
        (
            "zero.conf",
            184603,
            Some("apple"),
            Some("pear"),
            Some(0),
            vec![],
        ),
        (
            "one_phase_before.conf",
            184604,
            Some("banana"),
            Some("peach"),
            Some(4),
            vec!["kiwi", "plum"],
        ),
        (
            "one_phase_after.conf",
            184605,
            Some("banana"),
            Some("peach"),
            Some(4),
            vec!["kiwi", "plum"],
        ),
        (
            "override.conf",
            184608,
            Some("apple"),
            Some("pear"),
            Some(3),
            vec!["kiwi", "plum"],
        ),
        (
            "only_other_phase.conf",
            184609,
            None,
            None,
            None,
            vec!["plum"],
        ),
    ] {
        let rules = engine
            .load(&source(name))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let label = label(&rules, id);
        assert_eq!(label.message, message, "{name}");
        assert_eq!(label.logdata, data, "{name}");
        assert_eq!(label.tags, tags, "{name}");
        match severity {
            Some(n) => assert_eq!(
                label.effective_severity,
                Some(&Severity::Numeric(n)),
                "{name}"
            ),
            None => assert_eq!(label.effective_severity, None, "{name}"),
        }
        if name == "explicit.conf" || name == "zero.conf" || name == "override.conf" {
            assert_eq!(
                label.severity_origin,
                RuleSeverityOrigin::Explicit,
                "{name}"
            );
            assert_eq!(
                label.severity,
                severity.map(Severity::Numeric).as_ref(),
                "{name}"
            );
        } else {
            assert_eq!(label.severity, None, "{name}");
        }
        match name {
            "explicit.conf" | "override.conf" => {
                assert_eq!(
                    (label.accuracy, label.maturity),
                    (Some(8), Some(7)),
                    "{name}"
                );
            }
            "zero.conf" => assert_eq!(
                (label.accuracy, label.maturity),
                (Some(0), Some(0)),
                "{name}"
            ),
            _ => assert_eq!((label.accuracy, label.maturity), (None, None), "{name}"),
        }
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1, "{name}");
        assert_eq!(tx.messages()[0].message.as_deref(), message, "{name}");
        assert_eq!(tx.messages()[0].logdata.as_deref(), data, "{name}");
        if let Some(n) = severity {
            assert_eq!(
                tx.messages()[0].severity,
                Some(Severity::Numeric(n)),
                "{name}"
            );
        }
    }
}

#[test]
fn native_two_phase_fixture_repeats_retained_records_in_fresh_transactions() {
    let rules = Engine.load(&source("two_phases.conf")).unwrap();
    for (id, phase, msg, data, severity, tags) in [
        (184606, 1, "banana", "peach", 4, ["kiwi", "plum"]),
        (184607, 2, "mango", "melon", 2, ["fig", "plum"]),
    ] {
        let label = label(&rules, id);
        assert_eq!(
            (label.phase, label.message, label.logdata),
            (phase, Some(msg), Some(data))
        );
        assert_eq!(label.effective_severity, Some(&Severity::Numeric(severity)));
        assert_eq!(label.severity_origin, RuleSeverityOrigin::PhaseDefault);
        assert_eq!(label.tags, tags);
    }
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].rule_id, 184606);
        assert_eq!(tx.messages()[0].severity, Some(Severity::Numeric(4)));
        tx.process_request_body().unwrap();
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(tx.messages()[1].rule_id, 184607);
        assert_eq!(tx.messages()[1].severity, Some(Severity::Numeric(2)));
    }
}

#[test]
fn phase_defaults_do_not_bleed_and_native_empty_labels_are_recorded_as_a_gap() {
    let rules = Engine.load(&source("only_other_phase.conf")).unwrap();
    let label = label(&rules, 184609);
    assert_eq!(label.message, None);
    assert_eq!(label.logdata, None);
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/apple"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message, None);
    assert_eq!(tx.messages()[0].logdata, None);
}

#[test]
fn native_rejected_default_metadata_controls_remain_errors() {
    let engine = Engine;
    for name in ["default_maturity.conf", "default_accuracy.conf"] {
        assert!(engine.load(&source(name)).is_err(), "{name}");
    }
}

#[test]
fn ordinary_severity_labels_are_retained_and_projected_from_secaction_and_secrule() {
    let names = [
        "Emergency",
        "Alert",
        "Critical",
        "Error",
        "Warning",
        "Notice",
        "Info",
        "Debug",
    ];
    for (n, name) in names.iter().enumerate() {
        let rule_id = 184700 + n as u64;
        let config = format!(
            "SecRuleEngine On\nSecAction \"id:{},phase:1,pass,log,msg:'fruit action',severity:{}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{},phase:1,pass,log,msg:'fruit rule',severity:{}\"\n",
            rule_id,
            name.to_ascii_uppercase(),
            rule_id + 100,
            name
        );
        let rules = Engine.load(&config).unwrap();
        for (id, text) in [(rule_id, "fruit action"), (rule_id + 100, "fruit rule")] {
            let label = label(&rules, id);
            let expected = [
                Severity::Emergency,
                Severity::Alert,
                Severity::Critical,
                Severity::Error,
                Severity::Warning,
                Severity::Notice,
                Severity::Info,
                Severity::Debug,
            ][n]
                .clone();
            assert_eq!(label.severity, Some(&expected));
            assert_eq!(label.effective_severity, Some(&expected));
            let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
            tx.process_request_headers().unwrap();
            let message = tx.messages().iter().find(|m| m.rule_id == id).unwrap();
            assert_eq!(message.message.as_deref(), Some(text));
            assert_eq!(message.severity, Some(expected));
        }
        let mut nonmatching = rules.transaction(Request::with_uri(b"POST", b"/"));
        nonmatching.process_request_headers().unwrap();
        assert!(
            !nonmatching
                .messages()
                .iter()
                .any(|message| message.rule_id == rule_id + 100),
            "severity metadata does not make the ordinary rule match"
        );
    }
    let mixed_case = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecAction \"id:184795,phase:1,pass,log,severity:wArNiNg\"\n",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:184794,phase:1,pass,log,severity:wArNiNg\"\n",
        ))
        .unwrap();
    for id in [184795, 184794] {
        assert_eq!(label(&mixed_case, id).severity, Some(&Severity::Warning));
    }

    for bad in ["-1", "8.0", "fruit"] {
        let action = format!("SecAction \"id:184799,phase:1,pass,severity:{bad}\"\n");
        let rule = format!(
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:184798,phase:1,pass,severity:{bad}\"\n"
        );
        assert!(Engine.load(&action).is_err(), "SecAction {bad}");
        assert!(Engine.load(&rule).is_err(), "SecRule {bad}");
    }
    for (id, directive, severity) in [
        (
            184796,
            "SecAction \"id:184796,phase:1,pass,severity:8\"\n",
            8,
        ),
        (
            184797,
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:184797,phase:1,pass,severity:8\"\n",
            8,
        ),
    ] {
        let rules = Engine.load(directive).unwrap();
        let label = label(&rules, id);
        assert_eq!(label.severity, Some(&Severity::Numeric(severity)));
    }
}

#[test]
fn phase_default_severity_labels_numeric_values_and_rule_override_are_retained() {
    let names = [
        ("Emergency", Severity::Emergency),
        ("Alert", Severity::Alert),
        ("Critical", Severity::Critical),
        ("Error", Severity::Error),
        ("Warning", Severity::Warning),
        ("Notice", Severity::Notice),
        ("Info", Severity::Info),
        ("Debug", Severity::Debug),
    ];
    for (index, (name, severity)) in names.into_iter().enumerate() {
        let id = 184900 + index as u64;
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,log,msg:'fruit default',severity:{}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log,msg:'fruit rule'\"\n",
            if index % 2 == 0 {
                name.to_ascii_uppercase()
            } else {
                name.to_string()
            }
        );
        let rules = Engine.load(&source).unwrap();
        let label = label(&rules, id);
        assert_eq!(label.severity, None);
        assert_eq!(label.effective_severity, Some(&severity));
        assert_eq!(label.severity_origin, RuleSeverityOrigin::PhaseDefault);
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].rule_id, id);
        assert_eq!(tx.messages()[0].severity, Some(severity));
        assert_eq!(tx.messages()[0].message.as_deref(), Some("fruit rule"));
    }

    for numeric in 0..=7 {
        let id = 185000 + numeric as u64;
        let inherited_id = id + 100;
        let source = format!(
            "SecRuleEngine On\nSecDefaultAction \"phase:1,pass,log,severity:{}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log,msg:'fruit numeric',severity:7\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:{inherited_id},phase:1,pass,log,msg:'fruit inherited'\"\n",
            numeric
        );
        let rules = Engine.load(&source).unwrap();
        let explicit = label(&rules, id);
        assert_eq!(explicit.severity, Some(&Severity::Numeric(7)));
        assert_eq!(explicit.effective_severity, Some(&Severity::Numeric(7)));
        assert_eq!(explicit.severity_origin, RuleSeverityOrigin::Explicit);
        let inherited = label(&rules, inherited_id);
        assert_eq!(inherited.severity, None);
        assert_eq!(
            inherited.effective_severity,
            Some(&Severity::Numeric(numeric))
        );
        assert_eq!(inherited.severity_origin, RuleSeverityOrigin::PhaseDefault);
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        tx.process_request_headers().unwrap();
        assert_eq!(tx.messages().len(), 1);
        assert_eq!(tx.messages()[0].severity, Some(Severity::Numeric(7)));
    }

    for bad in ["-1", "8.0", "fruit"] {
        let source = format!(
            "SecDefaultAction \"phase:1,pass,log,severity:{bad}\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:185100,phase:1,pass\"\n"
        );
        assert!(Engine.load(&source).is_err(), "{bad}");
    }
}
