use modsec::{Argument, Engine, Outcome, Request};

fn denied(rule: &str, request: Request<'_>) -> bool {
    let engine = Engine;
    let rules = engine.load(rule).unwrap();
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
fn numeric_operator_is_not_enabled_for_other_collection_families() {
    let engine = Engine;
    assert!(
        engine
            .load("SecRule REQUEST_HEADERS \"@gt 0\" \"id:805,phase:1,deny\"\n")
            .is_err()
    );
}
