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

#[test]
fn component_signatures_must_remain_on_one_physical_line() {
    let rejected = [
        "SecComponentSignature \\\n  \"LocalCheck/1.0\"\n",
        "SecComponentSignature\\\n  \"LocalCheck/1.0\"\n",
        "SecComponentSignature \"LocalCheck\\\n  /1.0\"\n",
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

    let continued_rule = concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \\\n",
        "  \"@streq POST\" \"id:76123,phase:1,pass,nolog\"\n",
    );
    assert!(Engine.load(continued_rule).is_ok());
}
