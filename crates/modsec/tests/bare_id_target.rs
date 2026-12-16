use modsec::{Engine, Outcome, Request};

#[test]
fn bare_operand_applies_and_preserves_following_declaration_and_fresh_transactions() {
    let source = include_str!("../../../verification/bare-id-target/lf.conf");
    let rules = Engine.load(source).expect("bare target update loads");
    for _ in 0..2 {
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        let messages = tx.messages();
        assert!(messages.iter().any(|m| m.rule_id == 91501));
        assert!(messages.iter().any(|m| m.rule_id == 91502));
    }
}

#[test]
fn target_update_operand_profiles_keep_error_and_quoted_behavior() {
    let fixture = include_str!("../../../verification/bare-id-target/lf.conf");
    let make_profile = |name: &str| -> String {
        match name {
            "lf" => fixture.to_owned(),
            "crlf" => fixture.replace('\n', "\r\n"),
            "no-final-newline" => fixture.trim_end_matches('\n').to_owned(),
            "quoted" => fixture.replace("REQUEST_URI\n", "\"REQUEST_URI\"\n"),
            "missing" => fixture.replace(" REQUEST_URI\n", "\n"),
            _ => unreachable!(),
        }
    };
    for (name, accepted) in [
        ("lf", true),
        ("crlf", true),
        ("no-final-newline", true),
        ("quoted", true),
        ("missing", false),
    ] {
        let text = make_profile(name);
        let loaded = Engine.load(&text);
        assert_eq!(loaded.is_ok(), accepted, "profile {name}: {text:?}");
        if let Ok(rules) = loaded {
            for _ in 0..2 {
                let mut tx = rules.transaction(Request::with_uri(b"GET", b"/fruit"));
                assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
                let labels: Vec<_> = tx.messages().iter().map(|m| m.rule_id).collect();
                assert!(labels.contains(&91501), "profile {name}: {labels:?}");
                assert!(labels.contains(&91502), "profile {name}: {labels:?}");
            }
        }
    }
}
