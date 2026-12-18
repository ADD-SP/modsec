//! Hermetic public-API regression for in-memory-root Include expansion.
use modsec::Engine;
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture(std::path::PathBuf);
impl Fixture {
    fn new() -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "modsec-reg-include-{}-{unique}",
            std::process::id()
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
fn memory_root_wildcard_reads_only_matches_in_order_and_propagates_errors() {
    let fixture = Fixture::new();
    let root = &fixture.0;
    fs::write(
        root.join("a.conf"),
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:901,phase:1,pass,msg:'a'\"\n",
    )
    .unwrap();
    fs::write(
        root.join("b.conf"),
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:902,phase:1,pass,msg:'b'\"\n",
    )
    .unwrap();
    fs::write(root.join("sibling.txt"), "must not be read as a rule\n").unwrap();

    let source = "Include *.conf\n";
    let origin = root.join("virtual.conf");
    let (rules, reads) = Engine
        .load_with_source_and_includes_with_receipt(source, &origin)
        .unwrap();
    assert_eq!(reads.len(), 2);
    assert_eq!(
        reads[0].resolved_path,
        fs::canonicalize(root.join("a.conf")).unwrap()
    );
    assert_eq!(
        reads[1].resolved_path,
        fs::canonicalize(root.join("b.conf")).unwrap()
    );
    assert!(
        !reads
            .iter()
            .any(|read| read.resolved_path.ends_with("sibling.txt"))
    );
    let ids: Vec<_> = rules
        .enrolled_rules()
        .filter_map(|rule| rule.declared_id)
        .collect();
    assert_eq!(ids, [901, 902]);

    let missing = Engine.load_with_source_and_includes(source, root.join("elsewhere/virtual.conf"));
    assert!(missing.is_err(), "missing wildcard matches must propagate");
    fs::write(root.join("bad.conf"), "not valid rule syntax ???\n").unwrap();
    let invalid = Engine.load_with_source_and_includes(source, &origin);
    assert!(
        invalid.is_err(),
        "errors in matched children must propagate"
    );
}

#[test]
fn memory_root_wildcard_sibling_directory_is_not_implicitly_traversed() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.0.join("nested")).unwrap();
    fs::write(fixture.0.join("nested/hidden.conf"), "not loaded\n").unwrap();
    let result = Engine.load_with_source_and_includes(
        "SecRuleEngine On\nInclude *.conf\n",
        Path::new(&fixture.0).join("virtual.conf"),
    );
    assert!(
        result.is_err(),
        "empty local glob should fail rather than broaden access"
    );
}
