use modsec::Engine;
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
fn continued_final_action_typo_remains_a_rejection() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \\
  \"@streq POST\" \"id:1,phase:1,deny,typo:1\n";
    let error = Engine.load(source).unwrap_err();
    assert!(error.to_string().contains("unsupported action `typo`"));
}

#[test]
fn component_signature_quote_error_uses_the_front_end_parser_path() {
    let source = "SecRuleEngine On\nSecComponentSignature \\\n  \"café";
    let error = Engine.load(source).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("invalid SecComponentSignature syntax")
    );
    assert!(error.diagnostic_range().is_none());
}
