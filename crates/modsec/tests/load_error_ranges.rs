use modsec::Engine;

#[test]
fn parser_offsets_map_through_continuation_to_physical_utf8_bytes() {
    let source = "SecRuleEngine On\nSecRule REQUEST_METHOD \\\n  \"@streq POST\" \"id:1\n";
    let error = Engine.load(source).unwrap_err();
    let range = error.diagnostic_range().expect("parser supplied an offset");
    assert_eq!(range.start.line, 3);
    assert_eq!(range.start.line, 3);
    assert_eq!(range.start.byte, source.len() - 1);
    assert_eq!(range.start, range.end);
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
