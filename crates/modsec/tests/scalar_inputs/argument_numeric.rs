use modsec::{Argument, Engine, Outcome, Request};

fn denied(rule: &str, request: Request<'_>) -> bool {
    let engine = Engine;
    // These assertions exercise disruptive numeric operators, not the
    // default SecRuleEngine mode. Make their intended mode explicit.
    let rules = engine.load(&format!("SecRuleEngine On\n{rule}")).unwrap();
    matches!(
        rules
            .transaction(request)
            .process_request_headers()
            .unwrap(),
        Outcome::Deny { .. }
    )
}

#[test]
fn numeric_comparison_operates_on_each_argument_value_and_name() {
    let args = [
        Argument {
            name: b"color",
            value: b"42",
        },
        Argument {
            name: b"fruit",
            value: b"pear",
        },
    ];
    let request = Request::new("GET").with_arguments(&args);
    assert!(denied(
        "SecRule ARGS:color \"@gt 3\" \"id:801,phase:1,deny\"\n",
        request,
    ));
    assert!(denied(
        "SecRule ARGS_NAMES \"@eq 0\" \"id:802,phase:1,deny\"\n",
        request,
    ));
}

#[test]
fn numeric_comparison_reuses_transformations_and_collection_union() {
    let args = [
        Argument {
            name: b"color",
            value: b"blue",
        },
        Argument {
            name: b"fruit",
            value: b"pear",
        },
    ];
    let request = Request::new("GET").with_arguments(&args);
    assert!(denied(
        "SecRule ARGS \"@gt 3\" \"id:803,phase:1,t:length,deny\"\n",
        request,
    ));
    assert!(!denied(
        "SecRule ARGS:missing \"@gt 0\" \"id:804,phase:1,deny\"\n",
        request,
    ));
}

#[test]
fn numeric_candidates_preserve_duplicates_sources_and_empty_values() {
    let query = [
        Argument {
            name: b"color",
            value: b"2",
        },
        Argument {
            name: b"color",
            value: b"",
        },
    ];
    let form = [Argument {
        name: b"fruit",
        value: b"pear",
    }];
    let request = Request::new("GET").with_argument_sources(Some(&query), Some(&form));
    assert!(denied(
        "SecRule ARGS_GET:color \"@eq 0\" \"id:806,phase:1,deny\"\n",
        request,
    ));
    assert!(!denied(
        "SecRule ARGS_POST:color \"@eq 0\" \"id:807,phase:1,deny\"\n",
        request,
    ));
    assert!(denied(
        "SecRule ARGS \"@eq 0\" \"id:808,phase:1,t:length,deny\"\n",
        request,
    ));
    assert!(denied(
        "SecRule ARGS_NAMES \"@eq 5\" \"id:809,phase:1,t:length,deny\"\n",
        request,
    ));
    assert!(!denied(
        "SecRule ARGS:missing \"@eq 0\" \"id:810,phase:1,deny\"\n",
        request,
    ));
}

#[test]
fn malformed_argument_selector_is_rejected() {
    assert!(
        Engine
            .load("SecRule ARGS: \"@eq 0\" \"id:811,phase:1,deny\"\n")
            .is_err()
    );
}

#[test]
fn numeric_operator_is_not_enabled_for_other_collection_families() {
    let engine = Engine;
    assert!(
        engine
            .load("SecRule REQUEST_HEADERS \"@gt 0\" \"id:805,phase:1,deny\"\n")
            .is_err()
    );
}
