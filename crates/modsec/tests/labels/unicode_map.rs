use modsec::{Engine, Outcome, Request};

#[test]
fn configured_maps_are_relative_and_ruleset_local_including_multi_match() {
    let root = std::env::temp_dir().join(format!("modsec-map-engine-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("first.map"), "1252\n00e9:65\n").unwrap();
    std::fs::write(root.join("second.map"), "1252\n00e9:61\n").unwrap();
    let first = root.join("first.conf");
    let second = root.join("second.conf");
    std::fs::write(
        &first,
        concat!(
            "SecRuleEngine On\nSecUnicodeMapFile first.map 1252\n",
            "SecRule REQUEST_URI \"@streq /efruit\" \"id:1,phase:1,deny,t:none,t:urlDecodeUni\"\n",
        ),
    )
    .unwrap();
    std::fs::write(&second, concat!(
        "SecRuleEngine On\nSecUnicodeMapFile second.map 1252\n",
        "SecRule REQUEST_URI \"@streq /afruit\" \"id:2,phase:1,deny,multiMatch,t:urlDecodeUni\"\n",
    )).unwrap();
    let engine = Engine;
    let first = engine.load_file(&first).unwrap();
    let second = engine.load_file(&second).unwrap();
    assert_eq!(first.unicode_map_code_page(), Some(1252));
    assert_eq!(second.unicode_map_code_page(), Some(1252));
    let default = engine
        .load("SecRuleEngine On\nSecRule REQUEST_URI \"@streq /efruit\" \"id:4,phase:1,deny,t:urlDecodeUni\"\n")
        .unwrap();
    assert_eq!(default.unicode_map_code_page(), None);
    let mut tx = first.transaction(Request::with_uri(b"GET", b"/%u00e9fruit"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 1
        }
    );
    let mut tx = second.transaction(Request::with_uri(b"GET", b"/%u00e9fruit"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 2
        }
    );
    let mut tx = default.transaction(Request::with_uri(b"GET", b"/%u0065fruit"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 4
        }
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_and_missing_configured_maps_fail_loading() {
    let root = std::env::temp_dir().join(format!("modsec-map-errors-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("bad.map"), "1252\n00e9:xyz\n").unwrap();
    for body in ["missing.map 1252", "bad.map 1252", "bad.map 65001"] {
        let config = format!("SecUnicodeMapFile {body}\nSecRuleEngine On\n");
        std::fs::write(root.join("test.conf"), config).unwrap();
        assert!(Engine.load_file(root.join("test.conf")).is_err(), "{body}");
    }
    std::fs::write(
        root.join("test.conf"),
        "SecCookieFormat 9\nSecUnicodeMapFile missing.map 1252\n",
    )
    .unwrap();
    let error = Engine.load_file(root.join("test.conf")).unwrap_err();
    // Format 9 is an accepted numeric value; the missing map remains the error.
    assert!(!error.to_string().contains("SecCookieFormat"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn included_configuration_resolves_its_own_mapping_path() {
    let root = std::env::temp_dir().join(format!("modsec-map-include-{}", std::process::id()));
    let sub = root.join("conf");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("map.txt"), "1252\n00e9:65\n").unwrap();
    std::fs::write(
        sub.join("rules.conf"),
        concat!(
            "SecUnicodeMapFile map.txt 1252\n",
            "SecRule REQUEST_URI \"@streq /efruit\" \"id:3,phase:1,deny,t:urlDecodeUni\"\n",
        ),
    )
    .unwrap();
    std::fs::write(
        root.join("main.conf"),
        "SecRuleEngine On\nInclude conf/rules.conf\n",
    )
    .unwrap();
    let rules = Engine.load_file(root.join("main.conf")).unwrap();
    assert_eq!(rules.unicode_map_code_page(), Some(1252));
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/%u00e9fruit"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 3
        }
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn intact_recommended_config_accepts_supported_multipart_selector() {
    let root = std::env::temp_dir().join(format!("modsec-recommended-map-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("modsecurity.conf-recommended"),
        include_str!("../data/modsecurity.conf-recommended"),
    )
    .unwrap();
    std::fs::write(root.join("unicode.mapping"), "20127\n00e9:65\n").unwrap();
    let _rules = Engine
        .load_file(root.join("modsecurity.conf-recommended"))
        .unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
