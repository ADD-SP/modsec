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
