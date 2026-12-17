use modsec::{Engine, Outcome, Request};

#[test]
fn bare_operand_applies_and_preserves_following_declaration_and_fresh_transactions() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "../../../../verification/bare-id-target/lf.conf"
    );
    let rules = Engine.load_file(path).expect("bare target update loads");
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
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification/bare-id-target");
    for (name, accepted) in [
        ("lf.conf", true),
        ("crlf.conf", true),
        ("no-final-newline.conf", true),
        ("quoted.conf", true),
        ("missing.conf", false),
    ] {
        let path = root.join(name);
        let loaded = Engine.load_file(&path);
        assert_eq!(loaded.is_ok(), accepted, "profile {name}");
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
