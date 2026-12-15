use modsec::Engine;

#[test]
fn reads_ordered_effective_component_signatures() {
    let rules = Engine
        .load(concat!(
            "SecComponentSignature \"first/1\"\n",
            "SecRuleEngine On\n",
            "SecComponentSignature \"OWASP_CRS/4.31.0\"\n",
        ))
        .unwrap();
    assert_eq!(
        rules.component_signatures(),
        &["first/1".to_owned(), "OWASP_CRS/4.31.0".to_owned()]
    );
}

#[test]
fn component_signature_keyword_is_ascii_case_insensitive() {
    let rules = Engine
        .load("sEcCoMpOnEnTsIgNaTuRe \"ordinary#literal/1\"   # trailing note\n")
        .unwrap();
    assert_eq!(rules.component_signatures(), &["ordinary#literal/1"]);
}

#[test]
fn rejects_malformed_or_empty_component_signatures() {
    for directive in [
        "SecComponentSignature",
        "SecComponentSignature unquoted",
        "SecComponentSignature \"unterminated",
        "SecComponentSignature \"value\" trailing",
        "SecComponentSignature \"\"",
    ] {
        let source = format!("SecRuleEngine On\n{directive}\n");
        assert!(Engine.load(&source).is_err(), "accepted {directive:?}");
    }
}
