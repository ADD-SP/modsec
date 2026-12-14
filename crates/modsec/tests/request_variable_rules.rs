use modsec::{Engine, Header, Outcome, Request};

fn run(rule: &str, req: Request<'_>) -> Outcome {
    let source = format!("SecRuleEngine On\n{rule}\n");
    let rules = Engine.load(&source).unwrap();
    rules.transaction(req).process_request_headers()
}

#[test]
fn borrowed_header_collection_and_keyed_selector_match_duplicates_and_bytes() {
    let headers = [
        Header {
            name: b"X-Test",
            value: b"no",
        },
        Header {
            name: b"x-test",
            value: &[0xff, 0x00],
        },
    ];
    let req = Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS "@streq \xff\x00" "id:9,phase:1,deny""#,
            req
        ),
        Outcome::Continue
    );
    let req = Request::new("GET").with_headers(&headers);
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:X-Test "@streq no" "id:9,phase:1,deny""#,
            req
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 9
        }
    );
}

#[test]
fn missing_key_declines_and_method_remains_supported() {
    let headers = [Header {
        name: b"X",
        value: b"present",
    }];
    assert_eq!(
        run(
            r#"SecRule REQUEST_HEADERS:Missing "@streq present" "id:1,phase:1,deny""#,
            Request::new("POST").with_headers(&headers)
        ),
        Outcome::Continue
    );
    assert_eq!(
        run(
            r#"SecRule REQUEST_METHOD "@streq POST" "id:2,phase:1,deny""#,
            Request::new("POST")
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 2
        }
    );
}

#[test]
fn unsupported_variable_and_operator_are_errors() {
    assert!(
        Engine
            .load("SecRuleEngine On\nSecRule REQUEST_URI \"@streq /\" \"id:1,phase:1,deny\"\n")
            .is_err()
    );
    assert!(
        Engine
            .load(
                "SecRuleEngine On\nSecRule REQUEST_HEADERS \"@contains x\" \"id:1,phase:1,deny\"\n"
            )
            .is_err()
    );
}
