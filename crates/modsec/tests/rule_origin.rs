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
