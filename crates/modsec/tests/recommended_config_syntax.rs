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

#[test]
#[ignore = "opt-in pinned upstream config parser check"]
fn parses_every_active_statement_without_lowering_configuration_semantics() {
    let source = include_str!("data/modsecurity.conf-recommended");
    let statements = modsec::statement::parse_config(source).expect("complete config parses");
    assert_eq!(statements.len(), 31);
    assert_eq!(
        statements
            .iter()
            .filter(|s| matches!(s, modsec::statement::Statement::Rule(_)))
            .count(),
        7
    );
    assert!(statements.iter().any(|s| matches!(s,
        modsec::statement::Statement::Directive { name, .. } if name == "SecAuditLogParts")));
}
