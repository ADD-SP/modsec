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
    // Public v3.0.17 projection evidence exists for all three values.
    for (format, id) in [(0, 1), (2, 2), (3, 3), (4, 5)] {
        let source = format!(
            "SecCookieFormat {format}\nSecRuleEngine On\nSecRule REQUEST_COOKIES:fruit \"@streq pear\" \"id:{id},phase:1,deny\""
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
fn sequential_transactions_on_one_ruleset_do_not_leak_cookie_values() {
    let source = "SecCookieFormat 2\nSecRuleEngine On\nSecRule REQUEST_COOKIES:color \"@streq green\" \"id:4,phase:1,deny\"";
    let engine = Engine.load(source).unwrap();

    let green = [Header {
        name: b"Cookie",
        value: b"color=green",
    }];
    assert_eq!(
        engine
            .transaction(Request::new("GET").with_headers(&green))
            .process_request_headers()
            .unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 4
        }
    );

    let blue = [Header {
        name: b"Cookie",
        value: b"color=blue",
    }];
    assert_eq!(
        engine
            .transaction(Request::new("GET").with_headers(&blue))
            .process_request_headers()
            .unwrap(),
        Outcome::Continue
    );
}

#[test]
fn malformed_and_unsupported_values_are_load_errors() {
    for format in ["1", "01", "-1", "fruit", "", "18446744073709551616"] {
        assert!(
            Engine
                .load(&format!("SecCookieFormat {format}\nSecRuleEngine On\n"))
                .is_err()
        );
    }
}

#[test]
fn numeric_cookie_format_subset_and_leading_zero_are_retained() {
    for (format, expected) in [
        ("0", 0),
        ("00", 0),
        ("2", 2),
        ("3", 3),
        ("4", 4),
        ("255", 255),
        ("256", 256),
        ("999999999999", 999999999999),
    ] {
        let rules = Engine
            .load(&format!("SecCookieFormat {format}\nSecRuleEngine On\n"))
            .unwrap();
        assert_eq!(rules.cookie_format(), expected);
    }
}
