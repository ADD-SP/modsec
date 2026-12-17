use modsec::Engine;
use std::error::Error;
use std::fs;

#[test]
fn included_parse_errors_map_back_to_the_physical_child_file() {
    let root = std::env::temp_dir().join(format!("modsec-physical-span-{}", std::process::id()));
    let child = root.join("child.conf");
    fs::create_dir_all(&root).unwrap();
    let body = "# café\r\nSecRuleEngine On\r\nSecRule REQUEST_METHOD \"unterminated\r\n";
    fs::write(
        root.join("main.conf"),
        "Include child.conf\nInclude child.conf\n",
    )
    .unwrap();
    fs::write(&child, body).unwrap();
    let error = Engine.load_file(root.join("main.conf")).unwrap_err();
    let (path, source) = match error {
        modsec::SourceError::RuleAt { path, source } => (path, source),
        other => panic!("unexpected error: {other}"),
    };
    assert_eq!(path, fs::canonicalize(&child).unwrap());
    assert_eq!(source.line(), 3);
    let range = source
        .diagnostic_range()
        .expect("reliable child parser span");
    assert_eq!(range.start.line, 3);
    assert_eq!(range.start.byte, body.len() - 2); // before the final CRLF
    assert!(range.end.byte >= range.start.byte);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn included_single_quoted_bymsg_target_error_maps_to_child_line_in_order() {
    let root =
        std::env::temp_dir().join(format!("modsec-bymsg-quote-include-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let child = root.join("update.conf");
    fs::write(
        root.join("main.conf"),
        "SecRuleEngine On\nInclude update.conf\n",
    )
    .unwrap();
    fs::write(
        &child,
        "# local child fixture\nSECRULEUPDATETARGETBYMSG 'LoQuAt' 'ARGS_GET:crate'\n",
    )
    .unwrap();

    let error = Engine.load_file(root.join("main.conf")).unwrap_err();
    match error {
        modsec::SourceError::RuleAt { path, source } => {
            assert_eq!(path, fs::canonicalize(&child).unwrap());
            assert_eq!(source.line(), 2);
        }
        other => panic!("unexpected error: {other}"),
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn nested_repeated_includes_report_the_exact_failing_source_slice() {
    let root = std::env::temp_dir().join(format!("modsec-nested-span-{}", std::process::id()));
    let nested = root.join("nested");
    fs::create_dir_all(&nested).unwrap();
    let valid = nested.join("valid.conf");
    let failing = nested.join("failure.conf");
    let body = "# 🍎\r\nSecRuleEngine On\r\nSecRule REQUEST_METHOD \"unterminated\r\n";
    fs::write(root.join("main.conf"), "Include nested/parent.conf\n").unwrap();
    // Re-expand the same physical path successfully before the later parse fails.
    fs::write(&valid, "SecRuleEngine On\n").unwrap();
    fs::write(
        nested.join("parent.conf"),
        "Include valid.conf\nInclude valid.conf\nInclude failure.conf\n",
    )
    .unwrap();
    fs::write(&failing, body).unwrap();

    let error = Engine.load_file(root.join("main.conf")).unwrap_err();
    let (path, source) = match error {
        modsec::SourceError::RuleAt { path, source } => (path, source),
        other => panic!("unexpected error: {other}"),
    };
    assert_eq!(path, fs::canonicalize(&failing).unwrap());
    assert_eq!(source.line(), 3);
    let range = source
        .diagnostic_range()
        .expect("reliable nested parser span");
    assert_eq!(range.start.line, 3);
    assert_eq!(range.start.byte, body.len() - 2); // parser reports end before CRLF
    assert_eq!(&body[range.start.byte..range.end.byte], "");
    assert_eq!(
        &body[..range.start.byte],
        "# 🍎\r\nSecRuleEngine On\r\nSecRule REQUEST_METHOD \"unterminated"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn included_continuation_error_maps_to_child_eof_after_crlf_and_utf8_prefix() {
    let root =
        std::env::temp_dir().join(format!("modsec-continuation-span-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let child = root.join("child.conf");
    let body = "# café\r\nSecRuleEngine On\r\nSecRule REQUEST_METHOD \\\r\n  \"unterminated";
    fs::write(root.join("main.conf"), "Include child.conf\n").unwrap();
    fs::write(&child, body).unwrap();
    let error = Engine.load_file(root.join("main.conf")).unwrap_err();
    let source = match error {
        modsec::SourceError::RuleAt { path, source } => {
            assert_eq!(path, fs::canonicalize(&child).unwrap());
            source
        }
        other => panic!("unexpected error: {other}"),
    };
    let range = source.diagnostic_range().expect("mapped continued EOF");
    assert_eq!((range.start.line, range.start.byte), (4, body.len()));
    assert_eq!((range.end.line, range.end.byte), (4, body.len()));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn continued_final_action_typo_remains_a_rejection() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \\
  \"@streq POST\" \"id:1,phase:1,deny,typo:1\n";
    let error = Engine.load(source).unwrap_err();
    assert!(error.to_string().contains("unsupported action `typo`"));
}

#[test]
fn component_signature_quote_error_uses_the_front_end_parser_path() {
    let source = "SecRuleEngine On\nSecComponentSignature \\\n  \"fruit";
    let error = Engine.load(source).unwrap_err();
    assert!(error.source().is_some(), "parser cause is retained");
    let range = error.diagnostic_range().expect("ASCII source span");
    assert_eq!(range.start.line, 3); // parser EOF is after the continued physical line
    assert_eq!(range.start.byte, source.len());
    assert_eq!(range.end.byte, range.start.byte);
}

#[test]
fn recognized_declaration_failures_retain_parser_causes_and_ascii_locations() {
    for (prefix, malformed) in [
        ("SecComponentSignature ", "\"fruit"),
        ("SecRuleUpdateTargetById ", "12"),
        ("SecRuleUpdateActionById ", "12 deny"),
    ] {
        let source = format!("SecRuleEngine On\n{prefix}{malformed}");
        let error = Engine.load(&source).unwrap_err();
        assert!(error.source().is_some(), "{prefix}: {error}");
        let range = error.diagnostic_range().expect("parser byte offset");
        assert_eq!(range.start.line, 2, "{prefix}");
        // Keep the previous local-offset observations as evidence: the public
        // contract is a physical byte offset in the complete source document.
        let expected_byte = if prefix.contains("Signature") {
            source.find(malformed).unwrap() + 6
        } else if prefix.contains("Target") {
            source.find(malformed).unwrap() + malformed.len()
        } else {
            source.find("deny").unwrap()
        };
        assert_eq!(range.start.byte, expected_byte, "{prefix}");
        assert_eq!(range.start.byte, range.end.byte, "{prefix}");
    }
}

#[test]
fn declaration_eof_offsets_survive_lf_and_crlf_continuations() {
    for newline in ["\n", "\r\n"] {
        let source = format!("SecRuleEngine On{newline}SecRuleUpdateTargetById \\\n  12");
        let error = Engine.load(&source).unwrap_err();
        assert!(error.source().is_some());
        let range = error.diagnostic_range().expect("continued parser span");
        assert_eq!(range.start.line, 3);
        assert_eq!(range.start.byte, source.len());
        assert_eq!(range.end.byte, range.start.byte);
    }
}

#[test]
fn memory_declaration_offsets_are_document_relative_and_utf8_byte_based() {
    for newline in ["\n", "\r\n"] {
        let source =
            format!("SecRuleEngine On{newline}# prior text{newline}SecComponentSignature \"🍎");
        let error = Engine.load(&source).unwrap_err();
        assert!(error.source().is_some());
        let range = error.diagnostic_range().expect("signature parser span");
        assert_eq!(range.start.line, 3);
        assert_eq!(range.start.byte, source.len());
        assert_eq!(range.end.byte, source.len());
    }
}

#[test]
fn unicode_update_declaration_parser_offsets_remain_physical_bytes() {
    for (declaration, expected) in [
        ("SecRuleUpdateTargetById 🍎 REQUEST_METHOD", "🍎"),
        ("SecRuleUpdateActionById 🍎 deny", "🍎"),
    ] {
        let source = format!("SecRuleEngine On\n{declaration}");
        let error = Engine.load(&source).unwrap_err();
        assert!(error.source().is_some());
        let range = error.diagnostic_range().expect("typed declaration span");
        assert_eq!(range.start.line, 2);
        assert_eq!(
            &source[range.start.byte..range.end.byte],
            "",
            "diagnostic is zero-width at the token boundary"
        );
        let token = source.find(expected).unwrap();
        assert_eq!(range.start.byte, token);
    }
}

#[test]
fn file_and_include_declaration_spans_are_mapped_to_origin_bytes() {
    let root =
        std::env::temp_dir().join(format!("modsec-declaration-origin-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let child = root.join("child.conf");
    let child_text = "# 🍎\r\nSecRuleEngine On\r\nSecComponentSignature \"🍐";
    fs::write(root.join("main.conf"), "Include child.conf\n").unwrap();
    fs::write(&child, child_text).unwrap();
    let error = Engine.load_file(root.join("main.conf")).unwrap_err();
    let (path, source) = match error {
        modsec::SourceError::RuleAt { path, source } => (path, source),
        other => panic!("unexpected error: {other}"),
    };
    assert_eq!(path, fs::canonicalize(&child).unwrap());
    let range = source.diagnostic_range().expect("physical child span");
    assert_eq!(range.start.byte, child_text.len());
    assert_eq!(range.start.line, 3);
    fs::remove_dir_all(root).unwrap();
}
