//! Public API regression for combined JSON arguments versus form-only ARGS_POST.
use modsec::{Engine, Header, Outcome, Request};

fn run(target: &str, body: &[u8], content_type: &[u8]) -> Outcome {
    run_uri(target, b"POST", b"/", body, content_type)
}

fn run_uri(target: &str, method: &[u8], uri: &[u8], body: &[u8], content_type: &[u8]) -> Outcome {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:810001,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"@streq ripe\" \"id:810002,phase:2,deny,status:403\"\n"
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: content_type,
    }];
    let mut tx = rules.transaction(
        Request::with_uri(method, uri)
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap()
}

fn run_predicate(target: &str, operator: &str, body: &[u8], content_type: &[u8]) -> Outcome {
    let rules = Engine.load(&format!(
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:810011,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule {target} \"{operator}\" \"id:810012,phase:2,deny,status:403\"\n"
    )).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: content_type,
    }];
    let mut tx = rules.transaction(
        Request::with_uri(b"POST", b"/")
            .with_headers(&headers)
            .with_request_body(body),
    );
    tx.process_request_headers().unwrap();
    tx.process_request_body().unwrap()
}

#[test]
fn explicit_json_arguments_are_combined_but_not_post_form_arguments() {
    let json = br#"{"apple":"ripe"}"#;
    assert_eq!(
        run("ARGS:json.apple", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run("ARGS", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run("ARGS_NAMES:json.apple", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run("ARGS_POST:json.apple", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run("ARGS_POST", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run("ARGS:apple", json, b"application/json"),
        Outcome::Continue
    );
    // Native selectors distinguish the actual JSON path (`json.apple`) from
    // the unprefixed key; ordinary aggregate ARGS remains fully visible.
    assert_eq!(
        run("ARGS:json.apple", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run_predicate("ARGS:json.apple", "@streq ripe", json, b"application/json"),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );
    assert_eq!(
        run_predicate("ARGS:apple", "@streq ripe", json, b"application/json"),
        Outcome::Continue
    );
    assert_eq!(
        run_predicate(
            "ARGS_NAMES:json.apple",
            "@streq json.apple",
            json,
            b"application/json"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST:json.apple",
            "@streq ripe",
            json,
            b"application/json"
        ),
        Outcome::Continue
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST_NAMES:json.apple",
            "@streq json.apple",
            json,
            b"application/json"
        ),
        Outcome::Continue
    );

    // The literal json.apple key in URL-encoded form remains a POST argument,
    // and does not require JSON body-processor activation.
    assert_eq!(
        run(
            "ARGS_POST:json.apple",
            b"json.apple=ripe",
            b"application/x-www-form-urlencoded"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST:json.apple",
            "@streq ripe",
            b"json.apple=ripe",
            b"application/x-www-form-urlencoded"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );
    assert_eq!(
        run_predicate(
            "ARGS_POST_NAMES:json.apple",
            "@streq json.apple",
            b"json.apple=ripe",
            b"application/x-www-form-urlencoded"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810012
        }
    );

    // Query arguments remain combined ARGS, not POST-specific arguments.
    assert_eq!(
        run_uri(
            "ARGS:pear",
            b"GET",
            b"/?pear=ripe",
            b"",
            b"application/json"
        ),
        Outcome::Deny {
            status: 403,
            rule_id: 810002
        }
    );
    assert_eq!(
        run_uri(
            "ARGS_POST:pear",
            b"GET",
            b"/?pear=ripe",
            b"",
            b"application/json"
        ),
        Outcome::Continue
    );
}

#[test]
fn selected_json_paths_distinguish_names_values_and_container_leaves() {
    for (body, path) in [
        (br#"{"fruit":"apple"}"#.as_slice(), "json.fruit"),
        (br#"{"basket":{"fruit":"apple"}}"#, "json.basket.fruit"),
        (br#"{"fruit":["apple","pear"]}"#, "json.fruit.array_0"),
        (
            br#"{"fruit":[{"label":"apple"}]}"#,
            "json.fruit.array_0.label",
        ),
        (br#"["apple"]"#, "json.array_0"),
    ] {
        for target in ["ARGS".to_owned(), format!("ARGS:{path}")] {
            assert!(
                matches!(
                    run_predicate(&target, "@streq apple", body, b"application/json"),
                    Outcome::Deny { status: 403, .. }
                ),
                "{target}"
            );
        }
        for target in ["ARGS_NAMES".to_owned(), format!("ARGS_NAMES:{path}")] {
            assert!(
                matches!(
                    run_predicate(
                        &target,
                        &format!("@streq {path}"),
                        body,
                        b"application/json"
                    ),
                    Outcome::Deny { status: 403, .. }
                ),
                "{target}"
            );
        }
        for target in ["ARGS:fruit", "ARGS_POST", "ARGS_POST_NAMES"] {
            assert_eq!(
                run_predicate(target, "@streq apple", body, b"application/json"),
                Outcome::Continue,
                "{target}"
            );
        }
    }
}

#[test]
fn scalar_json_roots_project_as_json_and_preserve_actions_and_errors() {
    let rules = Engine.load(r#"
SecRuleEngine On
SecRequestBodyAccess On
SecAction "id:810021,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON"
SecRule ARGS:json "@rx ^" "id:810022,phase:2,pass,log,msg:'fruit',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}',setvar:tx.fruit=%{MATCHED_VAR}"
SecRule ARGS_NAMES:json "@streq json" "id:810023,phase:2,deny,status:409,logdata:'%{TX.fruit}'"
SecRule REQBODY_ERROR "@eq 1" "id:810024,phase:2,deny,status:422"
"#).unwrap();
    let headers = [Header {
        name: b"Content-Type",
        value: b"application/json",
    }];
    for (body, value) in [
        (br#""apple""#.as_slice(), b"apple".as_slice()),
        (b"42", b"42"),
        (b"true", b"true"),
        (b"false", b"false"),
        (b"null", b""),
        (br#""""#, b""),
        (b" \n\"pear\"\t", b"pear"),
    ] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit")
                .with_headers(&headers)
                .with_request_body(body),
        );
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert_eq!(
            tx.process_request_body().unwrap(),
            Outcome::Deny {
                status: 409,
                rule_id: 810023
            }
        );
        assert!(!tx.request_body_error());
        let args = tx.request_body_arguments().unwrap();
        assert_eq!(args.len(), 1);
        assert_eq!(args[0].name.as_bytes(), b"json");
        assert_eq!(args[0].value.as_bytes(), value);
        let expected = format!("ARGS:json={}", std::str::from_utf8(value).unwrap());
        assert_eq!(tx.messages()[0].logdata.as_deref(), Some(expected.as_str()));
        assert_eq!(
            tx.messages()[1].logdata.as_deref(),
            Some(std::str::from_utf8(value).unwrap())
        );
    }
    for body in [br#""apple" trailing"#.as_slice(), b"tru", b""] {
        let mut tx = rules.transaction(
            Request::with_uri(b"POST", b"/fruit")
                .with_headers(&headers)
                .with_request_body(body),
        );
        tx.process_request_headers().unwrap();
        if body.is_empty() {
            assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
            assert!(!tx.request_body_error());
        } else {
            assert_eq!(
                tx.process_request_body().unwrap(),
                Outcome::Deny {
                    status: 422,
                    rule_id: 810024
                }
            );
            assert!(tx.request_body_error());
            assert!(tx.request_body_error_message().is_some());
        }
        assert!(
            tx.request_body_arguments()
                .is_none_or(|args| args.is_empty())
        );
    }
    // MIME without ctl does not project even a valid scalar.
    let unselected = Engine
        .load(
            r#"
SecRuleEngine On
SecRequestBodyAccess On
SecRule ARGS "@streq apple" "id:810025,phase:2,deny,status:409"
"#,
        )
        .unwrap();
    let mut tx = unselected.transaction(
        Request::with_uri(b"POST", b"/fruit")
            .with_headers(&headers)
            .with_request_body(br#""apple""#),
    );
    tx.process_request_headers().unwrap();
    assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
    assert!(!tx.request_body_error());
}
