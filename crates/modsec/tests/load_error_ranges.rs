use modsec::Engine;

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
