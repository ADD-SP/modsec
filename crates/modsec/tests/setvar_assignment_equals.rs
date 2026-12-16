use modsec::Engine;
use std::path::Path;

fn rule(value: &str) -> String {
    format!("SecRuleEngine On\nSecAction \"id:999001,phase:1,pass,log,setvar:TX.label={value}\"\n")
}

#[test]
fn ordinary_tx_literal_rejects_second_unquoted_equals_at_load() {
    let error = Engine.load(&rule("lychee=rambutan")).unwrap_err();
    assert!(error.to_string().contains("unquoted equals"), "{error}");
}

#[test]
fn macro_rhs_does_not_hide_an_extra_action_delimiter() {
    let source = "SecRuleEngine On\nSecAction \"id:999006,phase:1,pass,log,setvar:TX.trace=%{TX.seed}=%{TX.label}\"\n";
    let error = Engine.load(source).unwrap_err();
    assert!(error.to_string().contains("unquoted equals"), "{error}");
}

#[test]
fn quoted_rhs_extra_equals_is_rejected_in_rules_and_actions() {
    for source in [
        "SecRuleEngine On\nSecAction \"id:999008,phase:1,pass,log,setvar:TX.trace='lychee=guava'\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:999009,phase:1,pass,log,setvar:TX.trace='lychee=guava'\"\n",
        "SecRuleEngine On\nSecAction \"id:999010,phase:1,setvar:TX.trace='%{TX.seed}=%{TX.label}',pass,log\"\n",
    ] {
        assert!(
            Engine.load(source).is_err(),
            "unexpected admission: {source}"
        );
    }
}

#[test]
fn ordinary_macro_assignment_without_extra_equals_remains_accepted() {
    let source = "SecRuleEngine On\nSecAction \"id:999007,phase:1,pass,log,setvar:TX.trace=%{TX.seed}/%{TX.label}\"\n";
    assert!(Engine.load(source).is_ok());
}

#[test]
fn ordinary_tx_literal_colon_control_remains_accepted() {
    assert!(Engine.load(&rule("lychee:rambutan")).is_ok());
}

#[test]
fn whole_argument_quoted_assignment_control_remains_accepted() {
    let source =
        "SecRuleEngine On\nSecAction \"id:999002,phase:1,pass,log,setvar:'TX.label=lychee'\"\n";
    assert!(Engine.load(source).is_ok());
}

#[test]
fn extra_equals_rejected_in_rule_and_action_regardless_of_action_position() {
    // The assignment parser must apply the same literal-value rule whether
    // setvar is first or follows ordinary control actions, and in either
    // supported statement context.
    for source in [
        "SecRuleEngine On\nSecAction \"id:999003,phase:1,setvar:'TX.label=lychee=rambutan',pass,log\"\n",
        "SecRuleEngine On\nSecAction \"id:999004,phase:1,pass,log,setvar:'TX.label=lychee=rambutan'\"\n",
        "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:999005,phase:1,setvar:'TX.label=lychee=rambutan',pass,log\"\n",
    ] {
        assert!(
            Engine.load(source).is_err(),
            "unexpected admission: {source}"
        );
    }
}

#[test]
fn public_rust_consumer_loads_the_same_physical_fixtures_as_native_probe() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../verification/gaps/TX-ASSIGNMENT-EXTRA-EQUALS-001");
    let cases = [
        ("ordinary-extra-equals.conf", false),
        ("quoted-action-colon.conf", true),
        ("whole-quoted-simple.conf", true),
        ("argument-value-quoted.conf", false),
        ("whole-quoted-extra.conf", false),
    ];

    for (file, accepted) in cases {
        let source = std::fs::read_to_string(fixtures.join(file)).unwrap();
        let actual = Engine.load(&source).is_ok();
        assert_eq!(actual, accepted, "physical fixture {file}");
    }
}
