//! Ordinary transaction-local setvar assignment and relative-value behavior.

mod relative_tx_nonnumeric {
    include!("setvar_assignment_values/relative_tx_nonnumeric.rs");
}
mod setvar_action_case {
    include!("setvar_assignment_values/setvar_action_case.rs");
}
#[test]
fn unknown_bare_assignment_macro_is_rejected_at_load_but_known_runtime_errors_stay_typed() {
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:295800,phase:1,pass,nolog,initcol:resource=orchard\"\n",
        "SecAction \"id:295801,phase:1,pass,nolog,setvar:RESOURCE.payload=%{MISSING_TOKEN}\"\n",
    );
    let error = modsec::Engine
        .load(source)
        .expect_err("unknown bare macro must fail load");
    assert_eq!(error.line(), 3);
    assert!(
        error
            .to_string()
            .contains("unknown retained-text macro family")
    );

    // A known variable is admitted even when its runtime value is unavailable;
    // the execution failure remains the public typed error, not a load error.
    let source = concat!(
        "SecRuleEngine On\n",
        "SecAction \"id:295802,phase:1,pass,nolog,setvar:TX.copy=%{REQUEST_BODY}\"\n",
    );
    let engine = modsec::Engine
        .load(source)
        .expect("known variable compiles");
    let mut tx = engine.transaction(modsec::Request::new("GET"));
    assert!(tx.process_request_headers().is_ok());
}
