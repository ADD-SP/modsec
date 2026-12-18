use modsec::{Engine, Outcome, Request};

#[test]
fn web_app_id_scopes_ip_persistence_without_changing_public_key() {
    use modsec::collections::Collection;

    let make_rules = |app: &str, marker: &str| {
        Engine
            .load(&format!(
                "SecRuleEngine On\nSecWebAppId {app}\nSecAction \"id:990001,phase:1,initcol:ip=198.51.100.7,pass,nolog\"\nSecAction \"id:990002,phase:1,setvar:IP.marker={marker},pass,nolog\"\n"
            ))
            .unwrap()
    };
    let apple = make_rules("Apple", "fruit");
    let pear = make_rules("Pear", "orchard");

    let mut apple_tx = apple.transaction(Request::new("GET"));
    apple_tx.process_request_headers().unwrap();
    assert_eq!(apple_tx.ip_collection_key(), Some("Apple:198.51.100.7"));
    assert_eq!(
        apple
            .collections()
            .get(Collection::Ip, "5:apple:198.51.100.7:marker")
            .unwrap(),
        Some(b"fruit".to_vec())
    );

    let mut pear_tx = pear.transaction(Request::new("GET"));
    pear_tx.process_request_headers().unwrap();
    assert_eq!(pear_tx.ip_collection_key(), Some("Pear:198.51.100.7"));
    assert_eq!(
        pear.collections()
            .get(Collection::Ip, "4:pear:198.51.100.7:marker")
            .unwrap(),
        Some(b"orchard".to_vec())
    );
    assert_eq!(
        apple
            .collections()
            .get(Collection::Ip, "5:apple:198.51.100.7:marker")
            .unwrap(),
        Some(b"fruit".to_vec())
    );
}

#[test]
fn rejected_webappid_operands_have_typed_causes_and_physical_ranges() {
    use modsec::WebAppIdError;
    use std::error::Error;

    for (input, cause, operand) in [
        (
            "# poire é\r\nSecWebAppId \"\"",
            WebAppIdError::EmptyQuotedValue,
            "\"\"",
        ),
        (
            "# poire é\r\nSecWebAppId \"Apple",
            WebAppIdError::UnclosedQuote,
            "\"Apple",
        ),
        (
            "# poire é\r\nSecWebAppId \"Apple\" Pear",
            WebAppIdError::TrailingOperand,
            "Pear",
        ),
    ] {
        let error = Engine.load(input).unwrap_err();
        assert_eq!(error.web_app_id_cause(), Some(cause));
        let source = Error::source(&error).expect("typed cause is chained");
        assert_eq!(source.downcast_ref::<WebAppIdError>(), Some(&cause));
        let start = input.rfind(operand).unwrap();
        let range = error.diagnostic_range().expect("physical range");
        let expected = if cause == WebAppIdError::UnclosedQuote {
            input.len()..input.len()
        } else {
            start..start + operand.len()
        };
        assert_eq!(range.start.byte, expected.start);
        assert_eq!(range.end.byte, expected.end);
        assert_eq!(range.start.line, 2);
        assert_eq!(
            range.start.column,
            expected.start - input.rfind('\n').unwrap()
        );
    }
}

#[test]
fn webappid_ranges_survive_file_and_include_expansion() {
    use modsec::WebAppIdError;
    use std::{
        error::Error,
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    let dir = std::env::temp_dir().join(format!(
        "webappid-range-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let child = dir.join("child.conf");
    let text = "# poire é\r\nSecWebAppId \"Apple\" Pear";
    fs::write(&child, text).unwrap();
    let file_error = Engine.load_file(&child).unwrap_err();
    let file_error = Error::source(&file_error).unwrap();
    let load_error = file_error.downcast_ref::<modsec::LoadError>().unwrap();
    assert_eq!(
        load_error.web_app_id_cause(),
        Some(WebAppIdError::TrailingOperand)
    );
    assert_eq!(
        load_error.diagnostic_range().unwrap().start.byte,
        text.find("Pear").unwrap()
    );

    let root = dir.join("root.conf");
    let parent = format!(
        "# orchard é\r\nInclude {}\r\n",
        child.file_name().unwrap().to_string_lossy()
    );
    let error = Engine
        .load_with_source_and_includes(&parent, &root)
        .unwrap_err();
    let load_error = Error::source(&error).unwrap();
    let load_error = load_error.downcast_ref::<modsec::LoadError>().unwrap();
    assert_eq!(
        load_error.web_app_id_cause(),
        Some(WebAppIdError::TrailingOperand)
    );
    assert_eq!(
        load_error.diagnostic_range().unwrap().start.byte,
        text.find("Pear").unwrap()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn webappid_bare_label_accepts_leading_whitespace_and_blank_lines() {
    for source in [
        "  SecWebAppId mango\n",
        "\n\nSecWebAppId mango\n",
        "SecWebAppId mango\n",
        "SecWebAppId \"apple\"\n",
        "SecWebAppId pear\n",
        " SecWebAppId mango\n",
    ] {
        assert!(Engine.load(source).is_ok(), "source bytes: {source:?}");
    }
}

fn outcome(rules: &modsec::RuleSet) -> Outcome {
    rules
        .transaction(Request::with_uri(b"GET", b"/"))
        .process_request_headers()
        .unwrap()
}

#[test]
fn configured_webappid_matches_and_misses_across_transactions() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecWebAppId fruit-orchard\n\
             SecRule WEBAPPID \"@streq fruit-orchard\" \"id:901,phase:1,deny,status:403\"\n\
             SecRule WEBAPPID \"@streq other\" \"id:902,phase:1,deny,status:404\"",
        )
        .unwrap();
    assert_eq!(rules.web_app_id(), "fruit-orchard");
    for _ in 0..3 {
        assert_eq!(
            outcome(&rules),
            Outcome::Deny {
                rule_id: 901,
                status: 403
            }
        );
    }

    let miss = Engine
        .load("SecRuleEngine On\nSecWebAppId fruit-orchard\nSecRule WEBAPPID \"@streq other\" \"id:903,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(outcome(&miss), Outcome::Continue);
}

#[test]
fn omitted_webappid_matches_empty_and_rejects_invalid_values() {
    let rules = Engine
        .load("SecRuleEngine On\nSecRule WEBAPPID \"@rx ^$\" \"id:904,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(rules.web_app_id(), "");
    assert_eq!(
        outcome(&rules),
        Outcome::Deny {
            rule_id: 904,
            status: 403
        }
    );

    let miss = Engine
        .load("SecRuleEngine On\nSecRule WEBAPPID \"@streq nonempty\" \"id:905,phase:1,deny,status:403\"")
        .unwrap();
    assert_eq!(outcome(&miss), Outcome::Continue);
    assert_eq!(
        Engine.load("SecWebAppId \"quoted\"").unwrap().web_app_id(),
        "quoted\""
    );
    assert!(Engine.load("SecWebAppId").is_err());
    assert!(Engine.load("SecWebAppId \"\"").is_err());
    assert_eq!(
        Engine
            .load("SecWebAppId \"Apple\" # synthetic label")
            .unwrap()
            .web_app_id(),
        "Apple\""
    );
    assert_eq!(
        Engine
            .load("SecWebAppId \"fruit # tag\" # trailing comment")
            .unwrap()
            .web_app_id(),
        "fruit # tag\""
    );
    assert!(Engine.load("SecWebAppId \"Apple\" trailing").is_err());
    assert!(Engine.load("SecWebAppId \"Apple\" \"extra\"").is_err());
}

#[test]
fn quoted_webappid_is_a_literal_label_and_visible_to_later_rules() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecWebAppId \"Apple\"\n\
             SecRule WEBAPPID \"@contains Apple\" \"id:916,phase:1,deny,status:416\"\n\
             SecRule WEBAPPID \"@streq apple\" \"id:917,phase:1,deny,status:417\"",
        )
        .unwrap();
    assert_eq!(rules.web_app_id(), "Apple\"");
    assert_eq!(
        outcome(&rules),
        Outcome::Deny {
            rule_id: 916,
            status: 416
        }
    );

    let spaced = Engine.load("SecRuleEngine On\nSecWebAppId \"red apple\"\nSecRule WEBAPPID \"@contains red apple\" \"id:918,phase:1,deny,status:418\"").unwrap();
    assert_eq!(spaced.web_app_id(), "red apple\"");
    assert_eq!(
        outcome(&spaced),
        Outcome::Deny {
            rule_id: 918,
            status: 418
        }
    );
    assert!(
        Engine
            .load("SecWebAppId \"Apple\nSecRuleEngine On")
            .is_err()
    );
}

#[test]
fn quoted_webappid_readback_tracks_ascii_separator_spacing() {
    for (spaces, expected, expected_len, is_set) in [
        (1, "Apple\"", 6, true),
        (2, "Apple", 5, true),
        (3, "Apple", 5, true),
        (4, "Apple", 5, true),
        (5, "", 0, false),
    ] {
        let path = format!(
            "{}/../../verification/gaps/webappid-spacing/fixtures/{spaces}.conf",
            env!("CARGO_MANIFEST_DIR")
        );
        let rules = Engine.load_file(&path).unwrap();
        let value = rules.web_app_id();
        println!(
            "{spaces} errors=0 set={set} bytes={} value={}",
            value.len(),
            value.replace('"', "<DQ>"),
            set = u8::from(is_set),
        );
        assert_eq!(value.as_bytes(), expected.as_bytes(), "spaces={spaces}");
        assert_eq!(value.len(), expected_len, "spaces={spaces}");
    }
    assert_eq!(
        Engine.load("SecWebAppId Apple").unwrap().web_app_id(),
        "Apple"
    );
    assert_eq!(
        Engine.load("SecWebAppId\t\"Apple\"").unwrap().web_app_id(),
        "Apple\""
    );
    assert!(Engine.load("SecWebAppId  \"\"").is_err());

    // Indentation precedes the directive keyword, not its separating whitespace.
    assert_eq!(
        Engine
            .load("    SecWebAppId \"Apple\"")
            .unwrap()
            .web_app_id(),
        "Apple\""
    );
    assert_eq!(
        Engine
            .load("    SecWebAppId  \"Apple\"")
            .unwrap()
            .web_app_id(),
        "Apple"
    );
}

#[test]
fn single_quoted_webappid_matches_native_delimiter_edge_cases() {
    let cases = [
        ("'Apple'", "Apple", 5),
        ("' Apple '", " Apple ", 7),
        ("''", "", 0),
        ("'Apple", "'Apple", 6),
        ("'Apple' Pear", "'Apple' Pear", 12),
        ("red apple", "red apple", 9),
        ("'Apple' # fruit", "'Apple' # fruit", 15),
        ("Apple # fruit", "Apple # fruit", 13),
    ];
    for (input, expected, byte_len) in cases {
        let rules = Engine.load(&format!("SecWebAppId {input}")).unwrap();
        assert_eq!(rules.web_app_id(), expected, "input {input:?}");
        assert_eq!(rules.web_app_id().len(), byte_len, "input {input:?}");
    }
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecWebAppId 'Apple'\n\
             SecRule WEBAPPID \"@streq Apple\" \"id:919,phase:1,deny,status:419\"",
        )
        .unwrap();
    assert_eq!(
        outcome(&rules),
        Outcome::Deny {
            rule_id: 919,
            status: 419
        }
    );
}

#[test]
fn single_quoted_webappid_has_identical_file_and_memory_load_bytes() {
    let input = "SecWebAppId 'Apple' # fruit\n";
    let memory = Engine.load(input).unwrap();
    let path = std::env::temp_dir().join(format!("modsec-webappid-{}.conf", std::process::id()));
    std::fs::write(&path, input).unwrap();
    let file = Engine.load_file(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(memory.web_app_id().as_bytes(), b"'Apple' # fruit");
    assert_eq!(file.web_app_id().as_bytes(), memory.web_app_id().as_bytes());
}

#[test]
fn repeated_webappid_uses_last_declaration_for_match_and_miss() {
    let rules = Engine
        .load(
            "SecRuleEngine On\nSecWebAppId apple\nSecWebAppId pear\n\
             SecRule WEBAPPID \"@streq pear\" \"id:906,phase:1,deny,status:403\"",
        )
        .unwrap();
    assert_eq!(rules.web_app_id(), "pear");
    assert_eq!(
        outcome(&rules),
        Outcome::Deny {
            rule_id: 906,
            status: 403
        }
    );

    let miss = Engine
        .load(
            "SecRuleEngine On\nSecWebAppId apple\nSecWebAppId pear\n\
             SecRule WEBAPPID \"@streq apple\" \"id:907,phase:1,deny,status:403\"",
        )
        .unwrap();
    assert_eq!(miss.web_app_id(), "pear");
    assert_eq!(outcome(&miss), Outcome::Continue);
}

#[test]
fn webappid_setvar_expands_from_its_ruleset_for_later_tx_rules() {
    let first = Engine.load("SecRuleEngine On\nSecWebAppId mango\nSecRule REQUEST_METHOD \"@streq GET\" \"id:908,phase:1,pass,setvar:tx.app=%{WEBAPPID}\"\nSecRule TX:app \"@streq mango\" \"id:909,phase:1,deny,status:409\"").unwrap();
    let second = Engine.load("SecRuleEngine On\nSecWebAppId guava\nSecRule REQUEST_METHOD \"@streq GET\" \"id:910,phase:1,pass,setvar:tx.app=%{WEBAPPID}\"\nSecRule TX:app \"@streq guava\" \"id:911,phase:1,deny,status:410\"").unwrap();
    assert_eq!(
        outcome(&first),
        Outcome::Deny {
            rule_id: 909,
            status: 409
        }
    );
    assert_eq!(
        outcome(&second),
        Outcome::Deny {
            rule_id: 911,
            status: 410
        }
    );
    assert_eq!(
        outcome(&first),
        Outcome::Deny {
            rule_id: 909,
            status: 409
        }
    );
}

#[test]
fn webappid_tx_assignments_stay_isolated_across_concurrent_rulesets() {
    let mango = Engine.load("SecRuleEngine On\nSecWebAppId mango\nSecRule REQUEST_METHOD \"@streq GET\" \"id:912,phase:1,pass,setvar:tx.app=%{WEBAPPID}\"\nSecRule TX:app \"@streq mango\" \"id:913,phase:1,deny,status:413\"").unwrap();
    let guava = Engine.load("SecRuleEngine On\nSecWebAppId guava\nSecRule REQUEST_METHOD \"@streq GET\" \"id:914,phase:1,pass,setvar:tx.app=%{WEBAPPID}\"\nSecRule TX:app \"@streq guava\" \"id:915,phase:1,deny,status:415\"").unwrap();

    // Keep an in-flight transaction bound to the old ruleset while selecting
    // its replacement for new work; then process both on separate threads.
    std::thread::scope(|scope| {
        let old_rules = &mango;
        let mut old_tx = old_rules.transaction(Request::with_uri(b"GET", b"/"));
        let active_rules = &guava;
        let mut new_tx = active_rules.transaction(Request::with_uri(b"GET", b"/"));
        let old = scope.spawn(move || old_tx.process_request_headers().unwrap());
        let new = scope.spawn(move || new_tx.process_request_headers().unwrap());
        assert_eq!(
            old.join().unwrap(),
            Outcome::Deny {
                rule_id: 913,
                status: 413
            }
        );
        assert_eq!(
            new.join().unwrap(),
            Outcome::Deny {
                rule_id: 915,
                status: 415
            }
        );
    });
    assert_eq!(
        outcome(&mango),
        Outcome::Deny {
            rule_id: 913,
            status: 413
        }
    );
    assert_eq!(
        outcome(&guava),
        Outcome::Deny {
            rule_id: 915,
            status: 415
        }
    );
}

#[test]
fn bare_webappid_update_adds_configured_scalar_target() {
    fn rules(label: &str, condition: &str, update: bool, id: u32) -> modsec::RuleSet {
        let update = if update {
            format!(
                r#"SecRuleUpdateTargetById {id} "WEBAPPID"
"#
            )
        } else {
            String::new()
        };
        Engine.load(&format!(
            r#"SecRuleEngine On
SecWebAppId {label}
SecRule REQUEST_METHOD "@streq {condition}" "id:{id},phase:1,pass,msg:'label-match',logdata:'label=%{{WEBAPPID}}'"
{update}"#
        )).unwrap()
    }
    let configured = rules("fruit", "fruit", true, 930);
    let mut tx = configured.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("label-match"));
    assert_eq!(tx.messages()[0].logdata.as_deref(), Some("label=fruit"));
    assert_eq!(tx.message_logdata_bytes(0), Some(b"label=fruit".as_slice()));

    let absent_update = rules("fruit", "fruit", false, 931);
    let mut tx = absent_update.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());

    let negative = rules("pear", "fruit", true, 932);
    let mut tx = negative.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert!(tx.messages().is_empty());

    let direct = Engine
        .load(
            r#"SecRuleEngine On
SecWebAppId fruit
SecRule WEBAPPID "@streq fruit" "id:933,phase:1,pass,msg:'direct',logdata:'direct=%{WEBAPPID}'"#,
        )
        .unwrap();
    let mut tx = direct.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("direct"));
}

#[test]
fn ordinary_bare_webappid_preserves_cr_from_physical_crlf_line() {
    let lf = Engine.load("SecWebAppId Plum\n").unwrap();
    let crlf = Engine.load("SecWebAppId Plum\r\n").unwrap();
    assert_eq!(lf.web_app_id().as_bytes(), b"Plum");
    assert_eq!(crlf.web_app_id().as_bytes(), b"Plum\r");

    for (rules, expected, matched) in [
        (&lf, b"Plum".as_slice(), true),
        (&crlf, b"Plum\r".as_slice(), false),
    ] {
        let source = format!(
            "SecRuleEngine On\nSecWebAppId {}\nSecRule WEBAPPID \"@streq Plum\" \"id:991,phase:1,pass,log,msg:'exact-label',logdata:'label=%{{WEBAPPID}}'\"",
            rules.web_app_id()
        );
        let rules = Engine.load(&source).unwrap();
        assert_eq!(rules.web_app_id().as_bytes(), expected);
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(!tx.messages().is_empty(), matched);
        if matched {
            assert_eq!(tx.messages()[0].message.as_deref(), Some("exact-label"));
            assert_eq!(tx.message_logdata_bytes(0), Some(b"label=Plum".as_slice()));
        }
    }
}

#[test]
fn ordinary_bare_webappid_preserves_cr_from_included_physical_line() {
    let dir = std::env::temp_dir().join(format!("modsec-webappid-crlf-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let child = dir.join("child.conf");
    let root = dir.join("root.conf");
    std::fs::write(
        &child,
        "SecWebAppId Plum\r\nSecRuleEngine On\r\nSecRule REQUEST_METHOD \"@streq GET\" \"id:82930,phase:1,pass,log,msg:'method-known'\"\r\nSecRule WEBAPPID \"@streq Plum\" \"id:82931,phase:1,pass,log,msg:'exact-Plum'\"\r\n",
    )
    .unwrap();
    std::fs::write(&root, format!("Include {}\n", child.display())).unwrap();
    let rules = Engine.load_file(&root).unwrap();
    assert_eq!(rules.web_app_id().as_bytes(), b"Plum\r");
    let mut tx = rules.transaction(Request::with_uri(b"GET", b"/"));
    assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
    assert_eq!(tx.messages().len(), 1);
    assert_eq!(tx.messages()[0].message.as_deref(), Some("method-known"));
    std::fs::remove_dir_all(dir).unwrap();
}
