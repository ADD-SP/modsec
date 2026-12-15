use modsec::{ConfigSource, Engine, Outcome, Request};

const METHOD: &str = r#"SecRule "REQUEST_METHOD,REQUEST_URI" "@streq POST" "id:990101,phase:1,pass,log,msg:'fruit method'""#;
const URI: &str = r#"SecRule "REQUEST_METHOD|REQUEST_URI" "@streq /fruit" "id:990102,phase:1,pass,log,msg:'fruit uri'""#;

fn assert_effect(rules: &modsec::RuleSet, method: &[u8], uri: &[u8], expected: &[&str]) {
    let mut tx = rules.transaction(Request::with_uri(method, uri));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    let messages = tx.messages();
    for label in expected {
        assert!(
            messages
                .iter()
                .any(|m| m.message.as_deref().is_some_and(|s| s.contains(label))),
            "missing {label:?}: {messages:?}"
        );
    }
}

#[test]
fn comma_and_pipe_outer_quoted_targets_match_method_and_uri_across_sources() {
    let text_rules = Engine
        .load(&format!("SecRuleEngine On\n{METHOD}\n{URI}\n"))
        .unwrap();
    assert_effect(
        &text_rules,
        b"POST",
        b"/fruit",
        &["fruit method", "fruit uri"],
    );
    assert_effect(&text_rules, b"GET", b"/other", &[]);

    let method_source = format!("SecRuleEngine On\n{METHOD}\n");
    let uri_source = format!("{URI}\n");
    let labeled = Engine
        .load_sources(&[
            ConfigSource::new("fruit-method.conf", &method_source),
            ConfigSource::new("fruit-uri.conf", &uri_source),
        ])
        .unwrap();
    assert_effect(&labeled, b"POST", b"/fruit", &["fruit method", "fruit uri"]);
    assert_effect(&labeled, b"GET", b"/other", &[]);
}

#[test]
fn malformed_outer_quoted_separators_are_rejected() {
    for targets in [
        "REQUEST_METHOD,,REQUEST_URI",
        "REQUEST_METHOD, REQUEST_URI",
        "REQUEST_METHOD,",
        ",REQUEST_URI",
        "REQUEST_METHOD||REQUEST_URI",
        "REQUEST_METHOD|",
        "|REQUEST_URI",
    ] {
        let source = format!(
            "SecRuleEngine On\nSecRule \"{targets}\" \"@streq POST\" \"id:990103,phase:1,pass,log\"\n"
        );
        assert!(Engine.load(&source).is_err(), "accepted {targets:?}");
    }
}

#[test]
fn filesystem_source_uses_the_same_outer_quoted_target_parser() {
    let path = std::env::temp_dir().join(format!("modsec-t1191-{}.conf", std::process::id()));
    std::fs::write(&path, format!("SecRuleEngine On\n{METHOD}\n{URI}\n")).unwrap();
    let loaded = Engine.load_file(&path);
    let _ = std::fs::remove_file(&path);
    let rules = loaded.unwrap();
    assert_effect(&rules, b"POST", b"/fruit", &["fruit method", "fruit uri"]);
    assert_effect(&rules, b"GET", b"/other", &[]);
}
