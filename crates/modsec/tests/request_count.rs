use modsec::{Argument, Engine, Header, Outcome, Request};

fn run(rule: &str, request: Request<'_>) -> Outcome {
    Engine
        .load(&format!("SecRuleEngine On\n{rule}\n"))
        .unwrap()
        .transaction(request)
        .process_request_headers()
        .unwrap()
}

#[test]
fn whole_request_collection_count_is_numeric_and_preserves_multiplicity() {
    let args = [
        Argument {
            name: b"a",
            value: b"one",
        },
        Argument {
            name: b"a",
            value: b"two",
        },
    ];
    let headers = [
        Header {
            name: b"X",
            value: b"one",
        },
        Header {
            name: b"X",
            value: b"two",
        },
    ];
    let req = || {
        Request::new("GET")
            .with_arguments(&args)
            .with_headers(&headers)
    };
    assert_eq!(
        run(r#"SecRule &ARGS "@eq 2" "id:101,phase:1,deny""#, req()),
        Outcome::Deny {
            status: 403,
            rule_id: 101
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@eq 2" "id:102,phase:1,deny""#,
            req()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 102
        }
    );
    assert_eq!(
        run(
            r#"SecRule &ARGS "@eq 0" "id:103,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 103
        }
    );
    assert_eq!(
        run(
            r#"SecRule &ARGS "@eq 0" "id:106,phase:1,deny""#,
            Request::new("GET").with_arguments(&[])
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 106
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS "@eq 0" "id:104,phase:1,deny""#,
            Request::new("GET")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 104
        }
    );
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule &ARGS \"@streq 2\" \"id:105,phase:1,deny\"\n")
            .is_err()
    );
}

#[test]
fn keyed_collection_counts_preserve_duplicate_matches_and_empty_keys() {
    let headers = [
        Header {
            name: b"X-fruit",
            value: b"pear",
        },
        Header {
            name: b"x-FRUIT",
            value: b"plum",
        },
        Header {
            name: b"X-other",
            value: b"lime",
        },
        Header {
            name: b"X-empty",
            value: b"",
        },
    ];
    let request = || Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule &rEqUeSt_HeAdErS:x-Fruit "@eq 2" "id:107,phase:1,deny""#,
            request()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 107
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS:X-empty "@eq 1" "id:108,phase:1,deny""#,
            request()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 108
        }
    );
    assert_eq!(
        run(
            r#"SecRule &REQUEST_HEADERS:X-missing "@eq 0" "id:109,phase:1,deny""#,
            request()
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 109
        }
    );
}

#[test]
fn request_header_name_count_is_transformed_before_numeric_matching() {
    let fruits = [
        Header {
            name: b"X-Fruit-One",
            value: b"pear",
        },
        Header {
            name: b"X-Fruit-Two",
            value: b"plum",
        },
    ];

    let evaluate = |rule: &str, request: Request<'_>| {
        Engine
            .load(&format!("SecRuleEngine On\n{rule}\n"))
            .unwrap()
            .transaction(request)
            .process_request_headers()
            .unwrap()
    };
    // The decimal count "2" becomes "1" after t:length, unlike raw @eq 2.
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 1" "id:110,phase:1,deny,status:451,t:length""#,
            Request::new("GET").with_headers(&fruits),
        ),
        Outcome::Deny {
            status: 451,
            rule_id: 110,
        }
    );
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 2" "id:111,phase:1,deny,status:452""#,
            Request::new("GET").with_headers(&fruits),
        ),
        Outcome::Deny {
            status: 452,
            rule_id: 111,
        }
    );
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 2" "id:112,phase:1,deny,status:453,t:length""#,
            Request::new("GET").with_headers(&fruits),
        ),
        Outcome::Continue
    );
    assert_eq!(
        evaluate(
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 1" "id:113,phase:1,deny,status:454,t:length""#,
            Request::new("GET"),
        ),
        Outcome::Deny {
            status: 454,
            rule_id: 113,
        }
    );
    // Reuse one compiled ruleset across a populated then empty transaction.
    let isolation_rules = Engine
        .load(concat!(
            "SecRuleEngine On\n",
            r#"SecRule &REQUEST_HEADERS_NAMES "@eq 1" "id:114,phase:1,deny,status:455,t:length""#,
            "\n",
        ))
        .unwrap();
    assert_eq!(
        isolation_rules
            .transaction(Request::new("GET").with_headers(&fruits))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 455,
            rule_id: 114
        }
    );
    assert_eq!(
        isolation_rules
            .transaction(Request::new("GET"))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 455,
            rule_id: 114
        }
    );
}
