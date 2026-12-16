use modsec::{Engine, LoadErrorKind};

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
