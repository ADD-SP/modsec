use modsec::{Engine, SourceError};
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

fn scratch() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "modsec-memory-include-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

#[test]
fn explicit_memory_root_expands_child_without_materializing_root() {
    let dir = scratch();
    fs::create_dir_all(dir.join("parts")).unwrap();
    fs::write(
        dir.join("parts/child.conf"),
        "SecComponentSignature \"pear/2\"\n",
    )
    .unwrap();
    let root = dir.join("not-created.conf");
    let rules = Engine.load_with_source_and_includes(
        "SecComponentSignature \"apple/1\"\nInclude parts/child.conf\nSecComponentSignature \"plum/3\"\n",
        &root,
    ).unwrap();
    assert_eq!(
        rules.component_signatures(),
        &["apple/1\"", "pear/2\"", "plum/3\""]
    );
    assert!(!root.exists());
    assert!(Engine.load("Include parts/child.conf\n").is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn explicit_memory_root_reports_missing_child_and_child_parse_error() {
    let dir = scratch();
    fs::create_dir_all(&dir).unwrap();
    let missing = Engine
        .load_with_source_and_includes("Include absent.conf\n", dir.join("memory.conf"))
        .unwrap_err();
    assert!(matches!(missing, SourceError::Io { .. }));
    fs::write(dir.join("broken.conf"), "SecUnknownDirective x\n").unwrap();
    let error = Engine
        .load_with_source_and_includes("Include broken.conf\n", dir.join("memory.conf"))
        .unwrap_err();
    match error {
        SourceError::RuleAt { path, source } => {
            assert_eq!(path, dir.join("broken.conf"));
            assert_eq!(source.line(), 1);
        }
        other => panic!("unexpected error: {other}"),
    }
    fs::remove_dir_all(dir).unwrap();
}
