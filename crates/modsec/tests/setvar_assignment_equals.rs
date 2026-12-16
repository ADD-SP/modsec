use modsec::Engine;

fn rule(value: &str) -> String {
    format!("SecRuleEngine On\nSecAction \"id:999001,phase:1,pass,log,setvar:TX.label={value}\"\n")
}

#[test]
fn ordinary_tx_literal_rejects_second_unquoted_equals_at_load() {
    let error = Engine.load(&rule("lychee=rambutan")).unwrap_err();
    assert!(error.to_string().contains("unquoted equals"), "{error}");
}

#[test]
fn ordinary_tx_literal_colon_control_remains_accepted() {
    assert!(Engine.load(&rule("lychee:rambutan")).is_ok());
}

#[test]
fn whole_argument_quoted_assignment_keeps_existing_rust_acceptance() {
    let source =
        "SecRuleEngine On\nSecAction \"id:999002,phase:1,pass,log,setvar:'TX.label=lychee'\"\n";
    assert!(Engine.load(source).is_ok());
}
