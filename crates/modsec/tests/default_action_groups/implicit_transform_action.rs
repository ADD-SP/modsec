//! Ordinary transformation-only rules use the existing implicit phase.
use modsec::{Engine, Header, Outcome, Request};

#[test]
fn implicit_transform_action_loads_the_retained_ordinary_record() {
    let record = include_str!("../../../../verification/ordinary-directive/record-rules.conf");
    // Preserve the complete original separately from the minimal counterexample.
    // Whole TX is now admitted; retain the earlier unsupported-variable
    // assertions with an independently unsupported collection control.
    Engine.load(record).unwrap();
    let unsupported = record.replace("secrule TX ", "secrule FRUIT_COLLECTION ");
    let error = Engine.load(&unsupported).unwrap_err();
    assert_eq!(error.line(), 3);
    assert_eq!(error.kind(), modsec::LoadErrorKind::Unsupported);
    let minimal = record.lines().take(2).collect::<Vec<_>>().join("\n");
    Engine.load(&minimal).unwrap();
}

#[test]
fn implicit_transform_action_preserves_casing_resets_and_transaction_isolation() {
    for directive in ["SecRule", "secrule", "sEcRuLe", "SECRULE"] {
        for (actions, input, expected) in [
            ("t:lowercase", "MANGO", true),
            ("t:lowercase,t:none", "MANGO", false),
            ("t:lowercase,t:none", "mango", true),
            ("t:none", "mango", true),
            ("t:none,t:lowercase", "MANGO", true),
            ("t:lowercase,pass,log", "MANGO", true),
        ] {
            let source = format!(
                "secruleengine On\n{directive} REQUEST_HEADERS:X-Fruit \"@contains mango\" \"id:247401,{actions},msg:'fruit-mango'\"\n"
            );
            let rules = Engine.load(&source).unwrap();
            for value in [input, "plum", input] {
                let headers = [Header {
                    name: b"X-Fruit",
                    value: value.as_bytes(),
                }];
                let mut tx = rules.transaction(Request::new("GET").with_headers(&headers));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                assert_eq!(
                    tx.messages().len(),
                    usize::from(value == input && expected),
                    "{source}: {value}"
                );
                if let Some(message) = tx.messages().first() {
                    assert_eq!(message.rule_id, 247401);
                    assert_eq!(message.message.as_deref(), Some("fruit-mango"));
                }
            }
        }
    }
}

#[test]
fn implicit_transform_action_keeps_invalid_actions_and_keyword_boundaries_errors() {
    for (directive, actions) in [
        ("secruleextra", "id:247402,t:none"),
        ("secrule", "t:none"),
        ("secrule", "id:0,t:none"),
        ("secrule", "id:247402,t:unknownFruit"),
        ("secrule", "id:247402,t:none,phase:9"),
        ("secrule", "id:247402,t:none,unknownFruit"),
    ] {
        let source =
            format!("SecRuleEngine On\n{directive} REQUEST_METHOD \"@streq GET\" \"{actions}\"\n");
        assert!(Engine.load(&source).is_err(), "{source}");
    }
}
