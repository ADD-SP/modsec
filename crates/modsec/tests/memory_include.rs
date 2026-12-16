use modsec::{Engine, Request, SourceError};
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

#[test]
fn memory_and_file_roots_compile_same_nested_lf_and_crlf_inputs() {
    let dir = scratch();
    fs::create_dir_all(dir.join("parts")).unwrap();
    fs::write(
        dir.join("parts/nested.conf"),
        "SecComponentSignature \"plum/3\"\r\n",
    )
    .unwrap();
    fs::write(
        dir.join("parts/child.conf"),
        "SecComponentSignature \"pear/2\"\nInclude nested.conf\n",
    )
    .unwrap();
    let parent = "SecComponentSignature \"apple/1\"\r\nInclude parts/child.conf\r\n";
    let root = dir.join("parent.conf");
    fs::write(&root, parent).unwrap();
    let memory = Engine.load_with_source_and_includes(parent, &root).unwrap();
    let file = Engine.load_file(&root).unwrap();
    assert_eq!(memory.component_signatures(), file.component_signatures());
    assert_eq!(
        memory.component_signatures(),
        &["apple/1\"", "pear/2\"", "plum/3\""]
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn shared_native_physical_fixtures_match_order_and_caller_selected_location() {
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/memory_include");
    for relative in ["lf", "crlf", "nested"] {
        let root = fixture.join(relative).join("parent.conf");
        let bytes = fs::read_to_string(&root).unwrap();
        let memory = Engine.load_with_source_and_includes(&bytes, &root).unwrap();
        let file = Engine.load_file(&root).unwrap();
        assert_eq!(
            memory.component_signatures(),
            file.component_signatures(),
            "{relative}"
        );
        let mut tx = memory.transaction(Request::new("PLUM"));
        tx.process_request_headers().unwrap();
        let ids: Vec<_> = tx
            .messages()
            .iter()
            .map(|message| message.rule_id)
            .collect();
        let expected: &[u64] = if relative == "nested" {
            &[150601, 150604, 150602, 150603]
        } else {
            &[150601, 150602, 150603]
        };
        assert_eq!(ids, expected, "{relative}");
    }

    // Same parent bytes, different explicit identity: the caller selects another
    // ordinary local child without materializing a parent file at that identity.
    let bytes = fs::read_to_string(fixture.join("lf/parent.conf")).unwrap();
    let alternate_identity = fixture.join("alternate/parent.conf");
    assert!(!alternate_identity.exists());
    let rules = Engine
        .load_with_source_and_includes(&bytes, alternate_identity)
        .unwrap();
    assert_eq!(
        rules.component_signatures(),
        &["apple parent\"", "mango child\"", "plum parent\""]
    );
    let error = Engine
        .load_with_source_and_includes(&bytes, fixture.join("error/parent.conf"))
        .unwrap_err();
    match error {
        SourceError::RuleAt { path, source } => {
            assert_eq!(path, fixture.join("error/child.conf"));
            assert_eq!(source.line(), 2);
        }
        other => panic!("unexpected error: {other}"),
    }
    let missing_path = fixture.join("missing/parent.conf");
    let missing_bytes = fs::read_to_string(&missing_path).unwrap();
    assert!(matches!(
        Engine.load_with_source_and_includes(&missing_bytes, &missing_path),
        Err(SourceError::Io { .. })
    ));
}
