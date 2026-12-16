use modsec::{Engine, RuleLabelLookup, RuleSeverityOrigin, Severity};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

#[test]
fn inspects_finalized_static_labels_without_runtime_expansion() {
    let engine = Engine;
    let source = concat!(
        "SecDefaultAction \"phase:1,pass,log,msg:'inherited'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70101,phase:1,pass,logdata:'raw=%{REQUEST_METHOD}',tag:pear,tag:apple,ver:v1,rev:r2\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70102,phase:1,pass,msg:'fruit-banana',tag:banana\"\n",
    );
    let first = engine.load(source).unwrap();
    let second = engine
        .load("SecRule REQUEST_METHOD \"@streq GET\" \"id:70101,phase:2,pass,msg:'fresh'\"")
        .unwrap();
    match first.rule_label(70101) {
        RuleLabelLookup::Rule(label) => {
            assert_eq!(label.phase, 1);
            assert_eq!(label.message, Some("inherited"));
            assert_eq!(label.logdata, Some("raw=%{REQUEST_METHOD}"));
            assert_eq!(label.tags, ["pear", "apple"]);
            assert_eq!(label.version, Some("v1"));
            assert_eq!(label.revision, Some("r2"));
            assert_eq!(label.severity, None);
            assert_eq!(label.effective_severity, None);
            assert_eq!(label.severity_origin, RuleSeverityOrigin::Absent);
            assert_eq!((label.accuracy, label.maturity), (None, None));
        }
        other => panic!("unexpected result: {other:?}"),
    }
    assert!(
        matches!(first.rule_label(70102), RuleLabelLookup::Rule(label) if label.message == Some("fruit-banana"))
    );
    assert_eq!(first.rule_label(99999), RuleLabelLookup::Unknown);
    assert!(
        matches!(second.rule_label(70101), RuleLabelLookup::Rule(label) if label.phase == 2 && label.message == Some("fresh"))
    );
    let error = engine.load("SecRule this is malformed").unwrap_err();
    assert_eq!(error.kind(), modsec::LoadErrorKind::Syntax);
}

#[test]
fn readback_keeps_explicit_and_late_phase_default_metadata_distinct() {
    let rules = Engine.load(concat!(
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70110,phase:1,pass,severity:WARNING,accuracy:'7',maturity:'8'\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:70111,phase:1,pass\"\n",
        "SecDefaultAction \"phase:1,pass,severity:4\"\n",
    )).unwrap();
    assert!(
        matches!(rules.rule_label(70110), RuleLabelLookup::Rule(label)
        if label.severity == Some(&Severity::Warning)
            && label.effective_severity == Some(&Severity::Warning)
            && label.severity_origin == RuleSeverityOrigin::Explicit
            && (label.accuracy, label.maturity) == (Some(7), Some(8)))
    );
    assert!(
        matches!(rules.rule_label(70111), RuleLabelLookup::Rule(label)
        if label.severity.is_none()
            && label.effective_severity == Some(&Severity::Numeric(4))
            && label.severity_origin == RuleSeverityOrigin::PhaseDefault
            && label.accuracy.is_none() && label.maturity.is_none())
    );
    let mut a = rules.transaction(modsec::Request::new("GET"));
    let mut b = rules.transaction(modsec::Request::new("POST"));
    a.process_request_headers().unwrap();
    b.process_request_headers().unwrap();
    assert_eq!(a.messages().len(), 2);
    assert!(b.messages().is_empty());
}

#[test]
fn late_phase_defaults_match_retained_records_across_phases_and_transactions() {
    let rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:184606,phase:1,pass,log,tag:'plum'\"\n",
            "SecRule REQUEST_URI \"@streq /apple\" \"id:184607,phase:2,pass,log,tag:'plum'\"\n",
            "SecDefaultAction \"phase:1,pass,log,msg:'banana',logdata:'peach',severity:4,tag:'kiwi'\"\n",
            "SecDefaultAction \"phase:2,pass,log,msg:'mango',logdata:'melon',severity:2,tag:'fig'\"\n",
        ))
        .unwrap();

    for (id, phase, message, logdata, severity, tags) in [
        (184606, 1, "banana", "peach", 4, ["kiwi", "plum"]),
        (184607, 2, "mango", "melon", 2, ["fig", "plum"]),
    ] {
        assert!(matches!(rules.rule_label(id), RuleLabelLookup::Rule(label)
            if label.phase == phase
                && label.message == Some(message)
                && label.logdata == Some(logdata)
                && label.severity.is_none()
                && label.effective_severity == Some(&Severity::Numeric(severity))
                && label.severity_origin == RuleSeverityOrigin::PhaseDefault
                && label.tags == tags));
    }

    for _ in 0..2 {
        let mut tx = rules.transaction(modsec::Request::with_uri(b"GET", b"/apple"));
        tx.process_request_headers().unwrap();
        let phase_one = &tx.messages()[0];
        assert_eq!(phase_one.rule_id, 184606);
        assert_eq!(phase_one.message.as_deref(), Some("banana"));
        assert_eq!(phase_one.logdata.as_deref(), Some("peach"));
        assert_eq!(phase_one.severity, Some(Severity::Numeric(4)));
        assert_eq!(phase_one.tags, ["kiwi", "plum"]);

        tx.process_request_body().unwrap();
        let phase_two = &tx.messages()[1];
        assert_eq!(phase_two.rule_id, 184607);
        assert_eq!(phase_two.message.as_deref(), Some("mango"));
        assert_eq!(phase_two.logdata.as_deref(), Some("melon"));
        assert_eq!(phase_two.severity, Some(Severity::Numeric(2)));
        assert_eq!(phase_two.tags, ["fig", "plum"]);
    }
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "modsec-rule-origin-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn file_rule_origins_follow_typed_ids_and_include_locations() {
    let fixture = Fixture::new();
    let root = fixture.0.join("root.conf");
    let child = fixture.0.join("child.conf");
    fs::write(
        &child,
        "# child header\n\nSecRule REQUEST_METHOD \"@streq POST\" \"phase:1,id:202,pass\"\n",
    )
    .unwrap();
    fs::write(
        &root,
        "SecRuleEngine On\n# root rule\nSecRule REQUEST_METHOD \"@streq GET\" \"id:101,phase:1,pass\"\nInclude child.conf\n",
    )
    .unwrap();

    let rules = Engine.load_file(&root).unwrap();
    let root_origin = rules.rule_origin(101).unwrap();
    assert_eq!(root_origin.path(), fs::canonicalize(&root).unwrap());
    assert_eq!(root_origin.line(), 3);
    let child_origin = rules.rule_origin(202).unwrap();
    assert_eq!(child_origin.path(), fs::canonicalize(&child).unwrap());
    assert_eq!(child_origin.line(), 3);
    assert_eq!(rules.rule_origin(999), None);

    let memory = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:303,phase:1,pass\"")
        .unwrap();
    assert_eq!(memory.rule_origin(303), None);
}

#[test]
fn terminal_unclosed_tag_is_retained_only_at_physical_rule_end() {
    let engine = Engine;
    for (ending, expected_ending) in [("", ""), ("\n", "\n"), ("\r\n", "\r\n")] {
        let source = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \\
 \"@streq PATCH\" \"id:97603,phase:1,pass,log,tag:'basket.note-68!\"{ending}"
        );
        let rules = engine
            .load(&source)
            .unwrap_or_else(|error| panic!("{error}: {source:?}"));
        assert!(
            matches!(rules.rule_label(97603), RuleLabelLookup::Rule(label)
            if label.tags == [format!("basket.note-68!\"{expected_ending}")])
        );
        let mut tx = rules.transaction(modsec::Request::with_uri(b"PATCH", b"/"));
        tx.process_request_headers().unwrap();
        assert!(tx.messages().iter().any(|message| message.rule_id == 97603
            && message.tags == [format!("basket.note-68!\"{expected_ending}")]));
        let mut fresh = rules.transaction(modsec::Request::with_uri(b"GET", b"/"));
        fresh.process_request_headers().unwrap();
        assert!(
            !fresh
                .messages()
                .iter()
                .any(|message| message.rule_id == 97603)
        );
    }
    assert!(engine.load("SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97604,phase:1,pass,log,tag:'basket.note-68!'\"\n").is_ok());
    assert!(engine.load("SecRule REQUEST_METHOD \"@streq PATCH\" \"id:97605,phase:1,pass,log,tag:'basket note\"").is_err());
}
