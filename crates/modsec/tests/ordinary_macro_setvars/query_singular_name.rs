use modsec::{Engine, Outcome, Request};

#[test]
fn bare_query_identity_preserves_source_key_values_order_and_captures() {
    let rules = Engine
        .load(include_str!(
            "../../../../verification/query-singular-name/rules.conf"
        ))
        .unwrap();
    let cases = [
        (
            "/garden?Dill=pear",
            "ARGS_GET:Dill",
            "pear",
            "pear",
            "|ARGS_GET:Dill:pear",
        ),
        (
            "/garden?Dill=plum",
            "ARGS_GET:Dill",
            "plum",
            "plum",
            "|ARGS_GET:Dill:plum",
        ),
        (
            "/garden?Dill=pear&Basil=lime&Dill=plum",
            "ARGS_GET:Basil",
            "lime",
            "pear",
            "|ARGS_GET:Dill:pear|ARGS_GET:Dill:plum|ARGS_GET:Basil:lime",
        ),
        (
            "/garden?Basil=lime&Dill=plum&Dill=pear",
            "ARGS_GET:Dill",
            "pear",
            "lime",
            "|ARGS_GET:Basil:lime|ARGS_GET:Dill:plum|ARGS_GET:Dill:pear",
        ),
        (
            "/garden?Dill=pear&Dill=pear",
            "ARGS_GET:Dill",
            "pear",
            "pear",
            "|ARGS_GET:Dill:pear|ARGS_GET:Dill:pear",
        ),
        (
            "/garden?Other=apple&Dill=pear",
            "ARGS_GET:Dill",
            "pear",
            "pear",
            "|ARGS_GET:Dill:pear",
        ),
    ];
    // Capture retention is deliberately unchanged: the existing first-capture
    // behavior differs from native for distinct matching values (documented).
    for (uri, name, value, capture, trace) in cases {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("1").unwrap(), Some(capture.as_bytes()));
        assert_eq!(tx.tx_get("trace").unwrap(), Some(trace.as_bytes()));
        let saved = format!("{name}:{value}");
        assert_eq!(tx.tx_get("saved").unwrap(), Some(saved.as_bytes()));
        assert_eq!(tx.messages().len(), 2);
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some(format!("name={name};value={value};capture={capture};trace={trace}").as_str())
        );
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some(format!("saved={saved};capture={capture};trace={trace}").as_str())
        );
    }
    for uri in ["/garden", "/garden?Dill=", "/garden?Other=apple"] {
        let mut tx = rules.transaction(Request::with_uri(b"GET", uri.as_bytes()));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(tx.tx_get("saved").unwrap(), None);
        assert_eq!(tx.tx_get("1").unwrap(), None);
        assert!(tx.messages().is_empty());
    }
}

#[test]
fn positive_string_and_transformed_value_keep_original_query_name() {
    for target in ["ARGS_GET", "args_get", "ARGS_GET:Dill", "ARGS_GET:/^Dill$/"] {
        // Standalone query patterns retain the physical member name, just as
        // bare and literal selectors do (ARGS-GET-PATTERN-CONTEXT-001).
        let expected_name = "ARGS_GET:Dill";
        let rules = Engine.load(&format!("SecRuleEngine On\nSecRule {target} \"@contains pear\" \"id:426803,phase:1,pass,log,t:lowercase,setvar:tx.saved=%{{MATCHED_VAR_NAME}},logdata:'%{{MATCHED_VAR_NAME}}:%{{MATCHED_VAR}}'\"\nSecRule TX:saved \"@rx .\" \"id:426804,phase:1,pass,log,logdata:'%{{TX.saved}}'\"\n")).unwrap();
        let mut tx = rules.transaction(Request::with_uri(b"GET", b"/garden?Dill=PEAR&Other=apple"));
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.tx_get("saved").unwrap(),
            Some(expected_name.as_bytes()),
            "{target}"
        );
        assert_eq!(tx.messages().len(), 2, "{target}");
        assert_eq!(
            tx.messages()[0].logdata.as_deref(),
            Some(format!("{expected_name}:pear").as_str())
        );
        assert_eq!(tx.messages()[1].logdata.as_deref(), Some(expected_name));
    }
}

#[test]
fn malformed_empty_query_selector_still_returns_load_error() {
    assert!(
        Engine
            .load("SecRule ARGS_GET: \"@streq pear\" \"id:426805,phase:1,pass\"\n")
            .is_err()
    );
}
