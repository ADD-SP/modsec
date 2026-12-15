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
        &["first/1\"".to_owned(), "OWASP_CRS/4.31.0\"".to_owned()]
    );
}

#[test]
fn component_signature_keyword_is_ascii_case_insensitive() {
    let rules = Engine
        .load("sEcCoMpOnEnTsIgNaTuRe \"ordinary#literal/1\"   # trailing note\n")
        .unwrap();
    assert_eq!(rules.component_signatures(), &["ordinary#literal/1\""]);
}

#[test]
fn effective_component_values_include_native_closing_quote_byte() {
    let fixtures = [
        (
            "SecComponentSignature \"Apple\nPear/1\"\n",
            b"Apple\nPear/1\"".as_slice(),
        ),
        (
            "SecComponentSignature \"Apple\r\nPear/1\"\r\n",
            b"Apple\r\nPear/1\"".as_slice(),
        ),
        (
            "SecComponentSignature \"Apple/Pear/1\"\n",
            b"Apple/Pear/1\"".as_slice(),
        ),
    ];
    for (source, expected) in fixtures {
        let actual = Engine.load(source).unwrap().component_signatures()[0]
            .as_bytes()
            .to_vec();
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual, expected);
    }
}

#[test]
fn raw_lf_and_crlf_are_retained_and_unknown_directive_is_not_swallowed() {
    for (source, expected) in [
        (
            "SecComponentSignature \"Apple\nPear/1\"\n",
            "Apple\nPear/1\"",
        ),
        (
            "SecComponentSignature \"Apple\r\nPear/1\"\n",
            "Apple\r\nPear/1\"",
        ),
    ] {
        assert_eq!(
            Engine.load(source).unwrap().component_signatures(),
            &[expected]
        );
        let path = std::env::temp_dir().join(format!(
            "modsec-signature-{}-{}",
            std::process::id(),
            source.len()
        ));
        std::fs::write(&path, source).unwrap();
        assert_eq!(
            Engine.load_file(&path).unwrap().component_signatures(),
            &[expected]
        );
        std::fs::remove_file(path).unwrap();
    }
    let following = "SecComponentSignature \"Apple\nPear/1\"\nSecUnknownDirective On\n";
    let error = Engine.load(following).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("invalid or unsupported directive syntax")
    );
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

#[test]
fn component_signature_continuation_is_allowed_only_inside_the_quoted_value() {
    let rejected = [
        "SecComponentSignature \\\n  \"LocalCheck/1.0\"\n",
        "SecComponentSignature\\\n  \"LocalCheck/1.0\"\n",
    ];
    for input in rejected {
        assert!(Engine.load(input).is_err(), "accepted {input:?}");
        let path = std::env::temp_dir().join(format!(
            "modsec-signature-continuation-{}-{}.conf",
            std::process::id(),
            input.len()
        ));
        std::fs::write(&path, input).unwrap();
        assert!(Engine.load_file(&path).is_err(), "accepted file {input:?}");
        std::fs::remove_file(path).unwrap();
    }
    let inside = "SecComponentSignature \"Local\\\n  Check/1.0\"\n";
    assert_eq!(
        Engine.load(inside).unwrap().component_signatures(),
        &["LocalCheck/1.0\"".to_owned()]
    );
    let path = std::env::temp_dir().join(format!(
        "modsec-signature-inside-{}.conf",
        std::process::id()
    ));
    std::fs::write(&path, inside).unwrap();
    assert_eq!(
        Engine.load_file(&path).unwrap().component_signatures(),
        &["LocalCheck/1.0\""]
    );
    std::fs::remove_file(path).unwrap();

    let continued_rule = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \\\n",
        "  \"@streq POST\" \"id:76123,phase:1,pass,nolog\"\n",
    );
    assert!(Engine.load(continued_rule).is_ok());
}
