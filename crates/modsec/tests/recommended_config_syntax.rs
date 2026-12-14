//! Opt-in lexical coverage for the unmodified v3.0.17 recommended config.
//! Fixture SHA-256: 3c48278f2746593bb98ba342cc0c9eeb0ee447829c1f74bad8756770afd8533a

#[test]
#[ignore = "opt-in pinned upstream config syntax check"]
fn lexes_pinned_recommended_config_with_generated_lexer() {
    let source = include_str!("data/modsecurity.conf-recommended");
    let tokens = modsec::lexer::lex(source).expect("pinned config must tokenize");
    assert!(tokens.len() > 100);
    assert!(tokens.iter().any(|token| token.text == "SecRuleEngine"));
    assert!(tokens.iter().any(|token| token.text == "SecPcreMatchLimit"));
    assert!(
        tokens
            .iter()
            .any(|token| token.text == "SecAuditLogRelevantStatus")
    );
}
