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

#[test]
fn multiple_roots_expand_in_order_with_independent_bases_and_origins() {
    use modsec::EngineConfig;
    let dir = scratch();
    for base in ["first", "second"] {
        fs::create_dir_all(dir.join(base)).unwrap();
    }
    for (base, signature) in [("first", "pear/1"), ("second", "mango/2")] {
        fs::write(dir.join(base).join("fruit.conf"), format!(
            "SecComponentSignature \"{signature}\"\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:{},phase:1,pass,msg:'{base}'\"\n",
            if base == "first" { 41001 } else { 41002 }
        )).unwrap();
    }
    let first = dir.join("first/root.conf");
    let second = dir.join("second/root.conf");
    let roots = [
        ("SecRuleEngine On\nInclude fruit.conf\n", first.clone()),
        ("Include fruit.conf\n", second.clone()),
    ];
    let set = Engine.load_with_sources_and_includes(&roots).unwrap();
    assert_eq!(set.component_signatures(), &["pear/1\"", "mango/2\""]);
    assert_eq!(
        set.rule_origin(41001).unwrap().path(),
        dir.join("first/fruit.conf")
    );
    assert_eq!(set.rule_origin(41001).unwrap().line(), 2);
    assert_eq!(
        set.rule_origin(41002).unwrap().path(),
        dir.join("second/fruit.conf")
    );
    assert_eq!(set.rule_origin(41002).unwrap().line(), 2);
    let mut tx = set.transaction(Request::new("PEAR"));
    tx.process_request_headers().unwrap();
    assert_eq!(
        tx.messages().iter().map(|m| m.rule_id).collect::<Vec<_>>(),
        [41001, 41002]
    );
    assert_eq!(
        tx.messages()
            .iter()
            .filter_map(|message| message.message.as_deref())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );

    let reversed = [
        (roots[1].0, roots[1].1.clone()),
        (roots[0].0, roots[0].1.clone()),
    ];
    let set = Engine.load_with_sources_and_includes(&reversed).unwrap();
    assert_eq!(set.component_signatures(), &["mango/2\"", "pear/1\""]);
    assert!(
        Engine
            .load_with_sources_and_includes(&[])
            .unwrap()
            .component_signatures()
            .is_empty()
    );
    assert_eq!(
        Engine
            .load_with_sources_and_includes(&[roots[0].clone()])
            .unwrap()
            .component_signatures(),
        &["pear/1\""]
    );

    // Configured API remains the same combined-stream compiler.
    let config = EngineConfig::default();
    assert!(
        Engine
            .load_with_sources_and_includes_and_config(&roots, &config)
            .is_ok()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn memory_root_receipt_captures_actual_ordered_reads_only_when_requested() {
    use modsec::Engine;
    let dir = scratch().join("receipt");
    fs::create_dir_all(dir.join("nested")).unwrap();
    fs::write(dir.join("fruit.conf"), "SecRuleEngine On\n").unwrap();
    fs::write(dir.join("nested/empty.conf"), "").unwrap();
    fs::write(dir.join("nested/container.conf"), "Include empty.conf\n").unwrap();
    let source = "Include fruit.conf\nInclude nested/container.conf\nInclude fruit.conf\n";
    let root = dir.join("memory.conf");
    let (rules, reads) = Engine
        .load_with_source_and_includes_with_receipt(source, &root)
        .unwrap();
    assert_eq!(reads.len(), 4);
    assert_eq!(reads[0].bytes, b"SecRuleEngine On\n");
    assert_eq!(reads[1].bytes, b"Include empty.conf\n");
    assert_eq!(reads[2].bytes, b"");
    assert_eq!(reads[3].bytes, b"SecRuleEngine On\n");
    assert_eq!(reads[0].ancestry, Vec::<std::path::PathBuf>::new());
    assert_eq!(
        reads[0].resolved_path,
        fs::canonicalize(dir.join("fruit.conf")).unwrap()
    );
    assert_eq!(
        reads[2].ancestry,
        vec![fs::canonicalize(dir.join("nested/container.conf")).unwrap()]
    );
    assert_eq!(reads[3].resolved_path, reads[0].resolved_path);
    assert!(rules.component_signatures().is_empty());
    assert!(!root.exists());

    // The capture switch does not change normal selected-marker behavior.
    let marker = "SecComponentSignature \"pear/7\"\n";
    fs::write(dir.join("fruit.conf"), marker).unwrap();
    let source = "Include fruit.conf\n";
    let ordinary = Engine.load_with_source_and_includes(source, &root).unwrap();
    let (captured, receipt) = Engine
        .load_with_source_and_includes_with_receipt(source, &root)
        .unwrap();
    assert_eq!(
        ordinary.component_signatures(),
        captured.component_signatures()
    );
    assert_eq!(receipt[0].bytes, marker.as_bytes());

    // Receipts retain the bytes consumed before a later filesystem mutation.
    fs::write(
        dir.join("fruit.conf"),
        "SecComponentSignature \"apple/1\"\n",
    )
    .unwrap();
    assert_eq!(receipt[0].bytes, marker.as_bytes());

    use modsec::{EngineConfig, Operator, OperatorError};
    #[derive(Debug)]
    struct Always;
    impl Operator for Always {
        fn evaluate(&self, _value: &[u8], _parameter: &[u8]) -> Result<bool, OperatorError> {
            Ok(true)
        }
    }
    let mut configured = EngineConfig::default();
    configured
        .operators_mut()
        .register("always", Always)
        .unwrap();
    fs::write(
        dir.join("fruit.conf"),
        "SecRule REQUEST_METHOD \"@always\" \"id:43001,phase:1,pass,msg:'configured fruit'\"\n",
    )
    .unwrap();
    let configured_source = "Include fruit.conf\n";
    let (configured_rules, configured_reads) = Engine
        .load_with_source_and_includes_with_config_and_receipt(
            configured_source,
            &root,
            &configured,
        )
        .unwrap();
    assert_eq!(
        configured_reads[0].bytes,
        fs::read(dir.join("fruit.conf")).unwrap()
    );
    let mut transaction = configured_rules.transaction(modsec::Request::new("anything"));
    transaction.process_request_headers().unwrap();
    assert_eq!(transaction.messages()[0].rule_id, 43001);

    // A later failing include must not expose partial receipts.
    let failed = Engine.load_with_source_and_includes_with_receipt(
        "Include fruit.conf\nInclude absent.conf\n",
        &root,
    );
    assert!(matches!(failed, Err(SourceError::Io { .. })));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn receipt_and_ordinary_loaders_preserve_nested_physical_failure_origin() {
    use modsec::{EngineConfig, LoadErrorKind};
    let dir = scratch();
    fs::create_dir_all(dir.join("nested")).unwrap();
    let root = dir.join("memory.conf");
    let child = dir.join("nested/child.conf");
    // Keep the failing rule's physical line distinct from its flattened line.
    let child_bytes = "# fruit child\nSecRule REQUEST_METHOD \"@fruit-no-such-operator\" \"id:43111,phase:1,pass\"\n";
    fs::write(&child, child_bytes).unwrap();
    fs::write(
        dir.join("nested/container.conf"),
        "# container\nInclude child.conf\n",
    )
    .unwrap();
    let root_bytes = "# root\nInclude nested/container.conf\n";
    for config in [None, Some(EngineConfig::default())] {
        let ordinary = match &config {
            Some(config) => {
                Engine.load_with_source_and_includes_and_config(root_bytes, &root, config)
            }
            None => Engine.load_with_source_and_includes(root_bytes, &root),
        }
        .unwrap_err();
        let captured = match &config {
            Some(config) => Engine
                .load_with_source_and_includes_with_config_and_receipt(root_bytes, &root, config)
                .map(|v| v.0),
            None => Engine
                .load_with_source_and_includes_with_receipt(root_bytes, &root)
                .map(|v| v.0),
        }
        .unwrap_err();
        for error in [ordinary, captured] {
            match error {
                SourceError::RuleAt { path, source } => {
                    assert_eq!(path, child);
                    assert_eq!(source.line(), 2);
                    assert_eq!(source.kind(), LoadErrorKind::Unsupported);
                }
                other => panic!("unexpected diagnostic: {other}"),
            }
        }
    }
    assert_eq!(fs::read(&child).unwrap(), child_bytes.as_bytes());
    fs::remove_dir_all(dir).unwrap();
}

mod include_diagnostic_prototype {
    use super::*;
    use modsec::{EngineConfig, SourceFailure};

    fn check(
        failure: SourceFailure,
        parent: &std::path::Path,
        line: usize,
        child: &std::path::Path,
    ) {
        let site = failure.include.unwrap();
        assert_eq!(site.path, parent);
        assert_eq!(site.line, line);
        match failure.error {
            SourceError::Io { path, source } => {
                assert_eq!(path, child);
                assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
                assert!(source.raw_os_error().is_some());
            }
            other => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn direct_nested_and_memory_retain_innermost_physical_declaration() {
        let dir = scratch();
        fs::create_dir_all(&dir).unwrap();
        let root = dir.join("apple.conf");
        let pear = dir.join("pear.conf");
        let absent = dir.join("plum.conf");
        let config = EngineConfig::default();
        let text = "# apple\r\n\r\nInclude pear.conf\r\n";
        fs::write(&root, text).unwrap();
        for line in [2, 4] {
            fs::write(
                &pear,
                format!("{}Include plum.conf\n", "# pear\n".repeat(line - 1)),
            )
            .unwrap();
            for capture in [false, true] {
                check(
                    Engine
                        .load_file_with_diagnostics(&root, &config, capture)
                        .unwrap_err(),
                    &pear,
                    line,
                    &absent,
                );
                check(
                    Engine
                        .load_with_source_and_includes_with_diagnostics(
                            text, &root, &config, capture,
                        )
                        .unwrap_err(),
                    &pear,
                    line,
                    &absent,
                );
                check(
                    Engine
                        .load_with_source_and_includes_with_diagnostics(
                            "\n# apple\nInclude plum.conf\n",
                            &root,
                            &config,
                            capture,
                        )
                        .unwrap_err(),
                    &root,
                    3,
                    &absent,
                );
            }
            assert!(
                matches!(Engine.load_file(&root), Err(SourceError::Io { path, source }) if path == absent && source.kind() == std::io::ErrorKind::NotFound)
            );
        }
        fs::write(&pear, "# pear\nSecRuleEngine On\n").unwrap();
        let (rules, reads) = Engine
            .load_file_with_diagnostics(&root, &config, true)
            .unwrap();
        assert!(rules.component_signatures().is_empty());
        assert_eq!(reads.len(), 2);
        let failure = Engine
            .load_file_with_diagnostics(&absent, &config, true)
            .unwrap_err();
        assert!(failure.include.is_none());
        assert!(
            matches!(failure.error, SourceError::Io { path, source } if path == absent && source.kind() == std::io::ErrorKind::NotFound)
        );
        for source in ["", "# apple\n\n"] {
            let (_, reads) = Engine
                .load_with_source_and_includes_with_diagnostics(source, &root, &config, true)
                .unwrap();
            assert!(reads.is_empty());
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

mod terminal_tag_physical_suffix {
    use super::*;

    #[test]
    fn include_preserves_internal_crlf_and_native_parent_ending() {
        let dir = scratch();
        fs::create_dir_all(&dir).unwrap();
        let root = dir.join("apple.conf");
        let child = dir.join("pear.conf");
        for ending in ["\n", "\r\n"] {
            let parent = format!("SecRuleEngine On{ending}Include pear.conf{ending}");
            fs::write(&root, &parent).unwrap();
            for closed in [false, true] {
                let text = if closed {
                    format!(
                        "# pear{ending}SecRule REQUEST_METHOD \"@streq GET\" \"id:92802,phase:1,pass,log,msg:'pear',tag:'plum'\""
                    )
                } else {
                    format!(
                        "# pear{ending}SecRule REQUEST_METHOD \"@streq GET\" \"id:92802,phase:1,pass,log,msg:'pear',tag:'nectarine\"{ending}plum"
                    )
                };
                fs::write(&child, &text).unwrap();
                let canonical = fs::canonicalize(&child).unwrap();
                let file = Engine.load_file(&root).unwrap();
                let memory = Engine
                    .load_with_source_and_includes(&parent, &root)
                    .unwrap();
                let direct = Engine.load_file(&child).unwrap();
                for (rules, included) in [(&file, true), (&memory, true), (&direct, false)] {
                    let expected = if closed {
                        "plum".to_owned()
                    } else {
                        format!(
                            "nectarine\"{ending}plum{}",
                            if included { ending } else { "" }
                        )
                    };
                    assert_eq!(rules.rule_origin(92802).unwrap().path(), canonical);
                    assert_eq!(rules.rule_origin(92802).unwrap().line(), 2);
                    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
                    tx.process_request_headers().unwrap();
                    assert_eq!(tx.messages().len(), 1);
                    assert_eq!(tx.messages()[0].message.as_deref(), Some("pear"));
                    assert_eq!(tx.messages()[0].tags, [expected]);
                    let context = &tx.message_contexts()[0];
                    assert_eq!(context.phase, 1);
                    assert_eq!(context.origin.as_ref().unwrap().path, canonical);
                    assert_eq!(context.origin.as_ref().unwrap().line, 2);
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
