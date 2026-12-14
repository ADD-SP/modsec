use modsec::{Engine, Header, Outcome, Request};

fn run(source: &str, request: Request<'_>) -> Outcome {
    Engine
        .load(source)
        .unwrap()
        .transaction(request)
        .process_request_headers()
        .unwrap()
}

#[test]
fn accepted_formats_resolve_the_same_borrowed_cookie_collection() {
    let headers = [Header {
        name: b"Cookie",
        value: b"color=green; fruit=pear; color=blue; empty=",
    }];
    for (format, id) in [(0, 1), (2, 2)] {
        let source = format!(
            "SecCookieFormat {format}\nSecRuleEngine On\nSecRule REQUEST_COOKIES:color \"@streq blue\" \"id:{id},phase:1,deny\""
        );
        assert_eq!(
            run(&source, Request::new("GET").with_headers(&headers)),
            Outcome::Deny {
                status: 403,
                rule_id: id
            }
        );
    }
    // Explicit host-provided collection input remains authoritative regardless
    // of the directive, and is isolated per transaction.
    let explicit = [modsec::Argument {
        name: b"color",
        value: b"host",
    }];
    let source = "SecCookieFormat 2\nSecRuleEngine On\nSecRule ARGS:color \"@streq host\" \"id:3,phase:1,deny\"";
    assert_eq!(
        run(source, Request::new("GET").with_arguments(&explicit)),
        Outcome::Deny {
            status: 403,
            rule_id: 3
        }
    );
}

#[test]
fn malformed_and_unsupported_values_are_load_errors() {
    for format in ["1", "-1", "invalid"] {
        assert!(
            Engine
                .load(&format!("SecCookieFormat {format}\nSecRuleEngine On\n"))
                .is_err()
        );
    }
}
