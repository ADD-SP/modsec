use modsec::{Engine, Outcome, Request, RuleLabelLookup, RuleSeverityOrigin, Severity};

const EXPLICIT: &str =
    include_str!("../../../../verification/rule-metadata-expansion/explicit.conf");
const ABSENT: &str = include_str!("../../../../verification/rule-metadata-expansion/absent.conf");
const INHERITED: &str =
    include_str!("../../../../verification/rule-metadata-expansion/inherited.conf");

// Member order matches the shared literal configs: id, rev, severity, accuracy,
// maturity, ver, version. Each has five family/delimiter aliases and uppercase
// member control. The family is case-insensitive; member bytes are not.
fn projection(id: &str, revision: &str, severity: &str) -> String {
    [id, revision, severity, "", "", "", ""]
        .into_iter()
        .flat_map(|value| [value, value, value, value, value, ""])
        .map(|value| format!("[{value}]"))
        .collect::<Vec<_>>()
        .join("|")
}

fn check(source: &str, revision: &str, severity: &str) {
    let rules = Engine.load(source).unwrap();
    let copied = format!("fruit-{}", projection("259001", revision, severity));
    let rendered = format!("garden {}", projection("", "", ""));
    for method in [b"GET".as_slice(), b"POST", b"GET"] {
        let mut tx = rules.transaction(Request::with_uri(method, b"/garden"));
        assert_eq!(tx.tx_get("copy").unwrap(), None);
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        if method == b"POST" {
            assert!(tx.messages().is_empty());
            assert_eq!(tx.tx_get("copy").unwrap(), None);
        } else {
            assert_eq!(tx.tx_get("copy").unwrap(), Some(copied.as_bytes()));
            assert_eq!(tx.messages().len(), 2);
            assert_eq!(tx.messages()[0].rule_id, 259001);
            assert_eq!(tx.messages()[0].message.as_deref(), Some(rendered.as_str()));
            assert_eq!(tx.messages()[0].logdata.as_deref(), Some(rendered.as_str()));
            assert_eq!(tx.messages()[1].rule_id, 259002);
            assert_eq!(tx.messages()[1].message.as_deref(), Some("readback"));
            assert_eq!(tx.messages()[1].logdata.as_deref(), Some(copied.as_str()));
        }
    }
}

#[test]
fn explicit_dictionary_aliases_are_distinct_from_retained_and_typed_metadata() {
    check(EXPLICIT, "007", "5");
    let rules = Engine.load(EXPLICIT).unwrap();
    let RuleLabelLookup::Rule(label) = rules.rule_label(259001) else {
        panic!("ordinary rule must have a label");
    };
    assert_eq!(label.revision, Some("007"));
    assert_eq!(label.version, Some("orchard"));
    assert_eq!(label.severity, Some(&Severity::Notice));
    assert_eq!(label.accuracy, Some(8));
    assert_eq!(label.maturity, Some(7));
    assert_eq!(label.severity_origin, RuleSeverityOrigin::Explicit);
}

#[test]
fn absent_and_inherited_metadata_do_not_fabricate_dictionary_members() {
    check(ABSENT, "", "");
    check(INHERITED, "", "");
    let rules = Engine.load(INHERITED).unwrap();
    let RuleLabelLookup::Rule(label) = rules.rule_label(259001) else {
        panic!("ordinary rule must have a label");
    };
    assert_eq!(label.severity, None);
    assert_eq!(label.effective_severity, Some(&Severity::Warning));
    assert_eq!(label.severity_origin, RuleSeverityOrigin::PhaseDefault);
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].severity, Some(Severity::Warning));
}

#[test]
fn numeric_zero_and_debug_boundaries_preserve_literal_controls() {
    for (declaration, expected) in [("0", "0"), ("DEBUG", "7"), ("7", "7")] {
        let source = EXPLICIT.replace("severity:NOTICE", &format!("severity:{declaration}"));
        check(&source, "007", expected);
    }
    let literal = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:259010,phase:1,pass,log,rev:'007',msg:'garden-id-rev-severity',logdata:'orchard-8-7',setvar:TX.copy=fruit-007\"";
    let rules = Engine.load(literal).unwrap();
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("copy").unwrap(), Some(b"fruit-007".as_slice()));
        assert_eq!(
            tx.messages()[0].message.as_deref(),
            Some("garden-id-rev-severity")
        );
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some("orchard-8-7"));
    }
}

#[test]
fn invalid_metadata_and_unrelated_macro_errors_remain_errors() {
    assert!(
        Engine
            .load(&EXPLICIT.replace("severity:NOTICE", "severity:orchard"))
            .is_err()
    );
    let rules = Engine.load(EXPLICIT).unwrap();
    // Keep unsupported families rejected, instead of treating every unknown
    // interpolation as an empty RULE dictionary member.
    let invalid = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:259020,phase:1,pass,log,msg:'%{ORCHARD:fruit}'\"";
    let rules_with_error = Engine.load(invalid).unwrap();
    let mut tx = rules_with_error.transaction(Request::with_uri(b"GET", b"/garden"));
    assert!(tx.process_request_headers().is_err());
    // A valid metadata-rich ruleset is still usable after a failed load.
    let mut valid = rules.transaction(Request::with_uri(b"GET", b"/garden"));
    assert_eq!(valid.process_request_headers().unwrap(), Outcome::Continue);
}
