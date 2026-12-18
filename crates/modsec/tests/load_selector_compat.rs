use modsec::target_list;

#[test]
fn query_selector_alternation_matches_native_load_boundary() {
    let engine = modsec::Engine;
    let rule = |selector: &str| {
        format!(
            "SecRuleEngine On\nSecRule {selector} \"@streq pear\" \"id:881001,phase:1,pass,nolog\"\n"
        )
    };
    assert!(engine.load(&rule("ARGS_GET:/^(apple|pear)$/")).is_err());
    // The pristine v3.0.17 whole-rule loader also rejects these pipe forms;
    // retain the compatibility boundary even when `|` is escaped or bracketed.
    for native_rejected_pipe_form in ["ARGS_GET:/^apple\\|pear$/", "ARGS_GET:/^[a|b]$/"] {
        assert!(
            engine.load(&rule(native_rejected_pipe_form)).is_err(),
            "{native_rejected_pipe_form}"
        );
    }
    for valid in [
        "ARGS_GET:'/^(apple|pear)$/'",
        "ARGS_GET:/^apple$/",
        "ARGS_GET:apple|ARGS_GET:pear",
    ] {
        assert!(engine.load(&rule(valid)).is_ok(), "{valid}");
    }
    // The standalone generated component parser intentionally remains more
    // expressive than the native whole-rule loader boundary.
    assert!(target_list::parse("ARGS_GET:/^(apple|pear)$/").is_ok());
}
