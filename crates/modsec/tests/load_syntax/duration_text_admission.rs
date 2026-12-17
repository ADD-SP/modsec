use modsec::{Engine, EngineConfig, LoadErrorKind, Variable, VariableRegistry};

fn rule(field: &str, text: &str) -> String {
    format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:9981,phase:1,pass,{field}:{text}\"\n")
}

#[test]
fn retained_text_admits_scalar_duration_and_rejects_keyed_forms() {
    for field in ["msg", "logdata"] {
        for text in ["fruit %{DURATION}", "%{duration} fruit", "literal TX:fruit"] {
            let rules = format!("SecRuleEngine On\n{}", rule(field, text));
            assert!(Engine.load(&rules).is_ok(), "{field}: {text}");
        }
        for spelling in ["%{DURATION.apple}", "%{DURATION:apple}"] {
            let rules = format!("SecRuleEngine On\n{}", rule(field, spelling));
            let error = Engine
                .load(&rules)
                .expect_err(&format!("{field}: {spelling}"));
            assert_eq!(error.kind(), LoadErrorKind::Syntax);
            assert_eq!(error.line(), 2);
            assert!(error.to_string().contains("DURATION is a scalar"));
        }
    }
}

#[test]
fn unrelated_valid_action_fields_are_not_rejected_with_duration_text() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"id:9982,phase:1,pass,msg:'apple %{DURATION}',logdata:'pear %{DURATION}',tag:fruit,severity:4\"\n",
    ));
    assert!(rules.is_ok(), "{rules:?}");
}

#[test]
fn empty_rule_macro_members_are_rejected_only_in_retained_text() {
    for field in ["msg", "logdata"] {
        for spelling in ["%{RULE:}", "%{RULE.}", "%{rule:}", "%{rule.}"] {
            let error = Engine
                .load(&format!("SecRuleEngine On\n{}", rule(field, spelling)))
                .expect_err("empty RULE member must fail during loading");
            assert_eq!(error.kind(), LoadErrorKind::Syntax);
            assert_eq!(error.line(), 2);
            assert!(error.to_string().contains("RULE macro member"));
        }
        for spelling in ["%{RULE}", "%{RULE:custom}", "%{RULE.custom}"] {
            assert!(
                Engine
                    .load(&format!("SecRuleEngine On\n{}", rule(field, spelling)))
                    .is_ok(),
                "{spelling}"
            );
        }
    }
    // The condition is deliberately not a blanket selector validation.
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9984,phase:1,pass,nolog\"\n").is_ok());
}

#[test]
fn count_references_fail_at_load_only_in_retained_text() {
    for field in ["msg", "logdata"] {
        for spelling in ["%{&REQBODY_ERROR}", "%{&ARGS}"] {
            let rules = format!(
                "SecRuleEngine On\n{}",
                rule(field, &format!("prefix {spelling} suffix"))
            );
            let error = Engine
                .load(&rules)
                .expect_err(&format!("{field}: {spelling}"));
            assert_eq!(error.kind(), LoadErrorKind::Syntax);
            assert_eq!(error.line(), 2);
            assert!(error.to_string().contains("count selectors"));
        }
    }

    // Count syntax remains supported at its actual variable-selector boundary.
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule &ARGS \"@eq 0\" \"id:9983,phase:1,pass,nolog\"\n")
            .is_ok()
    );
    for literal in ["plain &ARGS text", "plain %{ARGS} text"] {
        assert!(Engine.load(&rule("msg", literal)).is_ok(), "{literal}");
    }
}

#[test]
fn unknown_macro_families_fail_during_load_for_rule_and_action() {
    for field in ["logdata"] {
        for spelling in ["%{GROVE:rind}", "%{REQUEST_BASENMAE}"] {
            for directive in [
                rule(field, spelling),
                format!(r#"SecAction "id:9985,phase:1,pass,{field}:'{spelling}'""#) + "\n",
            ] {
                let error = Engine
                    .load(&format!("SecRuleEngine On\n{directive}"))
                    .expect_err("unknown macro family must be rejected at load time");
                assert_eq!(error.kind(), LoadErrorKind::Syntax);
                assert_eq!(error.line(), 2);
                assert!(
                    error
                        .to_string()
                        .contains("unknown retained-text macro family")
                );
            }
        }
    }
}

#[test]
fn bare_unknown_message_scalar_is_rejected_at_load_in_complete_and_multiline_rules() {
    for source in [
        "SecRuleEngine On\nSecAction \"id:9986,phase:1,pass,log,msg:'quince[%{QUINCE_UNDEFINED}]'\"\n",
        "SecRuleEngine On\nSecAction \"id:9986,phase:1,pass,nolog\"\nSecAction \"id:9988,phase:1,pass,log,msg:'quince[%{QUINCE_UNDEFINED}]'\"\n",
    ] {
        let error = Engine
            .load(source)
            .expect_err("unknown scalar must fail at load");
        assert_eq!(error.kind(), LoadErrorKind::Syntax);
        assert!(
            error
                .to_string()
                .contains("unknown retained-text macro family"),
            "{error}"
        );
    }
    // An unselected rule cannot defer compilation; unrecognized syntax is
    // rejected irrespective of whether this request would match.
    let error = Engine
        .load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:9987,phase:1,pass,log,msg:'%{QUINCE_UNDEFINED}'\"\n")
        .expect_err("nonmatching rule still compiles its message");
    assert_eq!(error.line(), 2);

    let error = Engine
        .load(
            "SecRuleEngine Off\nSecAction \"id:9989,phase:1,pass,log,msg:'%{QUINCE_UNDEFINED}'\"\n",
        )
        .expect_err("disabled engine still validates retained message references");
    assert_eq!(error.line(), 2);
    for known in [
        "%{REQUEST_METHOD}",
        "%{TX.absent}",
        "%{TX:absent}",
        "%{DURATION}",
    ] {
        assert!(Engine.load(&rule("msg", known)).is_ok(), "{known}");
    }
}

#[derive(Debug)]
struct RegisteredFruit;

impl Variable for RegisteredFruit {
    fn resolve(&self, _: &[u8]) -> Option<Vec<Vec<u8>>> {
        Some(vec![b"pear".to_vec()])
    }
}

#[test]
fn registered_macro_family_is_not_rejected_at_load() {
    let mut variables = VariableRegistry::new();
    variables.register("GROVE", RegisteredFruit).unwrap();
    let config = EngineConfig::default().with_variables(variables);
    for field in ["msg", "logdata"] {
        assert!(
            Engine
                .load_with_config(&rule(field, "%{GROVE:rind}"), &config)
                .is_ok(),
            "{field}"
        );
    }
    assert!(
        Engine
            .load_with_config(&rule("msg", "%{GROVE}"), &config)
            .is_ok(),
        "registered bare scalar extensions remain valid"
    );
}

#[test]
fn unknown_qualified_message_families_fail_at_load_without_rejecting_registered_keys() {
    for spelling in ["%{NECTAR1972:leaf}", "%{NECTAR1972.leaf}"] {
        let action = format!(
            "SecRuleEngine On\nSecAction \"id:9988,phase:1,pass,log,msg:'fruit {spelling}'\"\n"
        );
        let error = Engine.load(&action).expect_err("unknown qualified family");
        assert_eq!(error.kind(), LoadErrorKind::Syntax);
        assert_eq!(error.line(), 2);
        assert!(
            error
                .to_string()
                .contains("unknown retained-text macro family")
        );

        let rule = format!(
            "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:9989,phase:1,pass,log,msg:'fruit {spelling}'\"\n"
        );
        assert_eq!(
            Engine
                .load(&rule)
                .expect_err("unknown qualified family")
                .kind(),
            LoadErrorKind::Syntax
        );
    }

    let mut variables = VariableRegistry::new();
    variables.register("GROVE", RegisteredFruit).unwrap();
    let config = EngineConfig::default().with_variables(variables);
    for spelling in ["%{GROVE:rind}", "%{GROVE.rind}"] {
        assert!(
            Engine
                .load_with_config(&rule("msg", spelling), &config)
                .is_ok()
        );
    }
    let rules = Engine
        .load_with_config(&rule("msg", "%{GROVE}"), &config)
        .unwrap();
    let mut tx = rules.transaction(modsec::Request::with_uri(b"GET", b"/fruit"));
    tx.process_request_headers().unwrap();
    assert_eq!(tx.messages()[0].message.as_deref(), Some("pear"));
}
